// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/platform/condition-variable-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_5555, unique_ptr_b8db, unique_ptr_ce16, unique_ptr_e3cc,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::{Thread, Thread_Options, Thread_vtable};
use crate::src::base::platform::time::TimeDelta;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperLT_i32_i32;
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
pub struct ConditionVariable_WaitForAfterNofityOnSameThread_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionVariable_WaitForAfterNofityOnSameThread_Test_vtable {
    pub destroy: unsafe fn(*mut ConditionVariable_WaitForAfterNofityOnSameThread_Test),
    pub delete: unsafe fn(*mut ConditionVariable_WaitForAfterNofityOnSameThread_Test),
    pub SetUp: unsafe fn(*mut ConditionVariable_WaitForAfterNofityOnSameThread_Test),
    pub TearDown: unsafe fn(*mut ConditionVariable_WaitForAfterNofityOnSameThread_Test),
    pub TestBody: unsafe fn(*mut ConditionVariable_WaitForAfterNofityOnSameThread_Test),
    pub Setup: unsafe fn(
        *mut ConditionVariable_WaitForAfterNofityOnSameThread_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConditionVariable_WaitForAfterNofityOnSameThread_Test_VTABLE: rt::Const<(
    rt::VTable<ConditionVariable_WaitForAfterNofityOnSameThread_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConditionVariable_WaitForAfterNofityOnSameThread_Test_vtable {
        destroy: ConditionVariable_WaitForAfterNofityOnSameThread_Test::dtor,
        delete: |p0| unsafe {
            ConditionVariable_WaitForAfterNofityOnSameThread_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConditionVariable_WaitForAfterNofityOnSameThread_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConditionVariable_WaitForAfterNofityOnSameThread_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const ConditionVariable_WaitForAfterNofityOnSameThread_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for n in 0..10i32 {
            rt::local!(mutex, Mutex);
            Mutex::ctor(mutex);
            let _mutex = rt::guard(mutex);
            rt::local!(cv, ConditionVariable);
            ConditionVariable::ctor(cv);
            let _cv = rt::guard(cv);
            let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(mutex));
            ConditionVariable::NotifyOne(cv);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ConditionVariable::WaitFor(
                        cv,
                        mutex,
                        &TimeDelta::FromMicroseconds(n as isize),
                    )),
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
                                __data_: c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                                __size_: 65,
                                _of: std::marker::PhantomData,
                            },
                            22,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"cv.WaitFor(&mutex, TimeDelta::FromMicroseconds(n))".as_ptr(),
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
            ConditionVariable::NotifyAll(cv);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ConditionVariable::WaitFor(
                        cv,
                        mutex,
                        &TimeDelta::FromMicroseconds(n as isize),
                    )),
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
                                __data_: c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                                __size_: 65,
                                _of: std::marker::PhantomData,
                            },
                            25,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"cv.WaitFor(&mutex, TimeDelta::FromMicroseconds(n))".as_ptr(),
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
    }
}

