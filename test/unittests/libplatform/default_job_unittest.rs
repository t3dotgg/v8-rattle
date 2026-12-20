// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/libplatform/default-job-unittest.cc

use crate::include::libplatform::libplatform::{IdleTaskSupport, PriorityMode};
use crate::include::v8_platform::{JobDelegate, JobTask, TaskPriority, TracingController};
use crate::lib::atomic::{AtomicBaseTrue, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl, atomic};
use crate::lib::memory::{
    Construct, Delete, UniquePtrDefaultJobTestAcquireTaskIdTest, UniquePtrDefaultJobTestCancelJobTest,
    UniquePtrDefaultJobTestFinishBeforeJoinTest, UniquePtrDefaultJobTestJobNotifyConcurrencyIncreaseTest,
    UniquePtrDefaultJobTestJoinJobContributesTest, UniquePtrDefaultJobTestLeakHandleTest,
    UniquePtrDefaultJobTestWorkerCountTest, allocator, default_delete, make_shared_3, make_unique, make_unique_3,
    make_unique_with_args_move_2, shared_ptr, unique_ptr,
};
use crate::lib::string::string;
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::OS;
use crate::src::libplatform::default_job::{DefaultJobHandle, DefaultJobState};
use crate::src::libplatform::default_platform::DefaultPlatform;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_i32;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};

/// Verify that cancel() on a job stops running the worker task and causes
/// current workers to yield.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestCancelJobTest {
    pub base: Test,
}

impl DefaultJobTestCancelJobTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            platform = DefaultPlatform::construct(
                MAX_TASK as i32,
                IdleTaskSupport::Disabled,
                unique_ptr::<TracingController, default_delete<TracingController>>::new(),
                PriorityMode::DontApply
            )
        );
        // This Job notifies |threads_running| once started and loops until
        // should_yield() returns true, and then returns.
        rt::scoped!(unique_ptr<DefaultJobTestCancelJobTestTestBodyJobTest, default_delete<DefaultJobTestCancelJobTestTestBodyJobTest>>, job = make_unique_3::<DefaultJobTestCancelJobTestTestBodyJobTest>());
        let job_raw = job.get();
        rt::scoped!(
            shared_ptr<DefaultJobState>,
            state = make_shared_3::<
                *mut DefaultPlatform,
                *mut unique_ptr<
                    DefaultJobTestCancelJobTestTestBodyJobTest,
                    default_delete<DefaultJobTestCancelJobTestTestBodyJobTest>,
                >,
                *mut TaskPriority,
                *const usize,
                DefaultJobState,
                DefaultPlatform,
                unique_ptr<
                    DefaultJobTestCancelJobTestTestBodyJobTest,
                    default_delete<DefaultJobTestCancelJobTestTestBodyJobTest>,
                >,
                TaskPriority,
                *const usize,
            >(platform, &raw mut job, &mut TaskPriority::UserVisible, MAX_TASK_STATIC.p())
        );
        DefaultJobState::notify_concurrency_increase(state.arrow());
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*job_raw).mutex));
            while (*job_raw).worker_count < MAX_TASK {
                ConditionVariable::wait(&raw mut (*job_raw).threads_running, &raw mut (*job_raw).mutex);
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"kMaxTask".as_ptr(),
                    c"job_raw->worker_count".as_ptr(),
                    MAX_TASK_STATIC.p(),
                    &raw const (*job_raw).worker_count,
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
                            c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                            60,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        DefaultJobState::cancel_and_wait(state.arrow());
        // Workers should return and this test should not hang.
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"DefaultJobTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"CancelJob".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                18,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                18,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                18,
            ),
            UniquePtrDefaultJobTestCancelJobTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<DefaultJobTestCancelJobTest>,
                    UniquePtrDefaultJobTestCancelJobTest,
                >(
                    TestFactoryImpl::<DefaultJobTestCancelJobTest>::new_default_job_test_cancel_job_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub const TOO_MANY_TASKS: usize = 1000;

pub const MAX_TASK: usize = 4;

pub static MAX_TASK_STATIC: rt::Const<usize> = rt::Const::new(MAX_TASK);

/// This Job notifies |threads_running| once started and loops until
/// should_yield() returns true, and then returns.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestCancelJobTestTestBodyJobTest {
    pub base: JobTask,
    pub mutex: Mutex,
    pub threads_running: ConditionVariable,
    pub worker_count: usize,
    pub max_concurrency: atomic<usize, AtomicBaseTrue<usize>>,
}

impl DefaultJobTestCancelJobTestTestBodyJobTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut JobTask) = JobTask::new();
        (*this).base.vptr = rt::table!(DEFAULT_JOB_TEST_CANCEL_JOB_TEST_TEST_BODY_JOB_TEST_VTABLE);
        Mutex::construct(&raw mut (*this).mutex);
        ConditionVariable::construct(&raw mut (*this).threads_running);
        (*this).worker_count = 0;
        (*this).max_concurrency = atomic::<usize, AtomicBaseTrue<usize>>::from_d(TOO_MANY_TASKS);
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const DefaultJobTestCancelJobTestTestBodyJobTestVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(DEFAULT_JOB_TEST_CANCEL_JOB_TEST_TEST_BODY_JOB_TEST_VTABLE);
        ConditionVariable::destroy(&raw mut (*this).threads_running);
        Mutex::destroy(&raw mut (*this).mutex);
        JobTask::destroy(this as *mut JobTask);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
            (*this).worker_count = (*this).worker_count.wrapping_add(1);
        }
        ConditionVariable::notify_one(&raw mut (*this).threads_running);
        while !JobDelegate::should_yield(delegate) {}
    }

    #[inline]
    pub unsafe fn get_max_concurrency(this: *const Self, p1: usize) -> usize {
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
            &raw const (*this).max_concurrency.base.base,
            MEMORY_ORDER_RELAXED,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestCancelJobTestTestBodyJobTestVtable {
    pub destroy: unsafe fn(*mut DefaultJobTestCancelJobTestTestBodyJobTest),
    pub delete: unsafe fn(*mut DefaultJobTestCancelJobTestTestBodyJobTest),
    pub run: unsafe fn(*mut DefaultJobTestCancelJobTestTestBodyJobTest, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const DefaultJobTestCancelJobTestTestBodyJobTest, usize) -> usize,
}

pub static DEFAULT_JOB_TEST_CANCEL_JOB_TEST_TEST_BODY_JOB_TEST_VTABLE: rt::Const<(
    rt::VTable<DefaultJobTestCancelJobTestTestBodyJobTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultJobTestCancelJobTestTestBodyJobTestVtable {
        destroy: DefaultJobTestCancelJobTestTestBodyJobTest::destroy,
        delete: |p0| unsafe {
            DefaultJobTestCancelJobTestTestBodyJobTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: DefaultJobTestCancelJobTestTestBodyJobTest::run,
        get_max_concurrency: DefaultJobTestCancelJobTestTestBodyJobTest::get_max_concurrency,
    },
},));

impl DefaultJobTestCancelJobTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(DEFAULT_JOB_TEST_CANCEL_JOB_TEST_VTABLE);
        // Verify that cancel() on a job stops running the worker task and causes
        // current workers to yield.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestCancelJobTestVtable {
    pub destroy: unsafe fn(*mut DefaultJobTestCancelJobTest),
    pub delete: unsafe fn(*mut DefaultJobTestCancelJobTest),
    pub set_up: unsafe fn(*mut DefaultJobTestCancelJobTest),
    pub tear_down: unsafe fn(*mut DefaultJobTestCancelJobTest),
    pub test_body: unsafe fn(*mut DefaultJobTestCancelJobTest),
    pub setup: unsafe fn(*mut DefaultJobTestCancelJobTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEFAULT_JOB_TEST_CANCEL_JOB_TEST_VTABLE: rt::Const<(rt::VTable<DefaultJobTestCancelJobTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DefaultJobTestCancelJobTestVtable {
            destroy: DefaultJobTestCancelJobTest::destroy,
            delete: |p0| unsafe {
                DefaultJobTestCancelJobTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DefaultJobTestCancelJobTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

rt::forward!(DefaultJobTestCancelJobTestTestBodyJobTest as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(DefaultJobTestCancelJobTestTestBodyJobTest as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

/// Verify that join() on a job contributes to max concurrency and waits for all
/// workers to return.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestJoinJobContributesTest {
    pub base: Test,
}

impl DefaultJobTestJoinJobContributesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            platform = DefaultPlatform::construct(
                TEST_BODY_MAX_TASK as i32,
                IdleTaskSupport::Disabled,
                unique_ptr::<TracingController, default_delete<TracingController>>::new(),
                PriorityMode::DontApply
            )
        );
        // This Job notifies |threads_running| once started and blocks on a barrier
        // until kMaxTask + 1 threads reach that point, and then returns.
        rt::scoped!(unique_ptr<DefaultJobTestJoinJobContributesTestTestBodyJobTest, default_delete<DefaultJobTestJoinJobContributesTestTestBodyJobTest>>, job = make_unique_3::<DefaultJobTestJoinJobContributesTestTestBodyJobTest>());
        let job_raw = job.get();
        rt::scoped!(
            shared_ptr<DefaultJobState>,
            state = make_shared_3::<
                *mut DefaultPlatform,
                *mut unique_ptr<
                    DefaultJobTestJoinJobContributesTestTestBodyJobTest,
                    default_delete<DefaultJobTestJoinJobContributesTestTestBodyJobTest>,
                >,
                *mut TaskPriority,
                *const usize,
                DefaultJobState,
                DefaultPlatform,
                unique_ptr<
                    DefaultJobTestJoinJobContributesTestTestBodyJobTest,
                    default_delete<DefaultJobTestJoinJobContributesTestTestBodyJobTest>,
                >,
                TaskPriority,
                *const usize,
            >(platform, &raw mut job, &mut TaskPriority::UserVisible, TEST_BODY_MAX_TASK_STATIC.p())
        );
        DefaultJobState::notify_concurrency_increase(state.arrow());
        // The main thread contributing is necessary for |worker_count| to reach
        // kMaxTask + 1 thus, join() should not hang.
        DefaultJobState::join(state.arrow());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, atomic<usize, AtomicBaseTrue<usize>>>(
                &raw mut gtest_ar,
                c"0U".as_ptr(),
                c"job_raw->max_concurrency".as_ptr(),
                &0,
                &raw const (*job_raw).max_concurrency,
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
                        c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DEFAULT_JOB_TEST_JOIN_JOB_CONTRIBUTES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_default_job_test_join_job_contributes_test_test_info() {
    *DEFAULT_JOB_TEST_JOIN_JOB_CONTRIBUTES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DefaultJobTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"JoinJobContributes".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 68)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(), 68), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(), 68), UniquePtrDefaultJobTestJoinJobContributesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DefaultJobTestJoinJobContributesTest>, UniquePtrDefaultJobTestJoinJobContributesTest>(TestFactoryImpl::<DefaultJobTestJoinJobContributesTest>::new_default_job_test_join_job_contributes_test())).0) as *mut TestFactoryBase)
    };
}

pub const TEST_BODY_MAX_TASK: usize = 4;

pub static TEST_BODY_MAX_TASK_STATIC: rt::Const<usize> = rt::Const::new(TEST_BODY_MAX_TASK);

/// This Job notifies |threads_running| once started and blocks on a barrier
/// until kMaxTask + 1 threads reach that point, and then returns.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestJoinJobContributesTestTestBodyJobTest {
    pub base: JobTask,
    pub mutex: Mutex,
    pub threads_running: ConditionVariable,
    pub worker_count: usize,
    pub max_concurrency: atomic<usize, AtomicBaseTrue<usize>>,
}

impl DefaultJobTestJoinJobContributesTestTestBodyJobTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut JobTask) = JobTask::new();
        (*this).base.vptr = rt::table!(DEFAULT_JOB_TEST_JOIN_JOB_CONTRIBUTES_TEST_TEST_BODY_JOB_TEST_VTABLE);
        Mutex::construct(&raw mut (*this).mutex);
        ConditionVariable::construct(&raw mut (*this).threads_running);
        (*this).worker_count = 0;
        (*this).max_concurrency = atomic::<usize, AtomicBaseTrue<usize>>::from_d(4 + 1);
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const DefaultJobTestJoinJobContributesTestTestBodyJobTestVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(DEFAULT_JOB_TEST_JOIN_JOB_CONTRIBUTES_TEST_TEST_BODY_JOB_TEST_VTABLE);
        ConditionVariable::destroy(&raw mut (*this).threads_running);
        Mutex::destroy(&raw mut (*this).mutex);
        JobTask::destroy(this as *mut JobTask);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        (*this).worker_count = (*this).worker_count.wrapping_add(1);
        ConditionVariable::notify_all(&raw mut (*this).threads_running);
        while (*this).worker_count < 4 + 1 {
            ConditionVariable::wait(&raw mut (*this).threads_running, &raw mut (*this).mutex);
        }
        AtomicBaseTrue::<usize>::dec(&raw mut (*this).max_concurrency.base);
    }

    #[inline]
    pub unsafe fn get_max_concurrency(this: *const Self, p1: usize) -> usize {
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
            &raw const (*this).max_concurrency.base.base,
            MEMORY_ORDER_RELAXED,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestJoinJobContributesTestTestBodyJobTestVtable {
    pub destroy: unsafe fn(*mut DefaultJobTestJoinJobContributesTestTestBodyJobTest),
    pub delete: unsafe fn(*mut DefaultJobTestJoinJobContributesTestTestBodyJobTest),
    pub run: unsafe fn(*mut DefaultJobTestJoinJobContributesTestTestBodyJobTest, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const DefaultJobTestJoinJobContributesTestTestBodyJobTest, usize) -> usize,
}

pub static DEFAULT_JOB_TEST_JOIN_JOB_CONTRIBUTES_TEST_TEST_BODY_JOB_TEST_VTABLE: rt::Const<(
    rt::VTable<DefaultJobTestJoinJobContributesTestTestBodyJobTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultJobTestJoinJobContributesTestTestBodyJobTestVtable {
        destroy: DefaultJobTestJoinJobContributesTestTestBodyJobTest::destroy,
        delete: |p0| unsafe {
            DefaultJobTestJoinJobContributesTestTestBodyJobTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: DefaultJobTestJoinJobContributesTestTestBodyJobTest::run,
        get_max_concurrency: DefaultJobTestJoinJobContributesTestTestBodyJobTest::get_max_concurrency,
    },
},));

impl DefaultJobTestJoinJobContributesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(DEFAULT_JOB_TEST_JOIN_JOB_CONTRIBUTES_TEST_VTABLE);
        // Verify that join() on a job contributes to max concurrency and waits for all
        // workers to return.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestJoinJobContributesTestVtable {
    pub destroy: unsafe fn(*mut DefaultJobTestJoinJobContributesTest),
    pub delete: unsafe fn(*mut DefaultJobTestJoinJobContributesTest),
    pub set_up: unsafe fn(*mut DefaultJobTestJoinJobContributesTest),
    pub tear_down: unsafe fn(*mut DefaultJobTestJoinJobContributesTest),
    pub test_body: unsafe fn(*mut DefaultJobTestJoinJobContributesTest),
    pub setup: unsafe fn(*mut DefaultJobTestJoinJobContributesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEFAULT_JOB_TEST_JOIN_JOB_CONTRIBUTES_TEST_VTABLE: rt::Const<(
    rt::VTable<DefaultJobTestJoinJobContributesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultJobTestJoinJobContributesTestVtable {
        destroy: DefaultJobTestJoinJobContributesTest::destroy,
        delete: |p0| unsafe {
            DefaultJobTestJoinJobContributesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DefaultJobTestJoinJobContributesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(DefaultJobTestJoinJobContributesTestTestBodyJobTest as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(DefaultJobTestJoinJobContributesTestTestBodyJobTest as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

/// Verify that join() on a job that uses |worker_count| eventually converges
/// and doesn't hang.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestWorkerCountTest {
    pub base: Test,
}

impl DefaultJobTestWorkerCountTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            platform = DefaultPlatform::construct(
                DEFAULT_JOB_TEST_WORKER_COUNT_TEST_TEST_BODY_MAX_TASK as i32,
                IdleTaskSupport::Disabled,
                unique_ptr::<TracingController, default_delete<TracingController>>::new(),
                PriorityMode::DontApply
            )
        );
        // This Job spawns a workers until the first worker task completes.
        rt::scoped!(unique_ptr<DefaultJobTestWorkerCountTestTestBodyJobTest, default_delete<DefaultJobTestWorkerCountTestTestBodyJobTest>>, job = make_unique_3::<DefaultJobTestWorkerCountTestTestBodyJobTest>());
        let job_raw = job.get();
        rt::scoped!(
            shared_ptr<DefaultJobState>,
            state = make_shared_3::<
                *mut DefaultPlatform,
                *mut unique_ptr<
                    DefaultJobTestWorkerCountTestTestBodyJobTest,
                    default_delete<DefaultJobTestWorkerCountTestTestBodyJobTest>,
                >,
                *mut TaskPriority,
                *const usize,
                DefaultJobState,
                DefaultPlatform,
                unique_ptr<
                    DefaultJobTestWorkerCountTestTestBodyJobTest,
                    default_delete<DefaultJobTestWorkerCountTestTestBodyJobTest>,
                >,
                TaskPriority,
                *const usize,
            >(
                platform,
                &raw mut job,
                &mut TaskPriority::UserVisible,
                DEFAULT_JOB_TEST_WORKER_COUNT_TEST_TEST_BODY_MAX_TASK_STATIC.p()
            )
        );
        DefaultJobState::notify_concurrency_increase(state.arrow());
        // get_max_concurrency() eventually returns 0 thus, join() should not hang.
        DefaultJobState::join(state.arrow());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, atomic<usize, AtomicBaseTrue<usize>>>(
                &raw mut gtest_ar,
                c"0U".as_ptr(),
                c"job_raw->max_concurrency".as_ptr(),
                &0,
                &raw const (*job_raw).max_concurrency,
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
                        c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                        140,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DEFAULT_JOB_TEST_WORKER_COUNT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_default_job_test_worker_count_test_test_info() {
    *DEFAULT_JOB_TEST_WORKER_COUNT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"DefaultJobTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"WorkerCount".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                110,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                110,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                110,
            ),
            UniquePtrDefaultJobTestWorkerCountTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<DefaultJobTestWorkerCountTest>,
                    UniquePtrDefaultJobTestWorkerCountTest,
                >(
                    TestFactoryImpl::<DefaultJobTestWorkerCountTest>::new_default_job_test_worker_count_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub const DEFAULT_JOB_TEST_WORKER_COUNT_TEST_TEST_BODY_MAX_TASK: usize = 4;

pub static DEFAULT_JOB_TEST_WORKER_COUNT_TEST_TEST_BODY_MAX_TASK_STATIC: rt::Const<usize> =
    rt::Const::new(DEFAULT_JOB_TEST_WORKER_COUNT_TEST_TEST_BODY_MAX_TASK);

/// This Job spawns a workers until the first worker task completes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestWorkerCountTestTestBodyJobTest {
    pub base: JobTask,
    pub mutex: Mutex,
    pub max_concurrency: atomic<usize, AtomicBaseTrue<usize>>,
}

impl DefaultJobTestWorkerCountTestTestBodyJobTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut JobTask) = JobTask::new();
        (*this).base.vptr = rt::table!(DEFAULT_JOB_TEST_WORKER_COUNT_TEST_TEST_BODY_JOB_TEST_VTABLE);
        Mutex::construct(&raw mut (*this).mutex);
        (*this).max_concurrency =
            atomic::<usize, AtomicBaseTrue<usize>>::from_d(DEFAULT_JOB_TEST_WORKER_COUNT_TEST_TEST_BODY_MAX_TASK);
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const DefaultJobTestWorkerCountTestTestBodyJobTestVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(DEFAULT_JOB_TEST_WORKER_COUNT_TEST_TEST_BODY_JOB_TEST_VTABLE);
        Mutex::destroy(&raw mut (*this).mutex);
        JobTask::destroy(this as *mut JobTask);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        if __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(&raw const (*this).max_concurrency.base.base)
            > 0
        {
            AtomicBaseTrue::<usize>::dec(&raw mut (*this).max_concurrency.base);
        }
    }

    #[inline]
    pub unsafe fn get_max_concurrency(this: *const Self, worker_count: usize) -> usize {
        worker_count.wrapping_add(__atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
            &raw const (*this).max_concurrency.base.base,
            MEMORY_ORDER_RELAXED,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestWorkerCountTestTestBodyJobTestVtable {
    pub destroy: unsafe fn(*mut DefaultJobTestWorkerCountTestTestBodyJobTest),
    pub delete: unsafe fn(*mut DefaultJobTestWorkerCountTestTestBodyJobTest),
    pub run: unsafe fn(*mut DefaultJobTestWorkerCountTestTestBodyJobTest, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const DefaultJobTestWorkerCountTestTestBodyJobTest, usize) -> usize,
}

pub static DEFAULT_JOB_TEST_WORKER_COUNT_TEST_TEST_BODY_JOB_TEST_VTABLE: rt::Const<(
    rt::VTable<DefaultJobTestWorkerCountTestTestBodyJobTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultJobTestWorkerCountTestTestBodyJobTestVtable {
        destroy: DefaultJobTestWorkerCountTestTestBodyJobTest::destroy,
        delete: |p0| unsafe {
            DefaultJobTestWorkerCountTestTestBodyJobTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: DefaultJobTestWorkerCountTestTestBodyJobTest::run,
        get_max_concurrency: DefaultJobTestWorkerCountTestTestBodyJobTest::get_max_concurrency,
    },
},));

impl DefaultJobTestWorkerCountTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(DEFAULT_JOB_TEST_WORKER_COUNT_TEST_VTABLE);
        // Verify that join() on a job that uses |worker_count| eventually converges
        // and doesn't hang.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestWorkerCountTestVtable {
    pub destroy: unsafe fn(*mut DefaultJobTestWorkerCountTest),
    pub delete: unsafe fn(*mut DefaultJobTestWorkerCountTest),
    pub set_up: unsafe fn(*mut DefaultJobTestWorkerCountTest),
    pub tear_down: unsafe fn(*mut DefaultJobTestWorkerCountTest),
    pub test_body: unsafe fn(*mut DefaultJobTestWorkerCountTest),
    pub setup: unsafe fn(*mut DefaultJobTestWorkerCountTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEFAULT_JOB_TEST_WORKER_COUNT_TEST_VTABLE: rt::Const<(rt::VTable<DefaultJobTestWorkerCountTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DefaultJobTestWorkerCountTestVtable {
            destroy: DefaultJobTestWorkerCountTest::destroy,
            delete: |p0| unsafe {
                DefaultJobTestWorkerCountTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DefaultJobTestWorkerCountTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

rt::forward!(DefaultJobTestWorkerCountTestTestBodyJobTest as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(DefaultJobTestWorkerCountTestTestBodyJobTest as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

/// Verify that calling notify_concurrency_increase() (re-)schedules tasks with the
/// intended concurrency.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestJobNotifyConcurrencyIncreaseTest {
    pub base: Test,
}

impl DefaultJobTestJobNotifyConcurrencyIncreaseTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            platform = DefaultPlatform::construct(
                DEFAULT_JOB_TEST_JOB_NOTIFY_CONCURRENCY_INCREASE_TEST_TEST_BODY_MAX_TASK as i32,
                IdleTaskSupport::Disabled,
                unique_ptr::<TracingController, default_delete<TracingController>>::new(),
                PriorityMode::DontApply
            )
        );
        // This Job notifies |threads_running| once started and blocks on a barrier
        // until kMaxTask threads reach that point, and then returns.
        rt::scoped!(unique_ptr<DefaultJobTestJobNotifyConcurrencyIncreaseTestTestBodyJobTest, default_delete<DefaultJobTestJobNotifyConcurrencyIncreaseTestTestBodyJobTest>>, job = make_unique_3::<DefaultJobTestJobNotifyConcurrencyIncreaseTestTestBodyJobTest>());
        let job_raw = job.get();
        rt::scoped!(
            shared_ptr<DefaultJobState>,
            state = make_shared_3::<
                *mut DefaultPlatform,
                *mut unique_ptr<
                    DefaultJobTestJobNotifyConcurrencyIncreaseTestTestBodyJobTest,
                    default_delete<DefaultJobTestJobNotifyConcurrencyIncreaseTestTestBodyJobTest>,
                >,
                *mut TaskPriority,
                *const usize,
                DefaultJobState,
                DefaultPlatform,
                unique_ptr<
                    DefaultJobTestJobNotifyConcurrencyIncreaseTestTestBodyJobTest,
                    default_delete<DefaultJobTestJobNotifyConcurrencyIncreaseTestTestBodyJobTest>,
                >,
                TaskPriority,
                *const usize,
            >(
                platform,
                &raw mut job,
                &mut TaskPriority::UserVisible,
                DEFAULT_JOB_TEST_JOB_NOTIFY_CONCURRENCY_INCREASE_TEST_TEST_BODY_MAX_TASK_STATIC.p()
            )
        );
        DefaultJobState::notify_concurrency_increase(state.arrow());
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*job_raw).mutex));
            while (*job_raw).worker_count < 4 / 2 {
                ConditionVariable::wait(&raw mut (*job_raw).threads_running, &raw mut (*job_raw).mutex);
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"kMaxTask / 2".as_ptr(),
                    c"job_raw->worker_count".as_ptr(),
                    &(4 / 2),
                    &raw const (*job_raw).worker_count,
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
                            c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                            186,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            atomic::<usize, AtomicBaseTrue<usize>>::assign(
                &raw mut (*job_raw).max_concurrency,
                DEFAULT_JOB_TEST_JOB_NOTIFY_CONCURRENCY_INCREASE_TEST_TEST_BODY_MAX_TASK,
            );
        }
        DefaultJobState::notify_concurrency_increase(state.arrow());
        // Workers should reach |continue_flag| and eventually return thus, join()
        // should not hang.
        DefaultJobState::join(state.arrow());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, atomic<usize, AtomicBaseTrue<usize>>>(
                &raw mut gtest_ar,
                c"0U".as_ptr(),
                c"job_raw->max_concurrency".as_ptr(),
                &0,
                &raw const (*job_raw).max_concurrency,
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
                        c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                        194,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DEFAULT_JOB_TEST_JOB_NOTIFY_CONCURRENCY_INCREASE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_default_job_test_job_notify_concurrency_increase_test_test_info() {
    *DEFAULT_JOB_TEST_JOB_NOTIFY_CONCURRENCY_INCREASE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DefaultJobTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"JobNotifyConcurrencyIncrease".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 145)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(), 145), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(), 145), UniquePtrDefaultJobTestJobNotifyConcurrencyIncreaseTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DefaultJobTestJobNotifyConcurrencyIncreaseTest>, UniquePtrDefaultJobTestJobNotifyConcurrencyIncreaseTest>(TestFactoryImpl::<DefaultJobTestJobNotifyConcurrencyIncreaseTest>::new_default_job_test_job_notify_concurrency_increase_test())).0) as *mut TestFactoryBase)
    };
}

