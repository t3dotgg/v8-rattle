// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/platform/condition-variable-unittest.cc

use crate::lib::memory::{
    UniquePtrConditionVariableLoopIncrementTest,
    UniquePtrConditionVariableMultipleThreadsWithSeparateConditionVariablesTest,
    UniquePtrConditionVariableMultipleThreadsWithSharedSeparateConditionVariablesTest,
    UniquePtrConditionVariableWaitForAfterNofityOnSameThreadTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::check;
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::{Thread, ThreadOptions, ThreadVtable};
use crate::src::base::platform::time::TimeDelta;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_lt_i32;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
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
pub struct ConditionVariableWaitForAfterNofityOnSameThreadTest {
    pub base: Test,
}

impl ConditionVariableWaitForAfterNofityOnSameThreadTest {
    pub unsafe fn test_body(this: *mut Self) {
        for n in 0..10i32 {
            rt::object!(mutex = Mutex::construct());
            rt::object!(cv = ConditionVariable::construct());
            let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(mutex));
            ConditionVariable::notify_one(cv);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ConditionVariable::wait_for(
                            cv,
                            mutex,
                            &TimeDelta::from_microseconds(n as isize)
                        )),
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
                                __data: c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                                __size: 65,
                                _of: std::marker::PhantomData,
                            },
                            22,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"cv.WaitFor(&mutex, TimeDelta::FromMicroseconds(n))".as_ptr(),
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
            ConditionVariable::notify_all(cv);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ConditionVariable::wait_for(
                            cv,
                            mutex,
                            &TimeDelta::from_microseconds(n as isize)
                        )),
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
                                __data: c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                                __size: 65,
                                _of: std::marker::PhantomData,
                            },
                            25,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"cv.WaitFor(&mutex, TimeDelta::FromMicroseconds(n))".as_ptr(),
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
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConditionVariableWaitForAfterNofityOnSameThreadTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConditionVariable".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WaitForAfterNofityOnSameThread".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                14,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                14,
            ),
            UniquePtrConditionVariableWaitForAfterNofityOnSameThreadTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConditionVariableWaitForAfterNofityOnSameThreadTest>>(TestFactoryImplVtable::<ConditionVariableWaitForAfterNofityOnSameThreadTest>::new_condition_variable_wait_for_after_nofity_on_same_thread_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConditionVariableWaitForAfterNofityOnSameThreadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const CONDITION_VARIABLE_WAIT_FOR_AFTER_NOFITY_ON_SAME_THREAD_TEST_VTABLE.0.0.slots
            as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionVariableWaitForAfterNofityOnSameThreadTestVtable {
    pub destroy: unsafe fn(*mut ConditionVariableWaitForAfterNofityOnSameThreadTest),
    pub delete: unsafe fn(*mut ConditionVariableWaitForAfterNofityOnSameThreadTest),
    pub set_up: unsafe fn(*mut ConditionVariableWaitForAfterNofityOnSameThreadTest),
    pub tear_down: unsafe fn(*mut ConditionVariableWaitForAfterNofityOnSameThreadTest),
    pub test_body: unsafe fn(*mut ConditionVariableWaitForAfterNofityOnSameThreadTest),
    pub setup:
        unsafe fn(*mut ConditionVariableWaitForAfterNofityOnSameThreadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONDITION_VARIABLE_WAIT_FOR_AFTER_NOFITY_ON_SAME_THREAD_TEST_VTABLE: rt::Const<(
    rt::VTable<ConditionVariableWaitForAfterNofityOnSameThreadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConditionVariableWaitForAfterNofityOnSameThreadTestVtable {
        destroy: ConditionVariableWaitForAfterNofityOnSameThreadTest::destroy,
        delete: |p0| unsafe {
            ConditionVariableWaitForAfterNofityOnSameThreadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConditionVariableWaitForAfterNofityOnSameThreadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadWithMutexAndConditionVariable {
    pub base: Thread,
    pub running: bool,
    pub finished: bool,
    pub cv: ConditionVariable,
    pub mutex: Mutex,
}

impl ThreadWithMutexAndConditionVariable {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Mutex::destroy(&raw mut (*this).mutex);
        ConditionVariable::destroy(&raw mut (*this).cv);
        Thread::destroy(this as *mut Thread);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Thread::construct(
            this as *mut Thread,
            &ThreadOptions::with_name(c"ThreadWithMutexAndConditionVariable".as_ptr(), 0),
        );
        (*this).base.vptr = &raw const THREAD_WITH_MUTEX_AND_CONDITION_VARIABLE_VTABLE.0.0.slots as *const rt::Table;
        (*this).running = false;
        (*this).finished = false;
        ConditionVariable::construct(&raw mut (*this).cv);
        Mutex::construct(&raw mut (*this).mutex);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        (*this).running = true;
        ConditionVariable::notify_one(&raw mut (*this).cv);
        while (*this).running {
            ConditionVariable::wait(&raw mut (*this).cv, &raw mut (*this).mutex);
        }
        (*this).finished = true;
        ConditionVariable::notify_all(&raw mut (*this).cv);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadWithMutexAndConditionVariableVtable {
    pub destroy: unsafe fn(*mut ThreadWithMutexAndConditionVariable),
    pub delete: unsafe fn(*mut ThreadWithMutexAndConditionVariable),
    pub run: unsafe fn(*mut ThreadWithMutexAndConditionVariable),
    pub notify_started_and_dispatch: unsafe fn(*mut ThreadWithMutexAndConditionVariable),
    pub dispatch: unsafe fn(*mut ThreadWithMutexAndConditionVariable),
}

impl rt::Destroy for ThreadWithMutexAndConditionVariable {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThreadWithMutexAndConditionVariable) {
        ThreadWithMutexAndConditionVariable::destroy(this)
    }
}

pub static THREAD_WITH_MUTEX_AND_CONDITION_VARIABLE_VTABLE: rt::Const<(
    rt::VTable<ThreadWithMutexAndConditionVariableVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadWithMutexAndConditionVariableVtable {
        destroy: ThreadWithMutexAndConditionVariable::destroy,
        delete: |p0| unsafe {
            ThreadWithMutexAndConditionVariable::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: ThreadWithMutexAndConditionVariable::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionVariableMultipleThreadsWithSeparateConditionVariablesTest {
    pub base: Test,
}

impl ConditionVariableMultipleThreadsWithSeparateConditionVariablesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(threads, [ThreadWithMutexAndConditionVariable; THREAD_COUNT as usize]);
        rt::construct_array(threads as *mut ThreadWithMutexAndConditionVariable, rt::len(threads), |e_1| {
            ThreadWithMutexAndConditionVariable::construct(e_1)
        });
        let _threads = rt::guard(threads);
        for n in 0..THREAD_COUNT {
            let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(
                &raw mut (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).mutex,
            ));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).running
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
                                __data: c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                                __size: 65,
                                _of: std::marker::PhantomData,
                            },
                            65,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"threads[n].running_".as_ptr(),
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
                        assertion_result: AssertionResult::from_bool(
                            (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).finished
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
                                __data: c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                                __size: 65,
                                _of: std::marker::PhantomData,
                            },
                            66,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"threads[n].finished_".as_ptr(),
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
            check!(
                Thread::start((threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize) as *mut Thread),
                c"threads[n].Start()"
            );
            // Wait for nth thread to start.
            while !(*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).running {
                ConditionVariable::wait(
                    &raw mut (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).cv,
                    &raw mut (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).mutex,
                );
            }
        }
        let mut n = THREAD_COUNT - 1;
        while n >= 0 {
            {
                let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(
                    &raw mut (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).mutex,
                ));
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(
                                (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).running
                            ),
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
                                    __data: c"../../test/unittests/base/platform/condition-variable-unittest.cc"
                                        .as_ptr(),
                                    __size: 65,
                                    _of: std::marker::PhantomData,
                                },
                                76,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"threads[n].running_".as_ptr(),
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
                            assertion_result: AssertionResult::from_bool(
                                (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).finished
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
                                    __data: c"../../test/unittests/base/platform/condition-variable-unittest.cc"
                                        .as_ptr(),
                                    __size: 65,
                                    _of: std::marker::PhantomData,
                                },
                                77,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"threads[n].finished_".as_ptr(),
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
            n -= 1;
        }
        for n in 0..THREAD_COUNT {
            let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(
                &raw mut (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).mutex,
            ));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).running
                        ),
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
                                __data: c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                                __size: 65,
                                _of: std::marker::PhantomData,
                            },
                            82,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"threads[n].running_".as_ptr(),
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
                        assertion_result: AssertionResult::from_bool(
                            (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).finished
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
                                __data: c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                                __size: 65,
                                _of: std::marker::PhantomData,
                            },
                            83,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"threads[n].finished_".as_ptr(),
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
            // Tell the nth thread to quit.
            (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).running = false;
            ConditionVariable::notify_one(
                &raw mut (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).cv,
            );
        }
        let mut n = THREAD_COUNT - 1;
        while n >= 0 {
            {
                // Wait for nth thread to quit.
                let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(
                    &raw mut (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).mutex,
                ));
                while !(*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).finished {
                    ConditionVariable::wait(
                        &raw mut (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).cv,
                        &raw mut (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).mutex,
                    );
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(
                                (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).running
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
                                    __data: c"../../test/unittests/base/platform/condition-variable-unittest.cc"
                                        .as_ptr(),
                                    __size: 65,
                                    _of: std::marker::PhantomData,
                                },
                                95,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"threads[n].running_".as_ptr(),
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
                            assertion_result: AssertionResult::from_bool(
                                (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).finished
                            ),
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
                                    __data: c"../../test/unittests/base/platform/condition-variable-unittest.cc"
                                        .as_ptr(),
                                    __size: 65,
                                    _of: std::marker::PhantomData,
                                },
                                96,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"threads[n].finished_".as_ptr(),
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
            n -= 1;
        }
        for n in 0..THREAD_COUNT {
            Thread::join((threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize) as *mut Thread);
            let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(
                &raw mut (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).mutex,
            ));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).running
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
                                __data: c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                                __size: 65,
                                _of: std::marker::PhantomData,
                            },
                            102,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"threads[n].running_".as_ptr(),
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
                        assertion_result: AssertionResult::from_bool(
                            (*(threads as *mut ThreadWithMutexAndConditionVariable).offset(n as isize)).finished
                        ),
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
                                __data: c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                                __size: 65,
                                _of: std::marker::PhantomData,
                            },
                            103,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"threads[n].finished_".as_ptr(),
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
}