pub static ConditionVariable_WaitForAfterNofityOnSameThread_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConditionVariable_WaitForAfterNofityOnSameThread_Test_test_info_() {
    *ConditionVariable_WaitForAfterNofityOnSameThread_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e3cc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ConditionVariable".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WaitForAfterNofityOnSameThread".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    14,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                14,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                14,
            ),
            unique_ptr_e3cc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConditionVariable_WaitForAfterNofityOnSameThread_Test>>(
                    TestFactoryImpl::<ConditionVariable_WaitForAfterNofityOnSameThread_Test>::internal_new_47433(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConditionVariable_WaitForAfterNofityOnSameThread_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadWithMutexAndConditionVariable {
    pub base: Thread,
    pub running_: bool,
    pub finished_: bool,
    pub cv_: ConditionVariable,
    pub mutex_: Mutex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadWithMutexAndConditionVariable_vtable {
    pub destroy: unsafe fn(*mut ThreadWithMutexAndConditionVariable),
    pub delete: unsafe fn(*mut ThreadWithMutexAndConditionVariable),
    pub Run: unsafe fn(*mut ThreadWithMutexAndConditionVariable),
    pub NotifyStartedAndDispatch: unsafe fn(*mut ThreadWithMutexAndConditionVariable),
    pub Dispatch: unsafe fn(*mut ThreadWithMutexAndConditionVariable),
}

impl rt::Destroy for ThreadWithMutexAndConditionVariable {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThreadWithMutexAndConditionVariable) {
        ThreadWithMutexAndConditionVariable::dtor(this)
    }
}

pub static ThreadWithMutexAndConditionVariable_VTABLE: rt::Const<(
    rt::VTable<ThreadWithMutexAndConditionVariable_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadWithMutexAndConditionVariable_vtable {
        destroy: ThreadWithMutexAndConditionVariable::dtor,
        delete: |p0| unsafe {
            ThreadWithMutexAndConditionVariable::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: ThreadWithMutexAndConditionVariable::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl ThreadWithMutexAndConditionVariable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Mutex::dtor(&raw mut (*this).mutex_);
        ConditionVariable::dtor(&raw mut (*this).cv_);
        Thread::dtor(this as *mut Thread);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Thread::ctor(
            this as *mut Thread,
            &Thread_Options::new_i8_ptr_i32(c"ThreadWithMutexAndConditionVariable".as_ptr(), 0),
        );
        (*this).base.vptr = &raw const ThreadWithMutexAndConditionVariable_VTABLE.0.0.slots as *const rt::Table;
        (*this).running_ = false;
        (*this).finished_ = false;
        ConditionVariable::ctor(&raw mut (*this).cv_);
        Mutex::ctor(&raw mut (*this).mutex_);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        (*this).running_ = true;
        ConditionVariable::NotifyOne(&raw mut (*this).cv_);
        while (*this).running_ {
            ConditionVariable::Wait(&raw mut (*this).cv_, &raw mut (*this).mutex_);
        }
        (*this).finished_ = true;
        ConditionVariable::NotifyAll(&raw mut (*this).cv_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionVariable_MultipleThreadsWithSeparateConditionVariables_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionVariable_MultipleThreadsWithSeparateConditionVariables_Test_vtable {
    pub destroy: unsafe fn(*mut ConditionVariable_MultipleThreadsWithSeparateConditionVariables_Test),
    pub delete: unsafe fn(*mut ConditionVariable_MultipleThreadsWithSeparateConditionVariables_Test),
    pub SetUp: unsafe fn(*mut ConditionVariable_MultipleThreadsWithSeparateConditionVariables_Test),
    pub TearDown: unsafe fn(*mut ConditionVariable_MultipleThreadsWithSeparateConditionVariables_Test),
    pub TestBody: unsafe fn(*mut ConditionVariable_MultipleThreadsWithSeparateConditionVariables_Test),
    pub Setup: unsafe fn(
        *mut ConditionVariable_MultipleThreadsWithSeparateConditionVariables_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConditionVariable_MultipleThreadsWithSeparateConditionVariables_Test_VTABLE: rt::Const<(
    rt::VTable<ConditionVariable_MultipleThreadsWithSeparateConditionVariables_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConditionVariable_MultipleThreadsWithSeparateConditionVariables_Test_vtable {
        destroy: ConditionVariable_MultipleThreadsWithSeparateConditionVariables_Test::dtor,
        delete: |p0| unsafe {
            ConditionVariable_MultipleThreadsWithSeparateConditionVariables_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConditionVariable_MultipleThreadsWithSeparateConditionVariables_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConditionVariable_MultipleThreadsWithSeparateConditionVariables_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const ConditionVariable_MultipleThreadsWithSeparateConditionVariables_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(
            threads,
            [ThreadWithMutexAndConditionVariable;
                ConditionVariable_MultipleThreadsWithSeparateConditionVariables_Test_TestBody_kThreadCount as usize]
        );
        rt::construct_array(threads as *mut ThreadWithMutexAndConditionVariable, rt::len(threads), |e_1| {
            ThreadWithMutexAndConditionVariable::ctor(e_1)
        });
        let _threads = rt::guard(threads);
        for n in 0..ConditionVariable_MultipleThreadsWithSeparateConditionVariables_Test_TestBody_kThreadCount {
            let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(
                &raw mut (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).mutex_,
            ));
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).running_,
                    ),
                    expected_result: false,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_2, Message);
                        rt::temp!(t_5, basic_string<i8>);
                        rt::temp!(t_4, AssertHelper);
                        Message::ctor(t_2.p());
                        let a_3 = t_2.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_4.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                                __size_: 65,
                                _of: std::marker::PhantomData,
                            },
                            65,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_5.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"threads[n].running_".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_5.live()
                            }),
                        );
                        AssertHelper::op_assign(t_4.live(), a_3);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).finished_,
                    ),
                    expected_result: false,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_6, Message);
                        rt::temp!(t_9, basic_string<i8>);
                        rt::temp!(t_8, AssertHelper);
                        Message::ctor(t_6.p());
                        let a_7 = t_6.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_8.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                                __size_: 65,
                                _of: std::marker::PhantomData,
                            },
                            66,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_9.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"threads[n].finished_".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_9.live()
                            }),
                        );
                        AssertHelper::op_assign(t_8.live(), a_7);
                    }
                }
            }
            rt::check!(
                Thread::Start((threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize) as *mut Thread),
                V8_Fatal,
                c"threads[n].Start()"
            );
            // Wait for nth thread to start.
            while !(*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).running_ {
                ConditionVariable::Wait(
                    &raw mut (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).cv_,
                    &raw mut (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).mutex_,
                );
            }
        }
        let mut n = ConditionVariable_MultipleThreadsWithSeparateConditionVariables_Test_TestBody_kThreadCount - 1;
        while n >= 0 {
            {
                let _lock_guard_2 = rt::scoped(LockGuard::<Mutex>::new(
                    &raw mut (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).mutex_,
                ));
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(
                            (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).running_,
                        ),
                        expected_result: true,
                    };
                    let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_10, Message);
                            rt::temp!(t_13, basic_string<i8>);
                            rt::temp!(t_12, AssertHelper);
                            Message::ctor(t_10.p());
                            let a_11 = t_10.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_12.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/base/platform/condition-variable-unittest.cc"
                                        .as_ptr(),
                                    __size_: 65,
                                    _of: std::marker::PhantomData,
                                },
                                76,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_13.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"threads[n].running_".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_13.live()
                                }),
                            );
                            AssertHelper::op_assign(t_12.live(), a_11);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(
                            (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).finished_,
                        ),
                        expected_result: false,
                    };
                    let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_14, Message);
                            rt::temp!(t_17, basic_string<i8>);
                            rt::temp!(t_16, AssertHelper);
                            Message::ctor(t_14.p());
                            let a_15 = t_14.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_16.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/base/platform/condition-variable-unittest.cc"
                                        .as_ptr(),
                                    __size_: 65,
                                    _of: std::marker::PhantomData,
                                },
                                77,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_17.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"threads[n].finished_".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_17.live()
                                }),
                            );
                            AssertHelper::op_assign(t_16.live(), a_15);
                        }
                    }
                }
            }
            n = n.wrapping_sub(1);
        }
        for n in 0..ConditionVariable_MultipleThreadsWithSeparateConditionVariables_Test_TestBody_kThreadCount {
            let _lock_guard_3 = rt::scoped(LockGuard::<Mutex>::new(
                &raw mut (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).mutex_,
            ));
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).running_,
                    ),
                    expected_result: true,
                };
                let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_18, Message);
                        rt::temp!(t_21, basic_string<i8>);
                        rt::temp!(t_20, AssertHelper);
                        Message::ctor(t_18.p());
                        let a_19 = t_18.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_20.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                                __size_: 65,
                                _of: std::marker::PhantomData,
                            },
                            82,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_21.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"threads[n].running_".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_21.live()
                            }),
                        );
                        AssertHelper::op_assign(t_20.live(), a_19);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).finished_,
                    ),
                    expected_result: false,
                };
                let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_22, Message);
                        rt::temp!(t_25, basic_string<i8>);
                        rt::temp!(t_24, AssertHelper);
                        Message::ctor(t_22.p());
                        let a_23 = t_22.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_24.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                                __size_: 65,
                                _of: std::marker::PhantomData,
                            },
                            83,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_25.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"threads[n].finished_".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_25.live()
                            }),
                        );
                        AssertHelper::op_assign(t_24.live(), a_23);
                    }
                }
            }
            // Tell the nth thread to quit.
            (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).running_ = false;
            ConditionVariable::NotifyOne(
                &raw mut (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).cv_,
            );
        }
        let mut n = ConditionVariable_MultipleThreadsWithSeparateConditionVariables_Test_TestBody_kThreadCount - 1;
        while n >= 0 {
            {
                // Wait for nth thread to quit.
                let _lock_guard_4 = rt::scoped(LockGuard::<Mutex>::new(
                    &raw mut (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).mutex_,
                ));
                while !(*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).finished_ {
                    ConditionVariable::Wait(
                        &raw mut (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).cv_,
                        &raw mut (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).mutex_,
                    );
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(
                            (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).running_,
                        ),
                        expected_result: false,
                    };
                    let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_26, Message);
                            rt::temp!(t_29, basic_string<i8>);
                            rt::temp!(t_28, AssertHelper);
                            Message::ctor(t_26.p());
                            let a_27 = t_26.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_28.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/base/platform/condition-variable-unittest.cc"
                                        .as_ptr(),
                                    __size_: 65,
                                    _of: std::marker::PhantomData,
                                },
                                95,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_29.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"threads[n].running_".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_29.live()
                                }),
                            );
                            AssertHelper::op_assign(t_28.live(), a_27);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(
                            (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).finished_,
                        ),
                        expected_result: true,
                    };
                    let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_30, Message);
                            rt::temp!(t_33, basic_string<i8>);
                            rt::temp!(t_32, AssertHelper);
                            Message::ctor(t_30.p());
                            let a_31 = t_30.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_32.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/base/platform/condition-variable-unittest.cc"
                                        .as_ptr(),
                                    __size_: 65,
                                    _of: std::marker::PhantomData,
                                },
                                96,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_33.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"threads[n].finished_".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_33.live()
                                }),
                            );
                            AssertHelper::op_assign(t_32.live(), a_31);
                        }
                    }
                }
            }
            n = n.wrapping_sub(1);
        }
        for n in 0..ConditionVariable_MultipleThreadsWithSeparateConditionVariables_Test_TestBody_kThreadCount {
            Thread::Join((threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize) as *mut Thread);
            let _lock_guard_5 = rt::scoped(LockGuard::<Mutex>::new(
                &raw mut (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).mutex_,
            ));
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).running_,
                    ),
                    expected_result: false,
                };
                let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_34, Message);
                        rt::temp!(t_37, basic_string<i8>);
                        rt::temp!(t_36, AssertHelper);
                        Message::ctor(t_34.p());
                        let a_35 = t_34.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_36.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                                __size_: 65,
                                _of: std::marker::PhantomData,
                            },
                            102,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_37.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"threads[n].running_".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_37.live()
                            }),
                        );
                        AssertHelper::op_assign(t_36.live(), a_35);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).finished_,
                    ),
                    expected_result: true,
                };
                let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_38, Message);
                        rt::temp!(t_41, basic_string<i8>);
                        rt::temp!(t_40, AssertHelper);
                        Message::ctor(t_38.p());
                        let a_39 = t_38.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_40.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                                __size_: 65,
                                _of: std::marker::PhantomData,
                            },
                            103,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_41.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"threads[n].finished_".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_41.live()
                            }),
                        );
                        AssertHelper::op_assign(t_40.live(), a_39);
                    }
                }
            }
        }
    }
}