pub const DEFAULT_JOB_TEST_JOB_NOTIFY_CONCURRENCY_INCREASE_TEST_TEST_BODY_MAX_TASK: usize = 4;

pub static DEFAULT_JOB_TEST_JOB_NOTIFY_CONCURRENCY_INCREASE_TEST_TEST_BODY_MAX_TASK_STATIC: rt::Const<usize> =
    rt::Const::new(DEFAULT_JOB_TEST_JOB_NOTIFY_CONCURRENCY_INCREASE_TEST_TEST_BODY_MAX_TASK);

/// This Job notifies |threads_running| once started and blocks on a barrier
/// until kMaxTask threads reach that point, and then returns.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestJobNotifyConcurrencyIncreaseTestTestBodyJobTest {
    pub base: JobTask,
    pub mutex: Mutex,
    pub threads_running: ConditionVariable,
    pub continue_flag: bool,
    pub worker_count: usize,
    pub max_concurrency: atomic<usize, AtomicBaseTrue<usize>>,
}

impl DefaultJobTestJobNotifyConcurrencyIncreaseTestTestBodyJobTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut JobTask) = JobTask::new();
        (*this).base.vptr = rt::table!(DEFAULT_JOB_TEST_JOB_NOTIFY_CONCURRENCY_INCREASE_TEST_TEST_BODY_JOB_TEST_VTABLE);
        Mutex::construct(&raw mut (*this).mutex);
        ConditionVariable::construct(&raw mut (*this).threads_running);
        (*this).continue_flag = false;
        (*this).worker_count = 0;
        (*this).max_concurrency = atomic::<usize, AtomicBaseTrue<usize>>::from_d(4 / 2);
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const DefaultJobTestJobNotifyConcurrencyIncreaseTestTestBodyJobTestVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(DEFAULT_JOB_TEST_JOB_NOTIFY_CONCURRENCY_INCREASE_TEST_TEST_BODY_JOB_TEST_VTABLE);
        ConditionVariable::destroy(&raw mut (*this).threads_running);
        Mutex::destroy(&raw mut (*this).mutex);
        JobTask::destroy(this as *mut JobTask);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        (*this).worker_count = (*this).worker_count.wrapping_add(1);
        ConditionVariable::notify_all(&raw mut (*this).threads_running);
        // Wait synchronously until |kMaxTask| workers reach this point.
        while (*this).worker_count < DEFAULT_JOB_TEST_JOB_NOTIFY_CONCURRENCY_INCREASE_TEST_TEST_BODY_MAX_TASK {
            ConditionVariable::wait(&raw mut (*this).threads_running, &raw mut (*this).mutex);
        }
        AtomicBaseTrue::<usize>::dec(&raw mut (*this).max_concurrency.base);
    }

    #[inline]
    pub unsafe fn get_max_concurrency(this: *const Self, p1: usize) -> usize {
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
            &raw const (*this).max_concurrency.base.base,
            MEMORY_ORDER_RELAXED,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestJobNotifyConcurrencyIncreaseTestTestBodyJobTestVtable {
    pub destroy: unsafe fn(*mut DefaultJobTestJobNotifyConcurrencyIncreaseTestTestBodyJobTest),
    pub delete: unsafe fn(*mut DefaultJobTestJobNotifyConcurrencyIncreaseTestTestBodyJobTest),
    pub run: unsafe fn(*mut DefaultJobTestJobNotifyConcurrencyIncreaseTestTestBodyJobTest, *mut JobDelegate),
    pub get_max_concurrency:
        unsafe fn(*const DefaultJobTestJobNotifyConcurrencyIncreaseTestTestBodyJobTest, usize) -> usize,
}

pub static DEFAULT_JOB_TEST_JOB_NOTIFY_CONCURRENCY_INCREASE_TEST_TEST_BODY_JOB_TEST_VTABLE: rt::Const<(
    rt::VTable<DefaultJobTestJobNotifyConcurrencyIncreaseTestTestBodyJobTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultJobTestJobNotifyConcurrencyIncreaseTestTestBodyJobTestVtable {
        destroy: DefaultJobTestJobNotifyConcurrencyIncreaseTestTestBodyJobTest::destroy,
        delete: |p0| unsafe {
            DefaultJobTestJobNotifyConcurrencyIncreaseTestTestBodyJobTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: DefaultJobTestJobNotifyConcurrencyIncreaseTestTestBodyJobTest::run,
        get_max_concurrency: DefaultJobTestJobNotifyConcurrencyIncreaseTestTestBodyJobTest::get_max_concurrency,
    },
},));