pub static CONDITION_VARIABLE_MULTIPLE_THREADS_WITH_SEPARATE_CONDITION_VARIABLES_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_condition_variable_multiple_threads_with_separate_condition_variables_test_test_info() {
    *CONDITION_VARIABLE_MULTIPLE_THREADS_WITH_SEPARATE_CONDITION_VARIABLES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConditionVariableMultipleThreadsWithSeparateConditionVariablesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConditionVariable".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MultipleThreadsWithSeparateConditionVariables".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                59,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                59,
            ),
            UniquePtrConditionVariableMultipleThreadsWithSeparateConditionVariablesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConditionVariableMultipleThreadsWithSeparateConditionVariablesTest>>(TestFactoryImplVtable::<ConditionVariableMultipleThreadsWithSeparateConditionVariablesTest>::new_condition_variable_multiple_threads_with_separate_condition_variables_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const THREAD_COUNT: i32 = 128;

impl ConditionVariableMultipleThreadsWithSeparateConditionVariablesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const CONDITION_VARIABLE_MULTIPLE_THREADS_WITH_SEPARATE_CONDITION_VARIABLES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionVariableMultipleThreadsWithSeparateConditionVariablesTestVtable {
    pub destroy: unsafe fn(*mut ConditionVariableMultipleThreadsWithSeparateConditionVariablesTest),
    pub delete: unsafe fn(*mut ConditionVariableMultipleThreadsWithSeparateConditionVariablesTest),
    pub set_up: unsafe fn(*mut ConditionVariableMultipleThreadsWithSeparateConditionVariablesTest),
    pub tear_down: unsafe fn(*mut ConditionVariableMultipleThreadsWithSeparateConditionVariablesTest),
    pub test_body: unsafe fn(*mut ConditionVariableMultipleThreadsWithSeparateConditionVariablesTest),
    pub setup: unsafe fn(
        *mut ConditionVariableMultipleThreadsWithSeparateConditionVariablesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONDITION_VARIABLE_MULTIPLE_THREADS_WITH_SEPARATE_CONDITION_VARIABLES_TEST_VTABLE: rt::Const<(
    rt::VTable<ConditionVariableMultipleThreadsWithSeparateConditionVariablesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConditionVariableMultipleThreadsWithSeparateConditionVariablesTestVtable {
        destroy: ConditionVariableMultipleThreadsWithSeparateConditionVariablesTest::destroy,
        delete: |p0| unsafe {
            ConditionVariableMultipleThreadsWithSeparateConditionVariablesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConditionVariableMultipleThreadsWithSeparateConditionVariablesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadWithSharedMutexAndConditionVariable {
    pub base: Thread,
    pub running: bool,
    pub finished: bool,
    pub cv: *mut ConditionVariable,
    pub mutex: *mut Mutex,
}

impl ThreadWithSharedMutexAndConditionVariable {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Thread::construct(
            this as *mut Thread,
            &ThreadOptions::with_name(c"ThreadWithSharedMutexAndConditionVariable".as_ptr(), 0),
        );
        (*this).base.vptr =
            &raw const THREAD_WITH_SHARED_MUTEX_AND_CONDITION_VARIABLE_VTABLE.0.0.slots as *const rt::Table;
        (*this).running = false;
        (*this).finished = false;
        (*this).cv = std::ptr::null_mut::<ConditionVariable>();
        (*this).mutex = std::ptr::null_mut::<Mutex>();
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        let _lock_guard = rt::scoped(LockGuard::<Mutex>::new((*this).mutex));
        (*this).running = true;
        ConditionVariable::notify_all((*this).cv);
        while (*this).running {
            ConditionVariable::wait((*this).cv, (*this).mutex);
        }
        (*this).finished = true;
        ConditionVariable::notify_all((*this).cv);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadWithSharedMutexAndConditionVariableVtable {
    pub destroy: unsafe fn(*mut ThreadWithSharedMutexAndConditionVariable),
    pub delete: unsafe fn(*mut ThreadWithSharedMutexAndConditionVariable),
    pub run: unsafe fn(*mut ThreadWithSharedMutexAndConditionVariable),
    pub notify_started_and_dispatch: unsafe fn(*mut ThreadWithSharedMutexAndConditionVariable),
    pub dispatch: unsafe fn(*mut ThreadWithSharedMutexAndConditionVariable),
}

impl rt::Destroy for ThreadWithSharedMutexAndConditionVariable {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThreadWithSharedMutexAndConditionVariable) {
        ThreadWithSharedMutexAndConditionVariable::destroy(this)
    }
}

pub static THREAD_WITH_SHARED_MUTEX_AND_CONDITION_VARIABLE_VTABLE: rt::Const<(
    rt::VTable<ThreadWithSharedMutexAndConditionVariableVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadWithSharedMutexAndConditionVariableVtable {
        destroy: ThreadWithSharedMutexAndConditionVariable::destroy,
        delete: |p0| unsafe {
            ThreadWithSharedMutexAndConditionVariable::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: ThreadWithSharedMutexAndConditionVariable::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionVariableMultipleThreadsWithSharedSeparateConditionVariablesTest {
    pub base: Test,
}

impl ConditionVariableMultipleThreadsWithSharedSeparateConditionVariablesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(threads, [ThreadWithSharedMutexAndConditionVariable; TEST_BODY_THREAD_COUNT as usize]);
        rt::construct_array(threads as *mut ThreadWithSharedMutexAndConditionVariable, rt::len(threads), |e_1| {
            ThreadWithSharedMutexAndConditionVariable::construct(e_1)
        });
        let _threads = rt::guard(threads);
        rt::object!(cv = ConditionVariable::construct());
        rt::object!(mutex = Mutex::construct());
        for n in 0..TEST_BODY_THREAD_COUNT {
            (*(threads as *mut ThreadWithSharedMutexAndConditionVariable).offset(n as isize)).mutex = mutex;
            (*(threads as *mut ThreadWithSharedMutexAndConditionVariable).offset(n as isize)).cv = cv;
        }
        // Start all threads.
        {
            let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(mutex));
            for n in 0..TEST_BODY_THREAD_COUNT {
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(
                                (*(threads as *mut ThreadWithSharedMutexAndConditionVariable).offset(n as isize))
                                    .running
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
                                    __data: c"../../test/unittests/base/platform/condition-variable-unittest.cc"
                                        .as_ptr(),
                                    __size: 65,
                                    _of: std::marker::PhantomData,
                                },
                                154,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"threads[n].running_".as_ptr(),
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
                            assertion_result: AssertionResult::from_bool(
                                (*(threads as *mut ThreadWithSharedMutexAndConditionVariable).offset(n as isize))
                                    .finished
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
                                    __data: c"../../test/unittests/base/platform/condition-variable-unittest.cc"
                                        .as_ptr(),
                                    __size: 65,
                                    _of: std::marker::PhantomData,
                                },
                                155,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"threads[n].finished_".as_ptr(),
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
                check!(
                    Thread::start(
                        (threads as *mut ThreadWithSharedMutexAndConditionVariable).offset(n as isize) as *mut Thread
                    ),
                    c"threads[n].Start()"
                );
            }
        }
        // Wait for all threads to start.
        {
            let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(mutex));
            let mut n = TEST_BODY_THREAD_COUNT - 1;
            while n >= 0 {
                while !(*(threads as *mut ThreadWithSharedMutexAndConditionVariable).offset(n as isize)).running {
                    ConditionVariable::wait(cv, mutex);
                }
                n -= 1;
            }
        }
        // Make sure that all threads are running.
        {
            let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(mutex));
            for n in 0..TEST_BODY_THREAD_COUNT {
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(
                                (*(threads as *mut ThreadWithSharedMutexAndConditionVariable).offset(n as isize))
                                    .running
                            ),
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
                                    __data: c"../../test/unittests/base/platform/condition-variable-unittest.cc"
                                        .as_ptr(),
                                    __size: 65,
                                    _of: std::marker::PhantomData,
                                },
                                174,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"threads[n].running_".as_ptr(),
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
                            assertion_result: AssertionResult::from_bool(
                                (*(threads as *mut ThreadWithSharedMutexAndConditionVariable).offset(n as isize))
                                    .finished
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
                                    __data: c"../../test/unittests/base/platform/condition-variable-unittest.cc"
                                        .as_ptr(),
                                    __size: 65,
                                    _of: std::marker::PhantomData,
                                },
                                175,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"threads[n].finished_".as_ptr(),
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
        // Tell all threads to quit.
        {
            let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(mutex));
            let mut n = TEST_BODY_THREAD_COUNT - 1;
            while n >= 0 {
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(
                                (*(threads as *mut ThreadWithSharedMutexAndConditionVariable).offset(n as isize))
                                    .running
                            ),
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
                                    __data: c"../../test/unittests/base/platform/condition-variable-unittest.cc"
                                        .as_ptr(),
                                    __size: 65,
                                    _of: std::marker::PhantomData,
                                },
                                183,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"threads[n].running_".as_ptr(),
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
                            assertion_result: AssertionResult::from_bool(
                                (*(threads as *mut ThreadWithSharedMutexAndConditionVariable).offset(n as isize))
                                    .finished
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
                                    __data: c"../../test/unittests/base/platform/condition-variable-unittest.cc"
                                        .as_ptr(),
                                    __size: 65,
                                    _of: std::marker::PhantomData,
                                },
                                184,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"threads[n].finished_".as_ptr(),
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
                // Tell the nth thread to quit.
                (*(threads as *mut ThreadWithSharedMutexAndConditionVariable).offset(n as isize)).running = false;
                n -= 1;
            }
            ConditionVariable::notify_all(cv);
        }
        // Wait for all threads to quit.
        {
            let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(mutex));
            for n in 0..TEST_BODY_THREAD_COUNT {
                while !(*(threads as *mut ThreadWithSharedMutexAndConditionVariable).offset(n as isize)).finished {
                    ConditionVariable::wait(cv, mutex);
                }
            }
        }
        // Make sure all threads are finished.
        {
            let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(mutex));
            let mut n = TEST_BODY_THREAD_COUNT - 1;
            while n >= 0 {
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(
                                (*(threads as *mut ThreadWithSharedMutexAndConditionVariable).offset(n as isize))
                                    .running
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
                                    __data: c"../../test/unittests/base/platform/condition-variable-unittest.cc"
                                        .as_ptr(),
                                    __size: 65,
                                    _of: std::marker::PhantomData,
                                },
                                205,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"threads[n].running_".as_ptr(),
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
                            assertion_result: AssertionResult::from_bool(
                                (*(threads as *mut ThreadWithSharedMutexAndConditionVariable).offset(n as isize))
                                    .finished
                            ),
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
                                    __data: c"../../test/unittests/base/platform/condition-variable-unittest.cc"
                                        .as_ptr(),
                                    __size: 65,
                                    _of: std::marker::PhantomData,
                                },
                                206,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"threads[n].finished_".as_ptr(),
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
                n -= 1;
            }
        }
        // Join all threads.
        for n in 0..TEST_BODY_THREAD_COUNT {
            Thread::join((threads as *mut ThreadWithSharedMutexAndConditionVariable).offset(n as isize) as *mut Thread);
        }
    }
}