pub static ConditionVariable_MultipleThreadsWithSeparateConditionVariables_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConditionVariable_MultipleThreadsWithSeparateConditionVariables_Test_test_info_() {
    *ConditionVariable_MultipleThreadsWithSeparateConditionVariables_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ce16);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ConditionVariable".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MultipleThreadsWithSeparateConditionVariables".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    59,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                59,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                59,
            ),
            unique_ptr_ce16::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ConditionVariable_MultipleThreadsWithSeparateConditionVariables_Test>,
                >(TestFactoryImpl::<
                    ConditionVariable_MultipleThreadsWithSeparateConditionVariables_Test,
                >::internal_new_09b55());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConditionVariable_MultipleThreadsWithSeparateConditionVariables_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub const ConditionVariable_MultipleThreadsWithSeparateConditionVariables_Test_TestBody_kThreadCount: i32 = 128;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadWithSharedMutexAndConditionVariable {
    pub base: Thread,
    pub running_: bool,
    pub finished_: bool,
    pub cv_: *mut ConditionVariable,
    pub mutex_: *mut Mutex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadWithSharedMutexAndConditionVariable_vtable {
    pub destroy: unsafe fn(*mut ThreadWithSharedMutexAndConditionVariable),
    pub delete: unsafe fn(*mut ThreadWithSharedMutexAndConditionVariable),
    pub Run: unsafe fn(*mut ThreadWithSharedMutexAndConditionVariable),
    pub NotifyStartedAndDispatch: unsafe fn(*mut ThreadWithSharedMutexAndConditionVariable),
    pub Dispatch: unsafe fn(*mut ThreadWithSharedMutexAndConditionVariable),
}

impl rt::Destroy for ThreadWithSharedMutexAndConditionVariable {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThreadWithSharedMutexAndConditionVariable) {
        ThreadWithSharedMutexAndConditionVariable::dtor(this)
    }
}