impl DefaultJobTestJobNotifyConcurrencyIncreaseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(DEFAULT_JOB_TEST_JOB_NOTIFY_CONCURRENCY_INCREASE_TEST_VTABLE);
        // Verify that calling notify_concurrency_increase() (re-)schedules tasks with the
        // intended concurrency.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestJobNotifyConcurrencyIncreaseTestVtable {
    pub destroy: unsafe fn(*mut DefaultJobTestJobNotifyConcurrencyIncreaseTest),
    pub delete: unsafe fn(*mut DefaultJobTestJobNotifyConcurrencyIncreaseTest),
    pub set_up: unsafe fn(*mut DefaultJobTestJobNotifyConcurrencyIncreaseTest),
    pub tear_down: unsafe fn(*mut DefaultJobTestJobNotifyConcurrencyIncreaseTest),
    pub test_body: unsafe fn(*mut DefaultJobTestJobNotifyConcurrencyIncreaseTest),
    pub setup: unsafe fn(*mut DefaultJobTestJobNotifyConcurrencyIncreaseTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEFAULT_JOB_TEST_JOB_NOTIFY_CONCURRENCY_INCREASE_TEST_VTABLE: rt::Const<(
    rt::VTable<DefaultJobTestJobNotifyConcurrencyIncreaseTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultJobTestJobNotifyConcurrencyIncreaseTestVtable {
        destroy: DefaultJobTestJobNotifyConcurrencyIncreaseTest::destroy,
        delete: |p0| unsafe {
            DefaultJobTestJobNotifyConcurrencyIncreaseTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DefaultJobTestJobNotifyConcurrencyIncreaseTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(DefaultJobTestJobNotifyConcurrencyIncreaseTestTestBodyJobTest as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(DefaultJobTestJobNotifyConcurrencyIncreaseTestTestBodyJobTest as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

/// Verify that join() doesn't contribute if the Job is already finished.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestFinishBeforeJoinTest {
    pub base: Test,
}

impl DefaultJobTestFinishBeforeJoinTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            platform = DefaultPlatform::construct(
                DEFAULT_JOB_TEST_FINISH_BEFORE_JOIN_TEST_TEST_BODY_MAX_TASK as i32,
                IdleTaskSupport::Disabled,
                unique_ptr::<TracingController, default_delete<TracingController>>::new(),
                PriorityMode::DontApply
            )
        );
        // This Job notifies |threads_running| once started and returns.
        rt::scoped!(unique_ptr<DefaultJobTestFinishBeforeJoinTestTestBodyJobTest, default_delete<DefaultJobTestFinishBeforeJoinTestTestBodyJobTest>>, job = make_unique_3::<DefaultJobTestFinishBeforeJoinTestTestBodyJobTest>());
        let job_raw = job.get();
        rt::scoped!(
            shared_ptr<DefaultJobState>,
            state = make_shared_3::<
                *mut DefaultPlatform,
                *mut unique_ptr<
                    DefaultJobTestFinishBeforeJoinTestTestBodyJobTest,
                    default_delete<DefaultJobTestFinishBeforeJoinTestTestBodyJobTest>,
                >,
                *mut TaskPriority,
                *const usize,
                DefaultJobState,
                DefaultPlatform,
                unique_ptr<
                    DefaultJobTestFinishBeforeJoinTestTestBodyJobTest,
                    default_delete<DefaultJobTestFinishBeforeJoinTestTestBodyJobTest>,
                >,
                TaskPriority,
                *const usize,
            >(
                platform,
                &raw mut job,
                &mut TaskPriority::UserVisible,
                DEFAULT_JOB_TEST_FINISH_BEFORE_JOIN_TEST_TEST_BODY_MAX_TASK_STATIC.p()
            )
        );
        DefaultJobState::notify_concurrency_increase(state.arrow());
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*job_raw).mutex));
            while (*job_raw).worker_count < 4 * 5 {
                ConditionVariable::wait(&raw mut (*job_raw).worker_ran, &raw mut (*job_raw).mutex);
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"kMaxTask * 5".as_ptr(),
                    c"job_raw->worker_count".as_ptr(),
                    &(4 * 5),
                    &raw const (*job_raw).worker_count,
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
                            c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                            238,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        DefaultJobState::join(state.arrow());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, atomic<usize, AtomicBaseTrue<usize>>>(
                &raw mut gtest_ar,
                c"0U".as_ptr(),
                c"job_raw->max_concurrency".as_ptr(),
                &0,
                &raw const (*job_raw).max_concurrency,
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
                        c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                        242,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DEFAULT_JOB_TEST_FINISH_BEFORE_JOIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_default_job_test_finish_before_join_test_test_info() {
    *DEFAULT_JOB_TEST_FINISH_BEFORE_JOIN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"DefaultJobTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"FinishBeforeJoin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                198,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                198,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                198,
            ),
            UniquePtrDefaultJobTestFinishBeforeJoinTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<DefaultJobTestFinishBeforeJoinTest>,
                    UniquePtrDefaultJobTestFinishBeforeJoinTest,
                >(
                    TestFactoryImpl::<DefaultJobTestFinishBeforeJoinTest>::new_default_job_test_finish_before_join_test(
                    ),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub const DEFAULT_JOB_TEST_FINISH_BEFORE_JOIN_TEST_TEST_BODY_MAX_TASK: usize = 4;

pub static DEFAULT_JOB_TEST_FINISH_BEFORE_JOIN_TEST_TEST_BODY_MAX_TASK_STATIC: rt::Const<usize> =
    rt::Const::new(DEFAULT_JOB_TEST_FINISH_BEFORE_JOIN_TEST_TEST_BODY_MAX_TASK);

/// This Job notifies |threads_running| once started and returns.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestFinishBeforeJoinTestTestBodyJobTest {
    pub base: JobTask,
    pub main_thread_id: i32,
    pub mutex: Mutex,
    pub worker_ran: ConditionVariable,
    pub worker_count: usize,
    pub max_concurrency: atomic<usize, AtomicBaseTrue<usize>>,
}

impl DefaultJobTestFinishBeforeJoinTestTestBodyJobTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut JobTask) = JobTask::new();
        (*this).base.vptr = rt::table!(DEFAULT_JOB_TEST_FINISH_BEFORE_JOIN_TEST_TEST_BODY_JOB_TEST_VTABLE);
        (*this).main_thread_id = OS::get_current_thread_id();
        Mutex::construct(&raw mut (*this).mutex);
        ConditionVariable::construct(&raw mut (*this).worker_ran);
        (*this).worker_count = 0;
        (*this).max_concurrency = atomic::<usize, AtomicBaseTrue<usize>>::from_d(4 * 5);
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const DefaultJobTestFinishBeforeJoinTestTestBodyJobTestVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(DEFAULT_JOB_TEST_FINISH_BEFORE_JOIN_TEST_TEST_BODY_JOB_TEST_VTABLE);
        ConditionVariable::destroy(&raw mut (*this).worker_ran);
        Mutex::destroy(&raw mut (*this).mutex);
        JobTask::destroy(this as *mut JobTask);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        (*this).worker_count = (*this).worker_count.wrapping_add(1);
        // Assert that main thread doesn't contribute in this test.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_i32(
                &raw mut gtest_ar,
                c"main_thread_id".as_ptr(),
                c"base::OS::GetCurrentThreadId()".as_ptr(),
                &raw const (*this).main_thread_id,
                &OS::get_current_thread_id(),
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
                        c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                        211,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        ConditionVariable::notify_all(&raw mut (*this).worker_ran);
        AtomicBaseTrue::<usize>::dec(&raw mut (*this).max_concurrency.base);
    }

    #[inline]
    pub unsafe fn get_max_concurrency(this: *const Self, p1: usize) -> usize {
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
            &raw const (*this).max_concurrency.base.base,
            MEMORY_ORDER_RELAXED,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestFinishBeforeJoinTestTestBodyJobTestVtable {
    pub destroy: unsafe fn(*mut DefaultJobTestFinishBeforeJoinTestTestBodyJobTest),
    pub delete: unsafe fn(*mut DefaultJobTestFinishBeforeJoinTestTestBodyJobTest),
    pub run: unsafe fn(*mut DefaultJobTestFinishBeforeJoinTestTestBodyJobTest, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const DefaultJobTestFinishBeforeJoinTestTestBodyJobTest, usize) -> usize,
}

pub static DEFAULT_JOB_TEST_FINISH_BEFORE_JOIN_TEST_TEST_BODY_JOB_TEST_VTABLE: rt::Const<(
    rt::VTable<DefaultJobTestFinishBeforeJoinTestTestBodyJobTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultJobTestFinishBeforeJoinTestTestBodyJobTestVtable {
        destroy: DefaultJobTestFinishBeforeJoinTestTestBodyJobTest::destroy,
        delete: |p0| unsafe {
            DefaultJobTestFinishBeforeJoinTestTestBodyJobTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: DefaultJobTestFinishBeforeJoinTestTestBodyJobTest::run,
        get_max_concurrency: DefaultJobTestFinishBeforeJoinTestTestBodyJobTest::get_max_concurrency,
    },
},));

impl DefaultJobTestFinishBeforeJoinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(DEFAULT_JOB_TEST_FINISH_BEFORE_JOIN_TEST_VTABLE);
        // Verify that join() doesn't contribute if the Job is already finished.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestFinishBeforeJoinTestVtable {
    pub destroy: unsafe fn(*mut DefaultJobTestFinishBeforeJoinTest),
    pub delete: unsafe fn(*mut DefaultJobTestFinishBeforeJoinTest),
    pub set_up: unsafe fn(*mut DefaultJobTestFinishBeforeJoinTest),
    pub tear_down: unsafe fn(*mut DefaultJobTestFinishBeforeJoinTest),
    pub test_body: unsafe fn(*mut DefaultJobTestFinishBeforeJoinTest),
    pub setup: unsafe fn(*mut DefaultJobTestFinishBeforeJoinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEFAULT_JOB_TEST_FINISH_BEFORE_JOIN_TEST_VTABLE: rt::Const<(
    rt::VTable<DefaultJobTestFinishBeforeJoinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultJobTestFinishBeforeJoinTestVtable {
        destroy: DefaultJobTestFinishBeforeJoinTest::destroy,
        delete: |p0| unsafe {
            DefaultJobTestFinishBeforeJoinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DefaultJobTestFinishBeforeJoinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(DefaultJobTestFinishBeforeJoinTestTestBodyJobTest as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(DefaultJobTestFinishBeforeJoinTestTestBodyJobTest as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

/// Verify that destroying a DefaultJobHandle triggers a DCHECK if neither join()
/// or cancel() was called.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestLeakHandleTest {
    pub base: Test,
}

impl DefaultJobTestLeakHandleTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            platform = DefaultPlatform::construct(
                0,
                IdleTaskSupport::Disabled,
                unique_ptr::<TracingController, default_delete<TracingController>>::new(),
                PriorityMode::DontApply
            )
        );
        rt::scoped!(unique_ptr<DefaultJobTestLeakHandleTestTestBodyJobTest, default_delete<DefaultJobTestLeakHandleTestTestBodyJobTest>>, job = make_unique::<DefaultJobTestLeakHandleTestTestBodyJobTest, unique_ptr<DefaultJobTestLeakHandleTestTestBodyJobTest, default_delete<DefaultJobTestLeakHandleTestTestBodyJobTest>>>(DefaultJobTestLeakHandleTestTestBodyJobTest::new()));
        rt::scoped!(
            shared_ptr<DefaultJobState>,
            state = make_shared_3::<
                *mut DefaultPlatform,
                *mut unique_ptr<
                    DefaultJobTestLeakHandleTestTestBodyJobTest,
                    default_delete<DefaultJobTestLeakHandleTestTestBodyJobTest>,
                >,
                *mut TaskPriority,
                *mut i32,
                DefaultJobState,
                DefaultPlatform,
                unique_ptr<
                    DefaultJobTestLeakHandleTestTestBodyJobTest,
                    default_delete<DefaultJobTestLeakHandleTestTestBodyJobTest>,
                >,
                TaskPriority,
                i32,
            >(platform, &raw mut job, &mut TaskPriority::UserVisible, &mut 1)
        );
        rt::scoped!(unique_ptr<DefaultJobHandle, default_delete<DefaultJobHandle>>, handle = make_unique_with_args_move_2::<shared_ptr<DefaultJobState>, DefaultJobHandle>(&raw mut state));
        DefaultJobHandle::join(handle.arrow());
    }
}

pub static DEFAULT_JOB_TEST_LEAK_HANDLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_default_job_test_leak_handle_test_test_info() {
    *DEFAULT_JOB_TEST_LEAK_HANDLE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"DefaultJobTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"LeakHandle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                247,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                247,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                247,
            ),
            UniquePtrDefaultJobTestLeakHandleTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<DefaultJobTestLeakHandleTest>,
                    UniquePtrDefaultJobTestLeakHandleTest,
                >(
                    TestFactoryImpl::<DefaultJobTestLeakHandleTest>::new_default_job_test_leak_handle_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestLeakHandleTestTestBodyJobTest {
    pub base: JobTask,
}

impl DefaultJobTestLeakHandleTestTestBodyJobTest {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: JobTask::new() };
        this.base.vptr = rt::table!(DEFAULT_JOB_TEST_LEAK_HANDLE_TEST_TEST_BODY_JOB_TEST_VTABLE);
        this
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const DefaultJobTestLeakHandleTestTestBodyJobTestVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JobTask::destroy(this as *mut JobTask); }

    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {}

    #[inline]
    pub unsafe fn get_max_concurrency(this: *const Self, p1: usize) -> usize { 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestLeakHandleTestTestBodyJobTestVtable {
    pub destroy: unsafe fn(*mut DefaultJobTestLeakHandleTestTestBodyJobTest),
    pub delete: unsafe fn(*mut DefaultJobTestLeakHandleTestTestBodyJobTest),
    pub run: unsafe fn(*mut DefaultJobTestLeakHandleTestTestBodyJobTest, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const DefaultJobTestLeakHandleTestTestBodyJobTest, usize) -> usize,
}

pub static DEFAULT_JOB_TEST_LEAK_HANDLE_TEST_TEST_BODY_JOB_TEST_VTABLE: rt::Const<(
    rt::VTable<DefaultJobTestLeakHandleTestTestBodyJobTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultJobTestLeakHandleTestTestBodyJobTestVtable {
        destroy: DefaultJobTestLeakHandleTestTestBodyJobTest::destroy,
        delete: |p0| unsafe {
            DefaultJobTestLeakHandleTestTestBodyJobTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: DefaultJobTestLeakHandleTestTestBodyJobTest::run,
        get_max_concurrency: DefaultJobTestLeakHandleTestTestBodyJobTest::get_max_concurrency,
    },
},));

impl DefaultJobTestLeakHandleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(DEFAULT_JOB_TEST_LEAK_HANDLE_TEST_VTABLE);
        // Verify that destroying a DefaultJobHandle triggers a DCHECK if neither join()
        // or cancel() was called.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestLeakHandleTestVtable {
    pub destroy: unsafe fn(*mut DefaultJobTestLeakHandleTest),
    pub delete: unsafe fn(*mut DefaultJobTestLeakHandleTest),
    pub set_up: unsafe fn(*mut DefaultJobTestLeakHandleTest),
    pub tear_down: unsafe fn(*mut DefaultJobTestLeakHandleTest),
    pub test_body: unsafe fn(*mut DefaultJobTestLeakHandleTest),
    pub setup: unsafe fn(*mut DefaultJobTestLeakHandleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEFAULT_JOB_TEST_LEAK_HANDLE_TEST_VTABLE: rt::Const<(rt::VTable<DefaultJobTestLeakHandleTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DefaultJobTestLeakHandleTestVtable {
            destroy: DefaultJobTestLeakHandleTest::destroy,
            delete: |p0| unsafe {
                DefaultJobTestLeakHandleTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DefaultJobTestLeakHandleTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

rt::forward!(DefaultJobTestLeakHandleTestTestBodyJobTest as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestAcquireTaskIdTest {
    pub base: Test,
}

impl DefaultJobTestAcquireTaskIdTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            platform = DefaultPlatform::construct(
                0,
                IdleTaskSupport::Disabled,
                unique_ptr::<TracingController, default_delete<TracingController>>::new(),
                PriorityMode::DontApply
            )
        );
        rt::scoped!(unique_ptr<DefaultJobTestAcquireTaskIdTestTestBodyJobTest, default_delete<DefaultJobTestAcquireTaskIdTestTestBodyJobTest>>, job = make_unique::<DefaultJobTestAcquireTaskIdTestTestBodyJobTest, unique_ptr<DefaultJobTestAcquireTaskIdTestTestBodyJobTest, default_delete<DefaultJobTestAcquireTaskIdTestTestBodyJobTest>>>(DefaultJobTestAcquireTaskIdTestTestBodyJobTest::new()));
        rt::scoped!(
            shared_ptr<DefaultJobState>,
            state = make_shared_3::<
                *mut DefaultPlatform,
                *mut unique_ptr<
                    DefaultJobTestAcquireTaskIdTestTestBodyJobTest,
                    default_delete<DefaultJobTestAcquireTaskIdTestTestBodyJobTest>,
                >,
                *mut TaskPriority,
                *mut i32,
                DefaultJobState,
                DefaultPlatform,
                unique_ptr<
                    DefaultJobTestAcquireTaskIdTestTestBodyJobTest,
                    default_delete<DefaultJobTestAcquireTaskIdTestTestBodyJobTest>,
                >,
                TaskPriority,
                i32,
            >(platform, &raw mut job, &mut TaskPriority::UserVisible, &mut 1)
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, u8>(
                &raw mut gtest_ar,
                c"0U".as_ptr(),
                c"state->AcquireTaskId()".as_ptr(),
                &0,
                &DefaultJobState::acquire_task_id(state.arrow()),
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
                        c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                        287,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, u8>(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"state->AcquireTaskId()".as_ptr(),
                &1,
                &DefaultJobState::acquire_task_id(state.arrow()),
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
                        c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                        288,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, u8>(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"state->AcquireTaskId()".as_ptr(),
                &2,
                &DefaultJobState::acquire_task_id(state.arrow()),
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
                        c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                        289,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, u8>(
                &raw mut gtest_ar,
                c"3U".as_ptr(),
                c"state->AcquireTaskId()".as_ptr(),
                &3,
                &DefaultJobState::acquire_task_id(state.arrow()),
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
                        c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                        290,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, u8>(
                &raw mut gtest_ar,
                c"4U".as_ptr(),
                c"state->AcquireTaskId()".as_ptr(),
                &4,
                &DefaultJobState::acquire_task_id(state.arrow()),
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
                        c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                        291,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        DefaultJobState::release_task_id(state.arrow(), 1);
        DefaultJobState::release_task_id(state.arrow(), 3);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, u8>(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"state->AcquireTaskId()".as_ptr(),
                &1,
                &DefaultJobState::acquire_task_id(state.arrow()),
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
                        c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                        294,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, u8>(
                &raw mut gtest_ar,
                c"3U".as_ptr(),
                c"state->AcquireTaskId()".as_ptr(),
                &3,
                &DefaultJobState::acquire_task_id(state.arrow()),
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
                        c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                        295,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, u8>(
                &raw mut gtest_ar,
                c"5U".as_ptr(),
                c"state->AcquireTaskId()".as_ptr(),
                &5,
                &DefaultJobState::acquire_task_id(state.arrow()),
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
                        c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                        296,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DEFAULT_JOB_TEST_ACQUIRE_TASK_ID_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_default_job_test_acquire_task_id_test_test_info() {
    *DEFAULT_JOB_TEST_ACQUIRE_TASK_ID_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"DefaultJobTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"AcquireTaskId".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                270,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                270,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                270,
            ),
            UniquePtrDefaultJobTestAcquireTaskIdTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<DefaultJobTestAcquireTaskIdTest>,
                    UniquePtrDefaultJobTestAcquireTaskIdTest,
                >(
                    TestFactoryImpl::<DefaultJobTestAcquireTaskIdTest>::new_default_job_test_acquire_task_id_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestAcquireTaskIdTestTestBodyJobTest {
    pub base: JobTask,
}

impl DefaultJobTestAcquireTaskIdTestTestBodyJobTest {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: JobTask::new() };
        this.base.vptr = rt::table!(DEFAULT_JOB_TEST_ACQUIRE_TASK_ID_TEST_TEST_BODY_JOB_TEST_VTABLE);
        this
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const DefaultJobTestAcquireTaskIdTestTestBodyJobTestVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JobTask::destroy(this as *mut JobTask); }

    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {}

    #[inline]
    pub unsafe fn get_max_concurrency(this: *const Self, p1: usize) -> usize { 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestAcquireTaskIdTestTestBodyJobTestVtable {
    pub destroy: unsafe fn(*mut DefaultJobTestAcquireTaskIdTestTestBodyJobTest),
    pub delete: unsafe fn(*mut DefaultJobTestAcquireTaskIdTestTestBodyJobTest),
    pub run: unsafe fn(*mut DefaultJobTestAcquireTaskIdTestTestBodyJobTest, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const DefaultJobTestAcquireTaskIdTestTestBodyJobTest, usize) -> usize,
}

pub static DEFAULT_JOB_TEST_ACQUIRE_TASK_ID_TEST_TEST_BODY_JOB_TEST_VTABLE: rt::Const<(
    rt::VTable<DefaultJobTestAcquireTaskIdTestTestBodyJobTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultJobTestAcquireTaskIdTestTestBodyJobTestVtable {
        destroy: DefaultJobTestAcquireTaskIdTestTestBodyJobTest::destroy,
        delete: |p0| unsafe {
            DefaultJobTestAcquireTaskIdTestTestBodyJobTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: DefaultJobTestAcquireTaskIdTestTestBodyJobTest::run,
        get_max_concurrency: DefaultJobTestAcquireTaskIdTestTestBodyJobTest::get_max_concurrency,
    },
},));

impl DefaultJobTestAcquireTaskIdTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(DEFAULT_JOB_TEST_ACQUIRE_TASK_ID_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestAcquireTaskIdTestVtable {
    pub destroy: unsafe fn(*mut DefaultJobTestAcquireTaskIdTest),
    pub delete: unsafe fn(*mut DefaultJobTestAcquireTaskIdTest),
    pub set_up: unsafe fn(*mut DefaultJobTestAcquireTaskIdTest),
    pub tear_down: unsafe fn(*mut DefaultJobTestAcquireTaskIdTest),
    pub test_body: unsafe fn(*mut DefaultJobTestAcquireTaskIdTest),
    pub setup: unsafe fn(*mut DefaultJobTestAcquireTaskIdTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEFAULT_JOB_TEST_ACQUIRE_TASK_ID_TEST_VTABLE: rt::Const<(
    rt::VTable<DefaultJobTestAcquireTaskIdTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultJobTestAcquireTaskIdTestVtable {
        destroy: DefaultJobTestAcquireTaskIdTest::destroy,
        delete: |p0| unsafe {
            DefaultJobTestAcquireTaskIdTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DefaultJobTestAcquireTaskIdTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(DefaultJobTestAcquireTaskIdTestTestBodyJobTest as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);