pub static CONDITION_VARIABLE_MULTIPLE_THREADS_WITH_SHARED_SEPARATE_CONDITION_VARIABLES_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_condition_variable_multiple_threads_with_shared_separate_condition_variables_test_test_info() {
    *CONDITION_VARIABLE_MULTIPLE_THREADS_WITH_SHARED_SEPARATE_CONDITION_VARIABLES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConditionVariableMultipleThreadsWithSharedSeparateConditionVariablesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConditionVariable".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MultipleThreadsWithSharedSeparateConditionVariables".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                139,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                139,
            ),
            UniquePtrConditionVariableMultipleThreadsWithSharedSeparateConditionVariablesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConditionVariableMultipleThreadsWithSharedSeparateConditionVariablesTest>>(TestFactoryImplVtable::<ConditionVariableMultipleThreadsWithSharedSeparateConditionVariablesTest>::new_condition_variable_multiple_threads_with_shared_separate_condition_variables_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const TEST_BODY_THREAD_COUNT: i32 = 128;

impl ConditionVariableMultipleThreadsWithSharedSeparateConditionVariablesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const CONDITION_VARIABLE_MULTIPLE_THREADS_WITH_SHARED_SEPARATE_CONDITION_VARIABLES_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionVariableMultipleThreadsWithSharedSeparateConditionVariablesTestVtable {
    pub destroy: unsafe fn(*mut ConditionVariableMultipleThreadsWithSharedSeparateConditionVariablesTest),
    pub delete: unsafe fn(*mut ConditionVariableMultipleThreadsWithSharedSeparateConditionVariablesTest),
    pub set_up: unsafe fn(*mut ConditionVariableMultipleThreadsWithSharedSeparateConditionVariablesTest),
    pub tear_down: unsafe fn(*mut ConditionVariableMultipleThreadsWithSharedSeparateConditionVariablesTest),
    pub test_body: unsafe fn(*mut ConditionVariableMultipleThreadsWithSharedSeparateConditionVariablesTest),
    pub setup: unsafe fn(
        *mut ConditionVariableMultipleThreadsWithSharedSeparateConditionVariablesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONDITION_VARIABLE_MULTIPLE_THREADS_WITH_SHARED_SEPARATE_CONDITION_VARIABLES_TEST_VTABLE: rt::Const<(
    rt::VTable<ConditionVariableMultipleThreadsWithSharedSeparateConditionVariablesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConditionVariableMultipleThreadsWithSharedSeparateConditionVariablesTestVtable {
        destroy: ConditionVariableMultipleThreadsWithSharedSeparateConditionVariablesTest::destroy,
        delete: |p0| unsafe {
            ConditionVariableMultipleThreadsWithSharedSeparateConditionVariablesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConditionVariableMultipleThreadsWithSharedSeparateConditionVariablesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopIncrementThread {
    pub base: Thread,
    pub rem: i32,
    pub counter: *mut i32,
    pub limit: i32,
    pub thread_count: i32,
    pub cv: *mut ConditionVariable,
    pub mutex: *mut Mutex,
}

impl LoopIncrementThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        rem: i32,
        counter: *mut i32,
        limit: i32,
        thread_count: i32,
        cv: *mut ConditionVariable,
        mutex: *mut Mutex,
    ) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"LoopIncrementThread".as_ptr(), 0));
        (*this).base.vptr = &raw const LOOP_INCREMENT_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).rem = rem;
        (*this).counter = counter;
        (*this).limit = limit;
        (*this).thread_count = thread_count;
        (*this).cv = cv;
        (*this).mutex = mutex;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(
                &raw mut gtest_ar,
                c"rem".as_ptr(),
                c"thread_count".as_ptr(),
                &raw const rem,
                &raw const thread_count,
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
                        c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                        230,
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
                c"0".as_ptr(),
                c"limit % thread_count".as_ptr(),
                &0,
                &rt::rem(limit, thread_count),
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
                        c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                        231,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        let mut last_count: i32 = -1;
        loop {
            let _lock_guard = rt::scoped(LockGuard::<Mutex>::new((*this).mutex));
            let mut count = *(*this).counter;
            while rt::rem(count, (*this).thread_count) != (*this).rem && count < (*this).limit {
                ConditionVariable::wait((*this).cv, (*this).mutex);
                count = *(*this).counter;
            }
            if count >= (*this).limit {
                break;
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"*counter_".as_ptr(),
                    c"count".as_ptr(),
                    (*this).counter,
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
                            c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                            244,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            if last_count != -1 {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(
                        &raw mut gtest_ar,
                        c"last_count + (thread_count_ - 1)".as_ptr(),
                        c"count".as_ptr(),
                        &last_count.wrapping_add((*this).thread_count.wrapping_sub(1)),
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
                                c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                                246,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            count = count.wrapping_add(1);
            *(*this).counter = count;
            last_count = count;
            ConditionVariable::notify_all((*this).cv);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopIncrementThreadVtable {
    pub destroy: unsafe fn(*mut LoopIncrementThread),
    pub delete: unsafe fn(*mut LoopIncrementThread),
    pub run: unsafe fn(*mut LoopIncrementThread),
    pub notify_started_and_dispatch: unsafe fn(*mut LoopIncrementThread),
    pub dispatch: unsafe fn(*mut LoopIncrementThread),
}

pub static LOOP_INCREMENT_THREAD_VTABLE: rt::Const<(rt::VTable<LoopIncrementThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoopIncrementThreadVtable {
            destroy: LoopIncrementThread::destroy,
            delete: |p0| unsafe {
                LoopIncrementThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: LoopIncrementThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionVariableLoopIncrementTest {
    pub base: Test,
}

impl ConditionVariableLoopIncrementTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(mutex = Mutex::construct());
        rt::object!(cv = ConditionVariable::construct());
        for thread_count in 1..MAX_THREAD_COUNT {
            let limit = thread_count * 10;
            let mut counter: i32 = 0;
            // Setup the threads.
            let threads = rt::operator_new(rt::array_size::<*mut Thread>(thread_count as usize, 0)) as *mut *mut Thread;
            for n in 0..thread_count {
                let p = rt::operator_new(size_of::<LoopIncrementThread>()) as *mut LoopIncrementThread;
                LoopIncrementThread::construct(p, n, &raw mut counter, limit, thread_count, cv, mutex);
                *threads.offset(n as isize) = p as *mut Thread;
            }
            // Start all threads.
            let mut n = thread_count - 1;
            while n >= 0 {
                check!(Thread::start(*threads.offset(n as isize)), c"threads[n]->Start()");
                n -= 1;
            }
            // Join and cleanup all threads.
            for n in 0..thread_count {
                Thread::join(*threads.offset(n as isize));
                let p = *threads.offset(n as isize);
                if !p.is_null() {
                    ((**(p as *const *const ThreadVtable)).delete)(p);
                }
            }
            if !threads.is_null() {
                rt::operator_delete(threads as *mut rt::c_void);
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"limit".as_ptr(),
                    c"counter".as_ptr(),
                    &raw const limit,
                    &raw const counter,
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
                            c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                            294,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static CONDITION_VARIABLE_LOOP_INCREMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_condition_variable_loop_increment_test_test_info() {
    *CONDITION_VARIABLE_LOOP_INCREMENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConditionVariableLoopIncrementTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConditionVariable".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LoopIncrement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                267,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/condition-variable-unittest.cc".as_ptr(),
                267,
            ),
            UniquePtrConditionVariableLoopIncrementTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConditionVariableLoopIncrementTest>>(TestFactoryImplVtable::<ConditionVariableLoopIncrementTest>::new_condition_variable_loop_increment_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const MAX_THREAD_COUNT: i32 = 16;

impl ConditionVariableLoopIncrementTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const CONDITION_VARIABLE_LOOP_INCREMENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionVariableLoopIncrementTestVtable {
    pub destroy: unsafe fn(*mut ConditionVariableLoopIncrementTest),
    pub delete: unsafe fn(*mut ConditionVariableLoopIncrementTest),
    pub set_up: unsafe fn(*mut ConditionVariableLoopIncrementTest),
    pub tear_down: unsafe fn(*mut ConditionVariableLoopIncrementTest),
    pub test_body: unsafe fn(*mut ConditionVariableLoopIncrementTest),
    pub setup: unsafe fn(*mut ConditionVariableLoopIncrementTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONDITION_VARIABLE_LOOP_INCREMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<ConditionVariableLoopIncrementTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConditionVariableLoopIncrementTestVtable {
        destroy: ConditionVariableLoopIncrementTest::destroy,
        delete: |p0| unsafe {
            ConditionVariableLoopIncrementTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConditionVariableLoopIncrementTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