pub static ThreadWithSharedMutexAndConditionVariable_VTABLE: rt::Const<(
    rt::VTable<ThreadWithSharedMutexAndConditionVariable_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadWithSharedMutexAndConditionVariable_vtable {
        destroy: ThreadWithSharedMutexAndConditionVariable::dtor,
        delete: |p0| unsafe {
            ThreadWithSharedMutexAndConditionVariable::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: ThreadWithSharedMutexAndConditionVariable::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl ThreadWithSharedMutexAndConditionVariable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Thread::ctor(
            this as *mut Thread,
            &Thread_Options::new_i8_ptr_i32(c"ThreadWithSharedMutexAndConditionVariable".as_ptr(), 0),
        );
        (*this).base.vptr = &raw const ThreadWithSharedMutexAndConditionVariable_VTABLE.0.0.slots as *const rt::Table;
        (*this).running_ = false;
        (*this).finished_ = false;
        (*this).cv_ = std::ptr::null_mut::<ConditionVariable>();
        (*this).mutex_ = std::ptr::null_mut::<Mutex>();
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let _lock_guard = rt::scoped(LockGuard::<Mutex>::new((*this).mutex_));
        (*this).running_ = true;
        ConditionVariable::NotifyAll((*this).cv_);
        while (*this).running_ {
            ConditionVariable::Wait((*this).cv_, (*this).mutex_);
        }
        (*this).finished_ = true;
        ConditionVariable::NotifyAll((*this).cv_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionVariable_MultipleThreadsWithSharedSeparateConditionVariables_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionVariable_MultipleThreadsWithSharedSeparateConditionVariables_Test_vtable {
    pub destroy: unsafe fn(*mut ConditionVariable_MultipleThreadsWithSharedSeparateConditionVariables_Test),
    pub delete: unsafe fn(*mut ConditionVariable_MultipleThreadsWithSharedSeparateConditionVariables_Test),
    pub SetUp: unsafe fn(*mut ConditionVariable_MultipleThreadsWithSharedSeparateConditionVariables_Test),
    pub TearDown: unsafe fn(*mut ConditionVariable_MultipleThreadsWithSharedSeparateConditionVariables_Test),
    pub TestBody: unsafe fn(*mut ConditionVariable_MultipleThreadsWithSharedSeparateConditionVariables_Test),
    pub Setup: unsafe fn(
        *mut ConditionVariable_MultipleThreadsWithSharedSeparateConditionVariables_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConditionVariable_MultipleThreadsWithSharedSeparateConditionVariables_Test_VTABLE: rt::Const<(
    rt::VTable<ConditionVariable_MultipleThreadsWithSharedSeparateConditionVariables_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConditionVariable_MultipleThreadsWithSharedSeparateConditionVariables_Test_vtable {
        destroy: ConditionVariable_MultipleThreadsWithSharedSeparateConditionVariables_Test::dtor,
        delete: |p0| unsafe {
            ConditionVariable_MultipleThreadsWithSharedSeparateConditionVariables_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConditionVariable_MultipleThreadsWithSharedSeparateConditionVariables_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConditionVariable_MultipleThreadsWithSharedSeparateConditionVariables_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const ConditionVariable_MultipleThreadsWithSharedSeparateConditionVariables_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(
            threads,
            [ThreadWithSharedMutexAndConditionVariable;
                ConditionVariable_MultipleThreadsWithSharedSeparateConditionVariables_Test_TestBody_kThreadCount
                    as usize]
        );
        rt::construct_array(threads as *mut ThreadWithSharedMutexAndConditionVariable, rt::len(threads), |e_1| {
            ThreadWithSharedMutexAndConditionVariable::ctor(e_1)
        });
        let _threads = rt::guard(threads);
        rt::local!(cv, ConditionVariable);
        ConditionVariable::ctor(cv);
        let _cv = rt::guard(cv);
        rt::local!(mutex, Mutex);
        Mutex::ctor(mutex);
        let _mutex = rt::guard(mutex);
        for n in 0..ConditionVariable_MultipleThreadsWithSharedSeparateConditionVariables_Test_TestBody_kThreadCount {
            (*(threads as *mut ThreadWithSharedMutexAndConditionVariable).offset(n as isize)).mutex_ = mutex;
            (*(threads as *mut ThreadWithSharedMutexAndConditionVariable).offset(n as isize)).cv_ = cv;
        }
        // Start all threads.
        {
            let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(mutex));
            for n in 0..ConditionVariable_MultipleThreadsWithSharedSeparateConditionVariables_Test_TestBody_kThreadCount
            {
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(
                            (*(threads as *mut ThreadWithSharedMutexAndConditionVariable).offset(n as isize)).running_,
                        ),
                        expected_result: false,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_5, basic_string<i8>);
                            rt::temp!(t_4, AssertHelper);
                            Message::ctor(t_2.p());
                            let a_3 = t_2.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_4.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/base/platform/condition-variable-unittest.cc"
                                        .as_ptr(),
                                    __size_: 65,
                                    _of: std::marker::PhantomData,
                                },
                                154,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_5.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"threads[n].running_".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_5.live()
                                }),
                            );
                            AssertHelper::op_assign(t_4.live(), a_3);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(
                            (*(threads as *mut ThreadWithSharedMutexAndConditionVariable).offset(n as isize)).finished_,
                        ),
                        expected_result: false,
                    };
                    let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_6, Message);
                            rt::temp!(t_9, basic_string<i8>);
                            rt::temp!(t_8, AssertHelper);
                            Message::ctor(t_6.p());
                            let a_7 = t_6.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_8.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/base/platform/condition-variable-unittest.cc"
                                        .as_ptr(),
                                    __size_: 65,
                                    _of: std::marker::PhantomData,
                                },
                                155,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_9.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"threads[n].finished_".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_9.live()
                                }),
                            );
                            AssertHelper::op_assign(t_8.live(), a_7);
                        }
                    }
                }
                rt::check!(
                    Thread::Start(
                        (threads as *mut ThreadWithSharedMutexAndConditionVariable).offset(n as isize) as *mut Thread
                    ),
                    V8_Fatal,
                    c"threads[n].Start()"
                );
            }
        }
        // Wait for all threads to start.
        {
            let _lock_guard_2 = rt::scoped(LockGuard::<Mutex>::new(mutex));
            let mut n =
                ConditionVariable_MultipleThreadsWithSharedSeparateConditionVariables_Test_TestBody_kThreadCount - 1;
            while n >= 0 {
                while !(*(threads as *mut ThreadWithSharedMutexAndConditionVariable).offset(n as isize)).running_ {
                    ConditionVariable::Wait(cv, mutex);
                }
                n = n.wrapping_sub(1);
            }
        }
        // Make sure that all threads are running.
        {
            let _lock_guard_3 = rt::scoped(LockGuard::<Mutex>::new(mutex));
            for n in 0..ConditionVariable_MultipleThreadsWithSharedSeparateConditionVariables_Test_TestBody_kThreadCount
            {
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(
                            (*(threads as *mut ThreadWithSharedMutexAndConditionVariable).offset(n as isize)).running_,
                        ),
                        expected_result: true,
                    };
                    let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_10, Message);
                            rt::temp!(t_13, basic_string<i8>);
                            rt::temp!(t_12, AssertHelper);
                            Message::ctor(t_10.p());
                            let a_11 = t_10.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_12.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/base/platform/condition-variable-unittest.cc"
                                        .as_ptr(),
                                    __size_: 65,
                                    _of: std::marker::PhantomData,
                                },
                                174,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_13.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"threads[n].running_".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_13.live()
                                }),
                            );
                            AssertHelper::op_assign(t_12.live(), a_11);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(
                            (*(threads as *mut ThreadWithSharedMutexAndConditionVariable).offset(n as isize)).finished_,
                        ),
                        expected_result: false,
                    };
                    let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_14, Message);
                            rt::temp!(t_17, basic_string<i8>);
                            rt::temp!(t_16, AssertHelper);
                            Message::ctor(t_14.p());
                            let a_15 = t_14.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_16.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/base/platform/condition-variable-unittest.cc"
                                        .as_ptr(),
                                    __size_: 65,
                                    _of: std::marker::PhantomData,
                                },
                                175,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_17.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"threads[n].finished_".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_17.live()
                                }),
                            );
                            AssertHelper::op_assign(t_16.live(), a_15);
                        }
                    }
                }
            }
        }
        // Tell all threads to quit.
        {
            let _lock_guard_4 = rt::scoped(LockGuard::<Mutex>::new(mutex));
            let mut n =
                ConditionVariable_MultipleThreadsWithSharedSeparateConditionVariables_Test_TestBody_kThreadCount - 1;
            while n >= 0 {
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(
                            (*(threads as *mut ThreadWithSharedMutexAndConditionVariable).offset(n as isize)).running_,
                        ),
                        expected_result: true,
                    };
                    let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_18, Message);
                            rt::temp!(t_21, basic_string<i8>);
                            rt::temp!(t_20, AssertHelper);
                            Message::ctor(t_18.p());
                            let a_19 = t_18.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_20.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/base/platform/condition-variable-unittest.cc"
                                        .as_ptr(),
                                    __size_: 65,
                                    _of: std::marker::PhantomData,
                                },
                                183,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_21.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"threads[n].running_".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_21.live()
                                }),
                            );
                            AssertHelper::op_assign(t_20.live(), a_19);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(
                            (*(threads as *mut ThreadWithSharedMutexAndConditionVariable).offset(n as isize)).finished_,
                        ),
                        expected_result: false,
                    };
                    let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_22, Message);
                            rt::temp!(t_25, basic_string<i8>);
                            rt::temp!(t_24, AssertHelper);
                            Message::ctor(t_22.p());
                            let a_23 = t_22.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_24.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/base/platform/condition-variable-unittest.cc"
                                        .as_ptr(),
                                    __size_: 65,
                                    _of: std::marker::PhantomData,
                                },
                                184,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_25.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"threads[n].finished_".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_25.live()
                                }),
                            );
                            AssertHelper::op_assign(t_24.live(), a_23);
                        }
                    }
                }
                // Tell the nth thread to quit.
                (*(threads as *mut ThreadWithSharedMutexAndConditionVariable).offset(n as isize)).running_ = false;
                n = n.wrapping_sub(1);
            }
            ConditionVariable::NotifyAll(cv);
        }
        // Wait for all threads to quit.
        {
            let _lock_guard_5 = rt::scoped(LockGuard::<Mutex>::new(mutex));
            for n in 0..ConditionVariable_MultipleThreadsWithSharedSeparateConditionVariables_Test_TestBody_kThreadCount
            {
                while !(*(threads as *mut ThreadWithSharedMutexAndConditionVariable).offset(n as isize)).finished_ {
                    ConditionVariable::Wait(cv, mutex);
                }
            }
        }
        // Make sure all threads are finished.
        {
            let _lock_guard_6 = rt::scoped(LockGuard::<Mutex>::new(mutex));
            let mut n =
                ConditionVariable_MultipleThreadsWithSharedSeparateConditionVariables_Test_TestBody_kThreadCount - 1;
            while n >= 0 {
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(
                            (*(threads as *mut ThreadWithSharedMutexAndConditionVariable).offset(n as isize)).running_,
                        ),
                        expected_result: false,
                    };
                    let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_26, Message);
                            rt::temp!(t_29, basic_string<i8>);
                            rt::temp!(t_28, AssertHelper);
                            Message::ctor(t_26.p());
                            let a_27 = t_26.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_28.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/base/platform/condition-variable-unittest.cc"
                                        .as_ptr(),
                                    __size_: 65,
                                    _of: std::marker::PhantomData,
                                },
                                205,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_29.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"threads[n].running_".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_29.live()
                                }),
                            );
                            AssertHelper::op_assign(t_28.live(), a_27);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(
                            (*(threads as *mut ThreadWithSharedMutexAndConditionVariable).offset(n as isize)).finished_,
                        ),
                        expected_result: true,
                    };
                    let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_30, Message);
                            rt::temp!(t_33, basic_string<i8>);
                            rt::temp!(t_32, AssertHelper);
                            Message::ctor(t_30.p());
                            let a_31 = t_30.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_32.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/base/platform/condition-variable-unittest.cc"
                                        .as_ptr(),
                                    __size_: 65,
                                    _of: std::marker::PhantomData,
                                },
                                206,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_33.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"threads[n].finished_".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_33.live()
                                }),
                            );
                            AssertHelper::op_assign(t_32.live(), a_31);
                        }
                    }
                }
                n = n.wrapping_sub(1);
            }
        }
        // Join all threads.
        for n in 0..ConditionVariable_MultipleThreadsWithSharedSeparateConditionVariables_Test_TestBody_kThreadCount {
            Thread::Join((threads as *mut ThreadWithSharedMutexAndConditionVariable).offset(n as isize) as *mut Thread);
        }
    }
}

