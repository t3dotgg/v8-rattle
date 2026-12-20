// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/doubly-threaded-list-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_3849, unique_ptr_7921};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::doubly_threaded_list::{
    base_DoublyThreadedList_Elem_ptr_54511, base_DoublyThreadedList_Elem_ptr_723e6,
    base_DoublyThreadedList_Elem_ptr_iterator_770f1, base_DoublyThreadedList_Elem_ptr_iterator_98ae7,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_DoublyThreadedListTest;
use crate::test_::unittests::test_utils::WithDefaultPlatformMixin;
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
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedListTest {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedListTest_vtable {
    pub destroy: unsafe fn(*mut DoublyThreadedListTest),
    pub delete: unsafe fn(*mut DoublyThreadedListTest),
    pub SetUp: unsafe fn(*mut DoublyThreadedListTest),
    pub TearDown: unsafe fn(*mut DoublyThreadedListTest),
    pub TestBody: unsafe fn(*mut DoublyThreadedListTest),
    pub Setup: unsafe fn(*mut DoublyThreadedListTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DoublyThreadedListTest_VTABLE: rt::Const<(rt::VTable<DoublyThreadedListTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DoublyThreadedListTest_vtable {
            destroy: DoublyThreadedListTest::dtor,
            delete: |p0| unsafe {
                DoublyThreadedListTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DoublyThreadedListTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr = &raw const DoublyThreadedListTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedListTest_BasicTest_Test {
    pub base: DoublyThreadedListTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedListTest_BasicTest_Test_vtable {
    pub destroy: unsafe fn(*mut DoublyThreadedListTest_BasicTest_Test),
    pub delete: unsafe fn(*mut DoublyThreadedListTest_BasicTest_Test),
    pub SetUp: unsafe fn(*mut DoublyThreadedListTest_BasicTest_Test),
    pub TearDown: unsafe fn(*mut DoublyThreadedListTest_BasicTest_Test),
    pub TestBody: unsafe fn(*mut DoublyThreadedListTest_BasicTest_Test),
    pub Setup: unsafe fn(*mut DoublyThreadedListTest_BasicTest_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DoublyThreadedListTest_BasicTest_Test_VTABLE: rt::Const<(
    rt::VTable<DoublyThreadedListTest_BasicTest_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DoublyThreadedListTest_BasicTest_Test_vtable {
        destroy: DoublyThreadedListTest_BasicTest_Test::dtor,
        delete: |p0| unsafe {
            DoublyThreadedListTest_BasicTest_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DoublyThreadedListTest_BasicTest_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DoublyThreadedListTest_BasicTest_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DoublyThreadedListTest::ctor(this as *mut DoublyThreadedListTest);
        *(this as *mut *const rt::Table) =
            &raw const DoublyThreadedListTest_BasicTest_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut list = base_DoublyThreadedList_Elem_ptr_54511::base_new_d25e7();
        let mut e1 = DoublyThreadedListTest_BasicTest_Test_TestBody_Elem {
            val: 1,
            prev_: std::ptr::null_mut::<*mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem>(),
            next_: std::ptr::null_mut::<DoublyThreadedListTest_BasicTest_Test_TestBody_Elem>(),
        };
        let mut e2 = DoublyThreadedListTest_BasicTest_Test_TestBody_Elem {
            val: 1,
            prev_: std::ptr::null_mut::<*mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem>(),
            next_: std::ptr::null_mut::<DoublyThreadedListTest_BasicTest_Test_TestBody_Elem>(),
        };
        let mut e3 = DoublyThreadedListTest_BasicTest_Test_TestBody_Elem {
            val: 1,
            prev_: std::ptr::null_mut::<*mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem>(),
            next_: std::ptr::null_mut::<DoublyThreadedListTest_BasicTest_Test_TestBody_Elem>(),
        };
        let mut e4 = DoublyThreadedListTest_BasicTest_Test_TestBody_Elem {
            val: 1,
            prev_: std::ptr::null_mut::<*mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem>(),
            next_: std::ptr::null_mut::<DoublyThreadedListTest_BasicTest_Test_TestBody_Elem>(),
        };
        base_DoublyThreadedList_Elem_ptr_54511::base_PushFront_Elem_ptr_7dc5c(&raw mut list, &raw mut e1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_Elem_Elem_i8_ptr_i8_ptr_Elem_ref_Elem_ref_1415_f5f9f(
                &raw mut gtest_ar,
                c"**(list.begin())".as_ptr(),
                c"e1".as_ptr(),
                base_DoublyThreadedList_Elem_ptr_iterator_770f1::op_deref(
                    &mut base_DoublyThreadedList_Elem_ptr_54511::begin(&raw const list),
                ),
                &raw const e1,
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        36,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        base_DoublyThreadedList_Elem_ptr_54511::base_PushFront_Elem_ptr_7dc5c(&raw mut list, &raw mut e2);
        base_DoublyThreadedList_Elem_ptr_54511::base_PushFront_Elem_ptr_7dc5c(&raw mut list, &raw mut e3);
        base_DoublyThreadedList_Elem_ptr_54511::base_PushFront_Elem_ptr_7dc5c(&raw mut list, &raw mut e4);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_Elem_Elem_i8_ptr_i8_ptr_Elem_ref_Elem_ref_1415_f5f9f(
                &raw mut gtest_ar,
                c"**(list.begin())".as_ptr(),
                c"e4".as_ptr(),
                base_DoublyThreadedList_Elem_ptr_iterator_770f1::op_deref(
                    &mut base_DoublyThreadedList_Elem_ptr_54511::begin(&raw const list),
                ),
                &raw const e4,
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        41,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_Elem_Elem_i8_ptr_i8_ptr_Elem_ref_Elem_ref_1415_f5f9f(
                &raw mut gtest_ar,
                c"*e4.next_".as_ptr(),
                c"e3".as_ptr(),
                e4.next_,
                &raw const e3,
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        42,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_Elem_Elem_i8_ptr_i8_ptr_Elem_ref_Elem_ref_1415_f5f9f(
                &raw mut gtest_ar,
                c"*e3.next_".as_ptr(),
                c"e2".as_ptr(),
                e3.next_,
                &raw const e2,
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_Elem_Elem_i8_ptr_i8_ptr_Elem_ref_Elem_ref_1415_f5f9f(
                &raw mut gtest_ar,
                c"*e2.next_".as_ptr(),
                c"e1".as_ptr(),
                e2.next_,
                &raw const e1,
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        44,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_9af2b::<
                DoublyThreadedListTest_BasicTest_Test_TestBody_Elem,
            >(
                &raw mut gtest_ar,
                c"e1.next_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e1.next_,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        45,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<
                DoublyThreadedListTest_BasicTest_Test_TestBody_Elem,
            >(&raw mut gtest_ar, c"*e1.prev_".as_ptr(), c"&e1".as_ptr(), e1.prev_, &&raw mut e1);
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<
                DoublyThreadedListTest_BasicTest_Test_TestBody_Elem,
            >(&raw mut gtest_ar, c"*e2.prev_".as_ptr(), c"&e2".as_ptr(), e2.prev_, &&raw mut e2);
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<
                DoublyThreadedListTest_BasicTest_Test_TestBody_Elem,
            >(&raw mut gtest_ar, c"*e3.prev_".as_ptr(), c"&e3".as_ptr(), e3.prev_, &&raw mut e3);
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        48,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<
                DoublyThreadedListTest_BasicTest_Test_TestBody_Elem,
            >(&raw mut gtest_ar, c"*e4.prev_".as_ptr(), c"&e4".as_ptr(), e4.prev_, &&raw mut e4);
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        // Removing front
        base_DoublyThreadedList_Elem_ptr_54511::base_Remove_Elem_ptr_1ed61(&raw mut e4);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_Elem_Elem_i8_ptr_i8_ptr_Elem_ref_Elem_ref_1415_f5f9f(
                &raw mut gtest_ar,
                c"**(list.begin())".as_ptr(),
                c"e3".as_ptr(),
                base_DoublyThreadedList_Elem_ptr_iterator_770f1::op_deref(
                    &mut base_DoublyThreadedList_Elem_ptr_54511::begin(&raw const list),
                ),
                &raw const e3,
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<
                DoublyThreadedListTest_BasicTest_Test_TestBody_Elem,
            >(&raw mut gtest_ar, c"*e3.prev_".as_ptr(), c"&e3".as_ptr(), e3.prev_, &&raw mut e3);
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_9af2b::<
                DoublyThreadedListTest_BasicTest_Test_TestBody_Elem,
            >(
                &raw mut gtest_ar,
                c"e4.next_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e4.next_,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        55,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_9af2b::<
                *mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem,
            >(
                &raw mut gtest_ar,
                c"e4.prev_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e4.prev_,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        // Removing middle
        base_DoublyThreadedList_Elem_ptr_54511::base_Remove_Elem_ptr_1ed61(&raw mut e2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_Elem_Elem_i8_ptr_i8_ptr_Elem_ref_Elem_ref_1415_f5f9f(
                &raw mut gtest_ar,
                c"*e3.next_".as_ptr(),
                c"e1".as_ptr(),
                e3.next_,
                &raw const e1,
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_9af2b::<
                *mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem,
            >(
                &raw mut gtest_ar,
                c"e2.prev_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e2.prev_,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        61,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_9af2b::<
                DoublyThreadedListTest_BasicTest_Test_TestBody_Elem,
            >(
                &raw mut gtest_ar,
                c"e2.next_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e2.next_,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<
                *mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem,
            >(
                &raw mut gtest_ar, c"e1.prev_".as_ptr(), c"&e3.next_".as_ptr(), &raw const e1.prev_, &&raw mut e3.next_
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_52, Message);
                    rt::temp!(t_54, AssertHelper);
                    Message::ctor(t_52.p());
                    let a_53 = t_52.live() as *const Message;
                    AssertHelper::ctor(
                        t_54.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_54.live(), a_53);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<
                DoublyThreadedListTest_BasicTest_Test_TestBody_Elem,
            >(&raw mut gtest_ar, c"*e1.prev_".as_ptr(), c"&e1".as_ptr(), e1.prev_, &&raw mut e1);
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_55, Message);
                    rt::temp!(t_57, AssertHelper);
                    Message::ctor(t_55.p());
                    let a_56 = t_55.live() as *const Message;
                    AssertHelper::ctor(
                        t_57.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        64,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_57.live(), a_56);
                }
            }
        }
        // Removing back
        base_DoublyThreadedList_Elem_ptr_54511::base_Remove_Elem_ptr_1ed61(&raw mut e1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_9af2b::<
                DoublyThreadedListTest_BasicTest_Test_TestBody_Elem,
            >(
                &raw mut gtest_ar,
                c"e3.next_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e3.next_,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_9af2b::<
                *mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem,
            >(
                &raw mut gtest_ar,
                c"e1.prev_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e1.prev_,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_9af2b::<
                DoublyThreadedListTest_BasicTest_Test_TestBody_Elem,
            >(
                &raw mut gtest_ar,
                c"e1.next_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e1.next_,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar_22 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_64, Message);
                    rt::temp!(t_66, AssertHelper);
                    Message::ctor(t_64.p());
                    let a_65 = t_64.live() as *const Message;
                    AssertHelper::ctor(
                        t_66.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_66.live(), a_65);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_Elem_Elem_i8_ptr_i8_ptr_Elem_ref_Elem_ref_1415_f5f9f(
                &raw mut gtest_ar,
                c"**(list.begin())".as_ptr(),
                c"e3".as_ptr(),
                base_DoublyThreadedList_Elem_ptr_iterator_770f1::op_deref(
                    &mut base_DoublyThreadedList_Elem_ptr_54511::begin(&raw const list),
                ),
                &raw const e3,
            );
            let _gtest_ar_23 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_67, Message);
                    rt::temp!(t_69, AssertHelper);
                    Message::ctor(t_67.p());
                    let a_68 = t_67.live() as *const Message;
                    AssertHelper::ctor(
                        t_69.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_69.live(), a_68);
                }
            }
        }
        // Removing only item
        base_DoublyThreadedList_Elem_ptr_54511::base_Remove_Elem_ptr_1ed61(&raw mut e3);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_9af2b::<
                *mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem,
            >(
                &raw mut gtest_ar,
                c"e3.prev_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e3.prev_,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar_24 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_70, Message);
                    rt::temp!(t_72, AssertHelper);
                    Message::ctor(t_70.p());
                    let a_71 = t_70.live() as *const Message;
                    AssertHelper::ctor(
                        t_72.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        75,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_72.live(), a_71);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_9af2b::<
                DoublyThreadedListTest_BasicTest_Test_TestBody_Elem,
            >(
                &raw mut gtest_ar,
                c"e3.next_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e3.next_,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar_25 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_73, Message);
                    rt::temp!(t_75, AssertHelper);
                    Message::ctor(t_73.p());
                    let a_74 = t_73.live() as *const Message;
                    AssertHelper::ctor(
                        t_75.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        76,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_75.live(), a_74);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    base_DoublyThreadedList_Elem_ptr_54511::base_empty_const_a853f(&raw const list),
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_76, Message);
                    rt::temp!(t_79, basic_string<i8>);
                    rt::temp!(t_78, AssertHelper);
                    Message::ctor(t_76.p());
                    let a_77 = t_76.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_78.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        77,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_79.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_79.live()
                        }),
                    );
                    AssertHelper::op_assign(t_78.live(), a_77);
                }
            }
        }
    }
}

pub static DoublyThreadedListTest_BasicTest_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DoublyThreadedListTest_BasicTest_Test_test_info_() {
    *DoublyThreadedListTest_BasicTest_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7921);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DoublyThreadedListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BasicTest".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    14,
                );
                t_2.live()
            },
            GetTypeId_DoublyThreadedListTest(),
            SuiteApiResolver::<DoublyThreadedListTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                14,
            ),
            SuiteApiResolver::<DoublyThreadedListTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                14,
            ),
            unique_ptr_7921::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<DoublyThreadedListTest_BasicTest_Test>>(TestFactoryImpl::<
                        DoublyThreadedListTest_BasicTest_Test,
                    >::internal_new_04348(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DoublyThreadedListTest_BasicTest_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DoublyThreadedListTest::dtor(this as *mut DoublyThreadedListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedListTest_BasicTest_Test_TestBody_Elem {
    pub val: i32,
    pub prev_: *mut *mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem,
    pub next_: *mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem,
}

impl DoublyThreadedListTest_BasicTest_Test_TestBody_Elem {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        (*this).val == (*other).val && (*this).prev_ == (*other).prev_ && (*this).next_ == (*other).next_
    }

    /// Defining getters required by the default DoublyThreadedListTraits.
    #[inline]
    pub unsafe fn prev(this: *mut Self) -> *mut *mut *mut Self { &raw mut (*this).prev_ }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> *mut *mut Self { &raw mut (*this).next_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedListTest_IteratorTest_Test {
    pub base: DoublyThreadedListTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedListTest_IteratorTest_Test_vtable {
    pub destroy: unsafe fn(*mut DoublyThreadedListTest_IteratorTest_Test),
    pub delete: unsafe fn(*mut DoublyThreadedListTest_IteratorTest_Test),
    pub SetUp: unsafe fn(*mut DoublyThreadedListTest_IteratorTest_Test),
    pub TearDown: unsafe fn(*mut DoublyThreadedListTest_IteratorTest_Test),
    pub TestBody: unsafe fn(*mut DoublyThreadedListTest_IteratorTest_Test),
    pub Setup: unsafe fn(*mut DoublyThreadedListTest_IteratorTest_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DoublyThreadedListTest_IteratorTest_Test_VTABLE: rt::Const<(
    rt::VTable<DoublyThreadedListTest_IteratorTest_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DoublyThreadedListTest_IteratorTest_Test_vtable {
        destroy: DoublyThreadedListTest_IteratorTest_Test::dtor,
        delete: |p0| unsafe {
            DoublyThreadedListTest_IteratorTest_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DoublyThreadedListTest_IteratorTest_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DoublyThreadedListTest_IteratorTest_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DoublyThreadedListTest::ctor(this as *mut DoublyThreadedListTest);
        *(this as *mut *const rt::Table) =
            &raw const DoublyThreadedListTest_IteratorTest_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut list = base_DoublyThreadedList_Elem_ptr_723e6::base_new_d25e7();
        let mut e1 = DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem {
            val: 1,
            prev_: std::ptr::null_mut::<*mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem>(),
            next_: std::ptr::null_mut::<DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem>(),
        };
        let mut e2 = DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem {
            val: 1,
            prev_: std::ptr::null_mut::<*mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem>(),
            next_: std::ptr::null_mut::<DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem>(),
        };
        let mut e3 = DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem {
            val: 1,
            prev_: std::ptr::null_mut::<*mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem>(),
            next_: std::ptr::null_mut::<DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem>(),
        };
        let mut e4 = DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem {
            val: 1,
            prev_: std::ptr::null_mut::<*mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem>(),
            next_: std::ptr::null_mut::<DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem>(),
        };
        base_DoublyThreadedList_Elem_ptr_723e6::base_PushFront_Elem_ptr_3015f(&raw mut list, &raw mut e1);
        base_DoublyThreadedList_Elem_ptr_723e6::base_PushFront_Elem_ptr_3015f(&raw mut list, &raw mut e2);
        base_DoublyThreadedList_Elem_ptr_723e6::base_PushFront_Elem_ptr_3015f(&raw mut list, &raw mut e3);
        base_DoublyThreadedList_Elem_ptr_723e6::base_PushFront_Elem_ptr_3015f(&raw mut list, &raw mut e4);
        let mut count: i32 = 0;
        let mut begin_1 = base_DoublyThreadedList_Elem_ptr_723e6::begin(&raw const list);
        let end_1 = base_DoublyThreadedList_Elem_ptr_723e6::end(&raw const list);
        while !base_DoublyThreadedList_Elem_ptr_iterator_98ae7::base_op_eq_end_iterator_763a1(&raw mut begin_1, end_1) {
            count = count.wrapping_add(1);
            base_DoublyThreadedList_Elem_ptr_iterator_98ae7::base_op_inc_d02ca(&raw mut begin_1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"count".as_ptr(), c"4".as_ptr(), &raw const count, &4);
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        111,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // Iterating and checking that all items are where they should be
        let mut it = base_DoublyThreadedList_Elem_ptr_723e6::begin(&raw const list);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_Elem_Elem_i8_ptr_i8_ptr_Elem_ref_Elem_ref_1415_0a83e(
                &raw mut gtest_ar,
                c"**it".as_ptr(),
                c"e4".as_ptr(),
                base_DoublyThreadedList_Elem_ptr_iterator_98ae7::op_deref(&raw mut it),
                &raw const e4,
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        115,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        base_DoublyThreadedList_Elem_ptr_iterator_98ae7::base_op_inc_d02ca(&raw mut it);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_Elem_Elem_i8_ptr_i8_ptr_Elem_ref_Elem_ref_1415_0a83e(
                &raw mut gtest_ar,
                c"**it".as_ptr(),
                c"e3".as_ptr(),
                base_DoublyThreadedList_Elem_ptr_iterator_98ae7::op_deref(&raw mut it),
                &raw const e3,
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        117,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        base_DoublyThreadedList_Elem_ptr_iterator_98ae7::base_op_inc_d02ca(&raw mut it);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_Elem_Elem_i8_ptr_i8_ptr_Elem_ref_Elem_ref_1415_0a83e(
                &raw mut gtest_ar,
                c"**it".as_ptr(),
                c"e2".as_ptr(),
                base_DoublyThreadedList_Elem_ptr_iterator_98ae7::op_deref(&raw mut it),
                &raw const e2,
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        base_DoublyThreadedList_Elem_ptr_iterator_98ae7::base_op_inc_d02ca(&raw mut it);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_Elem_Elem_i8_ptr_i8_ptr_Elem_ref_Elem_ref_1415_0a83e(
                &raw mut gtest_ar,
                c"**it".as_ptr(),
                c"e1".as_ptr(),
                base_DoublyThreadedList_Elem_ptr_iterator_98ae7::op_deref(&raw mut it),
                &raw const e1,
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        121,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        base_DoublyThreadedList_Elem_ptr_iterator_98ae7::base_op_inc_d02ca(&raw mut it);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    !base_DoublyThreadedList_Elem_ptr_iterator_98ae7::base_op_eq_end_iterator_763a1(
                        &raw mut it,
                        base_DoublyThreadedList_Elem_ptr_723e6::end(&raw const list),
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        123,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_19.p(),
                                &raw const gtest_are_.assertion_result,
                                c"it != list.end()".as_ptr(),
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
        // Removing with the iterator
        it = base_DoublyThreadedList_Elem_ptr_723e6::begin(&raw const list);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_Elem_Elem_i8_ptr_i8_ptr_Elem_ref_Elem_ref_1415_0a83e(
                &raw mut gtest_ar,
                c"**it".as_ptr(),
                c"e4".as_ptr(),
                base_DoublyThreadedList_Elem_ptr_iterator_98ae7::op_deref(&raw mut it),
                &raw const e4,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        127,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        it = base_DoublyThreadedList_Elem_ptr_723e6::base_RemoveAt_iterator_ref_aebfa(&raw mut list, &raw mut it);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_Elem_Elem_i8_ptr_i8_ptr_Elem_ref_Elem_ref_1415_0a83e(
                &raw mut gtest_ar,
                c"**it".as_ptr(),
                c"e3".as_ptr(),
                base_DoublyThreadedList_Elem_ptr_iterator_98ae7::op_deref(&raw mut it),
                &raw const e3,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        129,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        base_DoublyThreadedList_Elem_ptr_iterator_98ae7::base_op_inc_d02ca(&raw mut it);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_Elem_Elem_i8_ptr_i8_ptr_Elem_ref_Elem_ref_1415_0a83e(
                &raw mut gtest_ar,
                c"**it".as_ptr(),
                c"e2".as_ptr(),
                base_DoublyThreadedList_Elem_ptr_iterator_98ae7::op_deref(&raw mut it),
                &raw const e2,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        it = base_DoublyThreadedList_Elem_ptr_723e6::base_RemoveAt_iterator_ref_aebfa(&raw mut list, &raw mut it);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_Elem_Elem_i8_ptr_i8_ptr_Elem_ref_Elem_ref_1415_0a83e(
                &raw mut gtest_ar,
                c"**it".as_ptr(),
                c"e1".as_ptr(),
                base_DoublyThreadedList_Elem_ptr_iterator_98ae7::op_deref(&raw mut it),
                &raw const e1,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_Elem_Elem_i8_ptr_i8_ptr_Elem_ref_Elem_ref_1415_0a83e(
                &raw mut gtest_ar,
                c"*e3.next_".as_ptr(),
                c"e1".as_ptr(),
                e3.next_,
                &raw const e1,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_32, Message);
                    rt::temp!(t_34, AssertHelper);
                    Message::ctor(t_32.p());
                    let a_33 = t_32.live() as *const Message;
                    AssertHelper::ctor(
                        t_34.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_34.live(), a_33);
                }
            }
        }
        it = base_DoublyThreadedList_Elem_ptr_723e6::base_RemoveAt_iterator_ref_aebfa(&raw mut list, &raw mut it);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    !base_DoublyThreadedList_Elem_ptr_iterator_98ae7::base_op_eq_end_iterator_763a1(
                        &raw mut it,
                        base_DoublyThreadedList_Elem_ptr_723e6::end(&raw const list),
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_35, Message);
                    rt::temp!(t_38, basic_string<i8>);
                    rt::temp!(t_37, AssertHelper);
                    Message::ctor(t_35.p());
                    let a_36 = t_35.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_37.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        136,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_38.p(),
                                &raw const gtest_are_.assertion_result,
                                c"it != list.end()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_38.live()
                        }),
                    );
                    AssertHelper::op_assign(t_37.live(), a_36);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_9af2b::<
                DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem,
            >(
                &raw mut gtest_ar,
                c"e3.next_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e3.next_,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_39, Message);
                    rt::temp!(t_41, AssertHelper);
                    Message::ctor(t_39.p());
                    let a_40 = t_39.live() as *const Message;
                    AssertHelper::ctor(
                        t_41.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        137,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_41.live(), a_40);
                }
            }
        }
        it = base_DoublyThreadedList_Elem_ptr_723e6::begin(&raw const list);
        it = base_DoublyThreadedList_Elem_ptr_723e6::base_RemoveAt_iterator_ref_aebfa(&raw mut list, &raw mut it);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    base_DoublyThreadedList_Elem_ptr_723e6::base_empty_const_a853f(&raw const list),
                ),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_42, Message);
                    rt::temp!(t_45, basic_string<i8>);
                    rt::temp!(t_44, AssertHelper);
                    Message::ctor(t_42.p());
                    let a_43 = t_42.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_44.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        141,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_45.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_45.live()
                        }),
                    );
                    AssertHelper::op_assign(t_44.live(), a_43);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_9af2b::<
                DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem,
            >(
                &raw mut gtest_ar,
                c"e1.next_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e1.next_,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        142,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_9af2b::<
                DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem,
            >(
                &raw mut gtest_ar,
                c"e2.next_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e2.next_,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        143,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_9af2b::<
                DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem,
            >(
                &raw mut gtest_ar,
                c"e3.next_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e3.next_,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_52, Message);
                    rt::temp!(t_54, AssertHelper);
                    Message::ctor(t_52.p());
                    let a_53 = t_52.live() as *const Message;
                    AssertHelper::ctor(
                        t_54.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_54.live(), a_53);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_9af2b::<
                DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem,
            >(
                &raw mut gtest_ar,
                c"e4.next_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e4.next_,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_55, Message);
                    rt::temp!(t_57, AssertHelper);
                    Message::ctor(t_55.p());
                    let a_56 = t_55.live() as *const Message;
                    AssertHelper::ctor(
                        t_57.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_57.live(), a_56);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_9af2b::<
                *mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem,
            >(
                &raw mut gtest_ar,
                c"e1.prev_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e1.prev_,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_9af2b::<
                *mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem,
            >(
                &raw mut gtest_ar,
                c"e2.prev_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e2.prev_,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_9af2b::<
                *mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem,
            >(
                &raw mut gtest_ar,
                c"e3.prev_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e3.prev_,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_64, Message);
                    rt::temp!(t_66, AssertHelper);
                    Message::ctor(t_64.p());
                    let a_65 = t_64.live() as *const Message;
                    AssertHelper::ctor(
                        t_66.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        148,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_66.live(), a_65);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_9af2b::<
                *mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem,
            >(
                &raw mut gtest_ar,
                c"e4.prev_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e4.prev_,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_67, Message);
                    rt::temp!(t_69, AssertHelper);
                    Message::ctor(t_67.p());
                    let a_68 = t_67.live() as *const Message;
                    AssertHelper::ctor(
                        t_69.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        149,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_69.live(), a_68);
                }
            }
        }
    }
}

pub static DoublyThreadedListTest_IteratorTest_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DoublyThreadedListTest_IteratorTest_Test_test_info_() {
    *DoublyThreadedListTest_IteratorTest_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_3849);
            <basic_string<i8>>::ctor_0(t_1.p(), c"DoublyThreadedListTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"IteratorTest".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        80,
                    );
                    t_2.live()
                },
                GetTypeId_DoublyThreadedListTest(),
                SuiteApiResolver::<DoublyThreadedListTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                    80,
                ),
                SuiteApiResolver::<DoublyThreadedListTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                    80,
                ),
                unique_ptr_3849::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<DoublyThreadedListTest_IteratorTest_Test>>(
                        TestFactoryImpl::<DoublyThreadedListTest_IteratorTest_Test>::internal_new_50b78(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl DoublyThreadedListTest_IteratorTest_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DoublyThreadedListTest::dtor(this as *mut DoublyThreadedListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem {
    pub val: i32,
    pub prev_: *mut *mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem,
    pub next_: *mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem,
}

impl DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        (*this).val == (*other).val && (*this).prev_ == (*other).prev_ && (*this).next_ == (*other).next_
    }

    /// Defining getters required by the default DoublyThreadedListTraits.
    #[inline]
    pub unsafe fn prev(this: *mut Self) -> *mut *mut *mut Self { &raw mut (*this).prev_ }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> *mut *mut Self { &raw mut (*this).next_ }
}