pub static ConditionVariable_MultipleThreadsWithSharedSeparateConditionVariables_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_ConditionVariable_MultipleThreadsWithSharedSeparateConditionVariables_Test_test_info_() {
    *ConditionVariable_MultipleThreadsWithSharedSeparateConditionVariables_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b8db);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ConditionVariable".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MultipleThreadsWithSharedSeparateConditionVariables".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    139,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                139,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                139,
            ),
            unique_ptr_b8db::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ConditionVariable_MultipleThreadsWithSharedSeparateConditionVariables_Test>,
                >(TestFactoryImpl::<
                    ConditionVariable_MultipleThreadsWithSharedSeparateConditionVariables_Test,
                >::internal_new_abc4f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConditionVariable_MultipleThreadsWithSharedSeparateConditionVariables_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub const ConditionVariable_MultipleThreadsWithSharedSeparateConditionVariables_Test_TestBody_kThreadCount: i32 = 128;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopIncrementThread {
    pub base: Thread,
    pub rem_: i32,
    pub counter_: *mut i32,
    pub limit_: i32,
    pub thread_count_: i32,
    pub cv_: *mut ConditionVariable,
    pub mutex_: *mut Mutex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopIncrementThread_vtable {
    pub destroy: unsafe fn(*mut LoopIncrementThread),
    pub delete: unsafe fn(*mut LoopIncrementThread),
    pub Run: unsafe fn(*mut LoopIncrementThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut LoopIncrementThread),
    pub Dispatch: unsafe fn(*mut LoopIncrementThread),
}

pub static LoopIncrementThread_VTABLE: rt::Const<(rt::VTable<LoopIncrementThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoopIncrementThread_vtable {
            destroy: LoopIncrementThread::dtor,
            delete: |p0| unsafe {
                LoopIncrementThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: LoopIncrementThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl LoopIncrementThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        rem: i32,
        counter: *mut i32,
        limit: i32,
        thread_count: i32,
        cv: *mut ConditionVariable,
        mutex: *mut Mutex,
    ) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"LoopIncrementThread".as_ptr(), 0));
        (*this).base.vptr = &raw const LoopIncrementThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).rem_ = rem;
        (*this).counter_ = counter;
        (*this).limit_ = limit;
        (*this).thread_count_ = thread_count;
        (*this).cv_ = cv;
        (*this).mutex_ = mutex;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(
                &raw mut gtest_ar,
                c"rem".as_ptr(),
                c"thread_count".as_ptr(),
                &raw const rem,
                &raw const thread_count,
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
                        c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                        230,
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
                c"0".as_ptr(),
                c"limit % thread_count".as_ptr(),
                &0,
                &rt::rem(limit, thread_count),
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
                        c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                        231,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let mut last_count: i32 = -1;
        loop {
            let _lock_guard = rt::scoped(LockGuard::<Mutex>::new((*this).mutex_));
            let mut count = *(*this).counter_;
            while rt::rem(count, (*this).thread_count_) != (*this).rem_ && count < (*this).limit_ {
                ConditionVariable::Wait((*this).cv_, (*this).mutex_);
                count = *(*this).counter_;
            }
            if count >= (*this).limit_ {
                break;
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"*counter_".as_ptr(),
                    c"count".as_ptr(),
                    (*this).counter_,
                    &raw const count,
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
                            c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                            244,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            if last_count != -1 {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(
                        &raw mut gtest_ar,
                        c"last_count + (thread_count_ - 1)".as_ptr(),
                        c"count".as_ptr(),
                        &last_count.wrapping_add((*this).thread_count_.wrapping_sub(1)),
                        &raw const count,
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
                                c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                                246,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_6.live(), a_5);
                        }
                    }
                }
            }
            count = count.wrapping_add(1);
            *(*this).counter_ = count;
            last_count = count;
            ConditionVariable::NotifyAll((*this).cv_);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionVariable_LoopIncrement_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionVariable_LoopIncrement_Test_vtable {
    pub destroy: unsafe fn(*mut ConditionVariable_LoopIncrement_Test),
    pub delete: unsafe fn(*mut ConditionVariable_LoopIncrement_Test),
    pub SetUp: unsafe fn(*mut ConditionVariable_LoopIncrement_Test),
    pub TearDown: unsafe fn(*mut ConditionVariable_LoopIncrement_Test),
    pub TestBody: unsafe fn(*mut ConditionVariable_LoopIncrement_Test),
    pub Setup: unsafe fn(*mut ConditionVariable_LoopIncrement_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConditionVariable_LoopIncrement_Test_VTABLE: rt::Const<(
    rt::VTable<ConditionVariable_LoopIncrement_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConditionVariable_LoopIncrement_Test_vtable {
        destroy: ConditionVariable_LoopIncrement_Test::dtor,
        delete: |p0| unsafe {
            ConditionVariable_LoopIncrement_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConditionVariable_LoopIncrement_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConditionVariable_LoopIncrement_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ConditionVariable_LoopIncrement_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(mutex, Mutex);
        Mutex::ctor(mutex);
        let _mutex = rt::guard(mutex);
        rt::local!(cv, ConditionVariable);
        ConditionVariable::ctor(cv);
        let _cv = rt::guard(cv);
        for thread_count in 1..ConditionVariable_LoopIncrement_Test_TestBody_kMaxThreadCount {
            let limit = thread_count.wrapping_mul(10);
            let mut counter: i32 = 0;
            // Setup the threads.
            let threads = rt::operator_new(rt::array_size::<*mut Thread>(thread_count as usize, 0)) as *mut *mut Thread;
            for n in 0..thread_count {
                let p_2 = rt::operator_new(size_of::<LoopIncrementThread>()) as *mut LoopIncrementThread;
                LoopIncrementThread::ctor(p_2, n, &raw mut counter, limit, thread_count, cv, mutex);
                *threads.offset(n as isize) = p_2 as *mut Thread;
            }
            // Start all threads.
            let mut n = thread_count.wrapping_sub(1);
            while n >= 0 {
                rt::check!(Thread::Start(*threads.offset(n as isize)), V8_Fatal, c"threads[n]->Start()");
                n = n.wrapping_sub(1);
            }
            // Join and cleanup all threads.
            for n in 0..thread_count {
                Thread::Join(*threads.offset(n as isize));
                let p_3 = *threads.offset(n as isize);
                if !p_3.is_null() {
                    ((**(p_3 as *const *const Thread_vtable)).delete)(p_3);
                }
            }
            if !threads.is_null() {
                rt::operator_delete(threads as *mut rt::c_void);
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"limit".as_ptr(),
                    c"counter".as_ptr(),
                    &raw const limit,
                    &raw const counter,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                            294,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        }
    }
}

pub static ConditionVariable_LoopIncrement_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConditionVariable_LoopIncrement_Test_test_info_() {
    *ConditionVariable_LoopIncrement_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5555);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ConditionVariable".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LoopIncrement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    267,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                267,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                267,
            ),
            unique_ptr_5555::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<ConditionVariable_LoopIncrement_Test>>(TestFactoryImpl::<
                        ConditionVariable_LoopIncrement_Test,
                    >::internal_new_78e58(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConditionVariable_LoopIncrement_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub const ConditionVariable_LoopIncrement_Test_TestBody_kMaxThreadCount: i32 = 16;
