// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/libplatform/default-job-unittest.cc

use std::ptr;
use crate::include::libplatform::libplatform::{IdleTaskSupport, PriorityMode};
use crate::include::v8_platform::{JobDelegate, JobTask, TaskPriority};
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, __atomic_base, atomic};
use crate::lib::memory::{
    UniquePtrDefaultJobTestAcquireTaskIdTest, UniquePtrDefaultJobTestCancelJobTest,
    UniquePtrDefaultJobTestFinishBeforeJoinTest, UniquePtrDefaultJobTestJobNotifyConcurrencyIncreaseTest,
    UniquePtrDefaultJobTestJoinJobContributesTest, UniquePtrDefaultJobTestLeakHandleTest,
    UniquePtrDefaultJobTestWorkerCountTest, allocator, default_delete, make_shared_2, make_unique, shared_ptr,
    unique_ptr,
};
use crate::lib::string::string;
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::OS;
use crate::src::copies::lib::memory::make_unique_with_args_default_job_handle;
use crate::src::libplatform::default_job::{DefaultJobHandle, DefaultJobState};
use crate::src::libplatform::default_platform::DefaultPlatform;
use crate::test_::unittests::copies::lib::memory::{
    make_unique_job_test, make_unique_job_test_2, make_unique_job_test_3, make_unique_job_test_4,
    make_unique_job_test_5,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_i32;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

/// Verify that cancel() on a job stops running the worker task and causes
/// current workers to yield.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestCancelJobTest {
    pub base: Test,
}

rt::derives!(DefaultJobTestCancelJobTest, base: Test);

impl DefaultJobTestCancelJobTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            platform = DefaultPlatform::construct(
                MAX_TASK as i32,
                IdleTaskSupport::Disabled,
                unique_ptr::new(),
                PriorityMode::DontApply
            )
        );
        // This Job notifies |threads_running| once started and loops until
        // should_yield() returns true, and then returns.
        rt::scoped!(unique_ptr<DefaultJobTestCancelJobTestTestBodyJobTest, default_delete<DefaultJobTestCancelJobTestTestBodyJobTest>>, job = make_unique_job_test());
        let job_raw = job.get();
        rt::scoped!(
            shared_ptr<DefaultJobState>,
            state = make_shared_2::<
                DefaultJobState,
                unique_ptr<
                    DefaultJobTestCancelJobTestTestBodyJobTest,
                    default_delete<DefaultJobTestCancelJobTestTestBodyJobTest>,
                >,
                TaskPriority,
                Ptr<usize>,
                DefaultPlatform,
                Ptr<
                    unique_ptr<
                        DefaultJobTestCancelJobTestTestBodyJobTest,
                        default_delete<DefaultJobTestCancelJobTestTestBodyJobTest>,
                    >,
                >,
                TaskPriority,
                Ptr<usize>,
                DefaultPlatform,
            >(platform, job.p(), Ptr::to(&mut TaskPriority::UserVisible), MAX_TASK_STATIC.p())
        );
        state.notify_concurrency_increase();
        {
            let _guard = rt::scoped(MutexGuard::new(job_raw.mutex.p()));
            while job_raw.worker_count < MAX_TASK {
                job_raw.threads_running.wait(job_raw.mutex.p());
            }
            expect_eq_2!(
                MAX_TASK_STATIC.p(),
                job_raw.worker_count.p(),
                usize,
                usize,
                c"kMaxTask",
                c"job_raw->worker_count",
                c"../../test/unittests/libplatform/default-job-unittest.cc",
                60
            );
        }
        state.cancel_and_wait();
        // Workers should return and this test should not hang.
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DefaultJobTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CancelJob".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/libplatform/default-job-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    18,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/libplatform/default-job-unittest.cc".p(),
                18,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/libplatform/default-job-unittest.cc".p(),
                18,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDefaultJobTestCancelJobTest>(
                    TestFactoryImpl::<DefaultJobTestCancelJobTest>::new_default_job_test_cancel_job_test(),
                ))
                .0,
            )
            .release()
            .cast(),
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
    pub max_concurrency: atomic<usize, __atomic_base<usize>>,
}

rt::derives!(DefaultJobTestCancelJobTestTestBodyJobTest, base: JobTask);

impl DefaultJobTestCancelJobTestTestBodyJobTest {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<JobTask>().m() = JobTask::new();
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_JOB_TEST_CANCEL_JOB_TEST_TEST_BODY_JOB_TEST_VTABLE));
        self.mutex.construct();
        self.threads_running.construct();
        self.m().worker_count = 0;
        self.m().max_concurrency = atomic::<usize, __atomic_base<usize>>::from_value(TOO_MANY_TASKS);
    }

    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<DefaultJobTestCancelJobTestTestBodyJobTestVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_JOB_TEST_CANCEL_JOB_TEST_TEST_BODY_JOB_TEST_VTABLE));
        self.threads_running.destroy();
        self.mutex.destroy();
        JobTask::destroy(self);
    }

    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        {
            let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
            self.m().worker_count = self.worker_count.wrapping_add(1);
        }
        self.threads_running.notify_one();
        while !delegate.should_yield() {}
    }

    #[inline]
    pub unsafe fn get_max_concurrency(&self, p1: usize) -> usize { self.max_concurrency.load(MEMORY_ORDER_RELAXED) }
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
    type_info: ptr::null(),
    slots: DefaultJobTestCancelJobTestTestBodyJobTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
        get_max_concurrency: |p0, p1| unsafe { (*p0).get_max_concurrency(p1) },
    },
},));

impl DefaultJobTestCancelJobTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_JOB_TEST_CANCEL_JOB_TEST_VTABLE));
        // Verify that cancel() on a job stops running the worker task and causes
        // current workers to yield.
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: DefaultJobTestCancelJobTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

/// Verify that join() on a job contributes to max concurrency and waits for all
/// workers to return.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestJoinJobContributesTest {
    pub base: Test,
}

rt::derives!(DefaultJobTestJoinJobContributesTest, base: Test);

impl DefaultJobTestJoinJobContributesTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            platform = DefaultPlatform::construct(
                TEST_BODY_MAX_TASK as i32,
                IdleTaskSupport::Disabled,
                unique_ptr::new(),
                PriorityMode::DontApply
            )
        );
        // This Job notifies |threads_running| once started and blocks on a barrier
        // until kMaxTask + 1 threads reach that point, and then returns.
        rt::scoped!(unique_ptr<DefaultJobTestJoinJobContributesTestTestBodyJobTest, default_delete<DefaultJobTestJoinJobContributesTestTestBodyJobTest>>, job = make_unique_job_test_3());
        let job_raw = job.get();
        rt::scoped!(
            shared_ptr<DefaultJobState>,
            state = make_shared_2::<
                DefaultJobState,
                unique_ptr<
                    DefaultJobTestJoinJobContributesTestTestBodyJobTest,
                    default_delete<DefaultJobTestJoinJobContributesTestTestBodyJobTest>,
                >,
                TaskPriority,
                Ptr<usize>,
                DefaultPlatform,
                Ptr<
                    unique_ptr<
                        DefaultJobTestJoinJobContributesTestTestBodyJobTest,
                        default_delete<DefaultJobTestJoinJobContributesTestTestBodyJobTest>,
                    >,
                >,
                TaskPriority,
                Ptr<usize>,
                DefaultPlatform,
            >(
                platform, job.p(), Ptr::to(&mut TaskPriority::UserVisible), TEST_BODY_MAX_TASK_STATIC.p()
            )
        );
        state.notify_concurrency_increase();
        // The main thread contributing is necessary for |worker_count| to reach
        // kMaxTask + 1 thus, join() should not hang.
        state.join();
        expect_eq_2!(Ptr::to(&mut 0), job_raw.max_concurrency.p(), u32, atomic<usize, __atomic_base<usize>>, c"0U", c"job_raw->max_concurrency", c"../../test/unittests/libplatform/default-job-unittest.cc", 105);
    }
}

pub static DEFAULT_JOB_TEST_JOIN_JOB_CONTRIBUTES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_default_job_test_join_job_contributes_test_test_info() {
    *DEFAULT_JOB_TEST_JOIN_JOB_CONTRIBUTES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DefaultJobTest".p(), rt::zeroed!(allocator<i8>))).0), c"JoinJobContributes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libplatform/default-job-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 68)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/default-job-unittest.cc".p(), 68), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/default-job-unittest.cc".p(), 68), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDefaultJobTestJoinJobContributesTest>(TestFactoryImpl::<DefaultJobTestJoinJobContributesTest>::new_default_job_test_join_job_contributes_test())).0).release().cast())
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
    pub max_concurrency: atomic<usize, __atomic_base<usize>>,
}

rt::derives!(DefaultJobTestJoinJobContributesTestTestBodyJobTest, base: JobTask);

impl DefaultJobTestJoinJobContributesTestTestBodyJobTest {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<JobTask>().m() = JobTask::new();
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_JOB_TEST_JOIN_JOB_CONTRIBUTES_TEST_TEST_BODY_JOB_TEST_VTABLE));
        self.mutex.construct();
        self.threads_running.construct();
        self.m().worker_count = 0;
        self.m().max_concurrency = atomic::<usize, __atomic_base<usize>>::from_value(4 + 1);
    }

    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<DefaultJobTestJoinJobContributesTestTestBodyJobTestVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_JOB_TEST_JOIN_JOB_CONTRIBUTES_TEST_TEST_BODY_JOB_TEST_VTABLE));
        self.threads_running.destroy();
        self.mutex.destroy();
        JobTask::destroy(self);
    }

    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.m().worker_count = self.worker_count.wrapping_add(1);
        self.threads_running.notify_all();
        while self.worker_count < 4 + 1 {
            self.threads_running.wait(self.mutex.p());
        }
        self.max_concurrency.dec();
    }

    #[inline]
    pub unsafe fn get_max_concurrency(&self, p1: usize) -> usize { self.max_concurrency.load(MEMORY_ORDER_RELAXED) }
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
    type_info: ptr::null(),
    slots: DefaultJobTestJoinJobContributesTestTestBodyJobTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
        get_max_concurrency: |p0, p1| unsafe { (*p0).get_max_concurrency(p1) },
    },
},));

impl DefaultJobTestJoinJobContributesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_JOB_TEST_JOIN_JOB_CONTRIBUTES_TEST_VTABLE));
        // Verify that join() on a job contributes to max concurrency and waits for all
        // workers to return.
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: DefaultJobTestJoinJobContributesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// Verify that join() on a job that uses |worker_count| eventually converges
/// and doesn't hang.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestWorkerCountTest {
    pub base: Test,
}

rt::derives!(DefaultJobTestWorkerCountTest, base: Test);

impl DefaultJobTestWorkerCountTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            platform = DefaultPlatform::construct(
                DEFAULT_JOB_TEST_WORKER_COUNT_TEST_TEST_BODY_MAX_TASK as i32,
                IdleTaskSupport::Disabled,
                unique_ptr::new(),
                PriorityMode::DontApply
            )
        );
        // This Job spawns a workers until the first worker task completes.
        rt::scoped!(unique_ptr<DefaultJobTestWorkerCountTestTestBodyJobTest, default_delete<DefaultJobTestWorkerCountTestTestBodyJobTest>>, job = make_unique_job_test_5());
        let job_raw = job.get();
        rt::scoped!(
            shared_ptr<DefaultJobState>,
            state = make_shared_2::<
                DefaultJobState,
                unique_ptr<
                    DefaultJobTestWorkerCountTestTestBodyJobTest,
                    default_delete<DefaultJobTestWorkerCountTestTestBodyJobTest>,
                >,
                TaskPriority,
                Ptr<usize>,
                DefaultPlatform,
                Ptr<
                    unique_ptr<
                        DefaultJobTestWorkerCountTestTestBodyJobTest,
                        default_delete<DefaultJobTestWorkerCountTestTestBodyJobTest>,
                    >,
                >,
                TaskPriority,
                Ptr<usize>,
                DefaultPlatform,
            >(
                platform,
                job.p(),
                Ptr::to(&mut TaskPriority::UserVisible),
                DEFAULT_JOB_TEST_WORKER_COUNT_TEST_TEST_BODY_MAX_TASK_STATIC.p()
            )
        );
        state.notify_concurrency_increase();
        // get_max_concurrency() eventually returns 0 thus, join() should not hang.
        state.join();
        expect_eq_2!(Ptr::to(&mut 0), job_raw.max_concurrency.p(), u32, atomic<usize, __atomic_base<usize>>, c"0U", c"job_raw->max_concurrency", c"../../test/unittests/libplatform/default-job-unittest.cc", 140);
    }
}

pub static DEFAULT_JOB_TEST_WORKER_COUNT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_default_job_test_worker_count_test_test_info() {
    *DEFAULT_JOB_TEST_WORKER_COUNT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DefaultJobTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"WorkerCount".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/libplatform/default-job-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    110,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/libplatform/default-job-unittest.cc".p(),
                110,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/libplatform/default-job-unittest.cc".p(),
                110,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDefaultJobTestWorkerCountTest>(
                    TestFactoryImpl::<DefaultJobTestWorkerCountTest>::new_default_job_test_worker_count_test(),
                ))
                .0,
            )
            .release()
            .cast(),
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
    pub max_concurrency: atomic<usize, __atomic_base<usize>>,
}

rt::derives!(DefaultJobTestWorkerCountTestTestBodyJobTest, base: JobTask);

impl DefaultJobTestWorkerCountTestTestBodyJobTest {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<JobTask>().m() = JobTask::new();
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_JOB_TEST_WORKER_COUNT_TEST_TEST_BODY_JOB_TEST_VTABLE));
        self.mutex.construct();
        self.m().max_concurrency =
            atomic::<usize, __atomic_base<usize>>::from_value(DEFAULT_JOB_TEST_WORKER_COUNT_TEST_TEST_BODY_MAX_TASK);
    }

    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<DefaultJobTestWorkerCountTestTestBodyJobTestVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_JOB_TEST_WORKER_COUNT_TEST_TEST_BODY_JOB_TEST_VTABLE));
        self.mutex.destroy();
        JobTask::destroy(self);
    }

    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        if self.max_concurrency.to_value() > 0 {
            self.max_concurrency.dec();
        }
    }

    #[inline]
    pub unsafe fn get_max_concurrency(&self, worker_count: usize) -> usize {
        worker_count.wrapping_add(self.max_concurrency.load(MEMORY_ORDER_RELAXED))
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
    type_info: ptr::null(),
    slots: DefaultJobTestWorkerCountTestTestBodyJobTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
        get_max_concurrency: |p0, p1| unsafe { (*p0).get_max_concurrency(p1) },
    },
},));

impl DefaultJobTestWorkerCountTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_JOB_TEST_WORKER_COUNT_TEST_VTABLE));
        // Verify that join() on a job that uses |worker_count| eventually converges
        // and doesn't hang.
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: DefaultJobTestWorkerCountTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

/// Verify that calling notify_concurrency_increase() (re-)schedules tasks with the
/// intended concurrency.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestJobNotifyConcurrencyIncreaseTest {
    pub base: Test,
}

rt::derives!(DefaultJobTestJobNotifyConcurrencyIncreaseTest, base: Test);

impl DefaultJobTestJobNotifyConcurrencyIncreaseTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            platform = DefaultPlatform::construct(
                DEFAULT_JOB_TEST_JOB_NOTIFY_CONCURRENCY_INCREASE_TEST_TEST_BODY_MAX_TASK as i32,
                IdleTaskSupport::Disabled,
                unique_ptr::new(),
                PriorityMode::DontApply
            )
        );
        // This Job notifies |threads_running| once started and blocks on a barrier
        // until kMaxTask threads reach that point, and then returns.
        rt::scoped!(unique_ptr<DefaultJobTestJobNotifyConcurrencyIncreaseTestTestBodyJobTest, default_delete<DefaultJobTestJobNotifyConcurrencyIncreaseTestTestBodyJobTest>>, job = make_unique_job_test_4());
        let job_raw = job.get();
        rt::scoped!(
            shared_ptr<DefaultJobState>,
            state = make_shared_2::<
                DefaultJobState,
                unique_ptr<
                    DefaultJobTestJobNotifyConcurrencyIncreaseTestTestBodyJobTest,
                    default_delete<DefaultJobTestJobNotifyConcurrencyIncreaseTestTestBodyJobTest>,
                >,
                TaskPriority,
                Ptr<usize>,
                DefaultPlatform,
                Ptr<
                    unique_ptr<
                        DefaultJobTestJobNotifyConcurrencyIncreaseTestTestBodyJobTest,
                        default_delete<DefaultJobTestJobNotifyConcurrencyIncreaseTestTestBodyJobTest>,
                    >,
                >,
                TaskPriority,
                Ptr<usize>,
                DefaultPlatform,
            >(
                platform,
                job.p(),
                Ptr::to(&mut TaskPriority::UserVisible),
                DEFAULT_JOB_TEST_JOB_NOTIFY_CONCURRENCY_INCREASE_TEST_TEST_BODY_MAX_TASK_STATIC.p()
            )
        );
        state.notify_concurrency_increase();
        {
            let _guard = rt::scoped(MutexGuard::new(job_raw.mutex.p()));
            while job_raw.worker_count < 4 / 2 {
                job_raw.threads_running.wait(job_raw.mutex.p());
            }
            expect_eq!(
                Ptr::to(&mut (4 / 2)),
                job_raw.worker_count.p(),
                usize,
                usize,
                c"kMaxTask / 2",
                c"job_raw->worker_count",
                c"../../test/unittests/libplatform/default-job-unittest.cc",
                186
            );
            job_raw.max_concurrency.assign(DEFAULT_JOB_TEST_JOB_NOTIFY_CONCURRENCY_INCREASE_TEST_TEST_BODY_MAX_TASK);
        }
        state.notify_concurrency_increase();
        // Workers should reach |continue_flag| and eventually return thus, join()
        // should not hang.
        state.join();
        expect_eq_2!(Ptr::to(&mut 0), job_raw.max_concurrency.p(), u32, atomic<usize, __atomic_base<usize>>, c"0U", c"job_raw->max_concurrency", c"../../test/unittests/libplatform/default-job-unittest.cc", 194);
    }
}

pub static DEFAULT_JOB_TEST_JOB_NOTIFY_CONCURRENCY_INCREASE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_default_job_test_job_notify_concurrency_increase_test_test_info() {
    *DEFAULT_JOB_TEST_JOB_NOTIFY_CONCURRENCY_INCREASE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DefaultJobTest".p(), rt::zeroed!(allocator<i8>))).0), c"JobNotifyConcurrencyIncrease".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libplatform/default-job-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 145)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/default-job-unittest.cc".p(), 145), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/default-job-unittest.cc".p(), 145), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDefaultJobTestJobNotifyConcurrencyIncreaseTest>(TestFactoryImpl::<DefaultJobTestJobNotifyConcurrencyIncreaseTest>::new_default_job_test_job_notify_concurrency_increase_test())).0).release().cast())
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
    pub max_concurrency: atomic<usize, __atomic_base<usize>>,
}

rt::derives!(DefaultJobTestJobNotifyConcurrencyIncreaseTestTestBodyJobTest, base: JobTask);

impl DefaultJobTestJobNotifyConcurrencyIncreaseTestTestBodyJobTest {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<JobTask>().m() = JobTask::new();
        self.m().vptr =
            Ptr::new(rt::table!(DEFAULT_JOB_TEST_JOB_NOTIFY_CONCURRENCY_INCREASE_TEST_TEST_BODY_JOB_TEST_VTABLE));
        self.mutex.construct();
        self.threads_running.construct();
        self.m().continue_flag = false;
        self.m().worker_count = 0;
        self.m().max_concurrency = atomic::<usize, __atomic_base<usize>>::from_value(4 / 2);
    }

    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<DefaultJobTestJobNotifyConcurrencyIncreaseTestTestBodyJobTestVtable>>()).delete)(
            self.p().raw(),
        )
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr =
            Ptr::new(rt::table!(DEFAULT_JOB_TEST_JOB_NOTIFY_CONCURRENCY_INCREASE_TEST_TEST_BODY_JOB_TEST_VTABLE));
        self.threads_running.destroy();
        self.mutex.destroy();
        JobTask::destroy(self);
    }

    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.m().worker_count = self.worker_count.wrapping_add(1);
        self.threads_running.notify_all();
        // Wait synchronously until |kMaxTask| workers reach this point.
        while self.worker_count < DEFAULT_JOB_TEST_JOB_NOTIFY_CONCURRENCY_INCREASE_TEST_TEST_BODY_MAX_TASK {
            self.threads_running.wait(self.mutex.p());
        }
        self.max_concurrency.dec();
    }

    #[inline]
    pub unsafe fn get_max_concurrency(&self, p1: usize) -> usize { self.max_concurrency.load(MEMORY_ORDER_RELAXED) }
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
    type_info: ptr::null(),
    slots: DefaultJobTestJobNotifyConcurrencyIncreaseTestTestBodyJobTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
        get_max_concurrency: |p0, p1| unsafe { (*p0).get_max_concurrency(p1) },
    },
},));

impl DefaultJobTestJobNotifyConcurrencyIncreaseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_JOB_TEST_JOB_NOTIFY_CONCURRENCY_INCREASE_TEST_VTABLE));
        // Verify that calling notify_concurrency_increase() (re-)schedules tasks with the
        // intended concurrency.
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: DefaultJobTestJobNotifyConcurrencyIncreaseTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// Verify that join() doesn't contribute if the Job is already finished.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestFinishBeforeJoinTest {
    pub base: Test,
}

rt::derives!(DefaultJobTestFinishBeforeJoinTest, base: Test);

impl DefaultJobTestFinishBeforeJoinTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            platform = DefaultPlatform::construct(
                DEFAULT_JOB_TEST_FINISH_BEFORE_JOIN_TEST_TEST_BODY_MAX_TASK as i32,
                IdleTaskSupport::Disabled,
                unique_ptr::new(),
                PriorityMode::DontApply
            )
        );
        // This Job notifies |threads_running| once started and returns.
        rt::scoped!(unique_ptr<DefaultJobTestFinishBeforeJoinTestTestBodyJobTest, default_delete<DefaultJobTestFinishBeforeJoinTestTestBodyJobTest>>, job = make_unique_job_test_2());
        let job_raw = job.get();
        rt::scoped!(
            shared_ptr<DefaultJobState>,
            state = make_shared_2::<
                DefaultJobState,
                unique_ptr<
                    DefaultJobTestFinishBeforeJoinTestTestBodyJobTest,
                    default_delete<DefaultJobTestFinishBeforeJoinTestTestBodyJobTest>,
                >,
                TaskPriority,
                Ptr<usize>,
                DefaultPlatform,
                Ptr<
                    unique_ptr<
                        DefaultJobTestFinishBeforeJoinTestTestBodyJobTest,
                        default_delete<DefaultJobTestFinishBeforeJoinTestTestBodyJobTest>,
                    >,
                >,
                TaskPriority,
                Ptr<usize>,
                DefaultPlatform,
            >(
                platform,
                job.p(),
                Ptr::to(&mut TaskPriority::UserVisible),
                DEFAULT_JOB_TEST_FINISH_BEFORE_JOIN_TEST_TEST_BODY_MAX_TASK_STATIC.p()
            )
        );
        state.notify_concurrency_increase();
        {
            let _guard = rt::scoped(MutexGuard::new(job_raw.mutex.p()));
            while job_raw.worker_count < 4 * 5 {
                job_raw.worker_ran.wait(job_raw.mutex.p());
            }
            expect_eq_2!(
                Ptr::to(&mut (4 * 5)),
                job_raw.worker_count.p(),
                usize,
                usize,
                c"kMaxTask * 5",
                c"job_raw->worker_count",
                c"../../test/unittests/libplatform/default-job-unittest.cc",
                238
            );
        }
        state.join();
        expect_eq_2!(Ptr::to(&mut 0), job_raw.max_concurrency.p(), u32, atomic<usize, __atomic_base<usize>>, c"0U", c"job_raw->max_concurrency", c"../../test/unittests/libplatform/default-job-unittest.cc", 242);
    }
}

pub static DEFAULT_JOB_TEST_FINISH_BEFORE_JOIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_default_job_test_finish_before_join_test_test_info() {
    *DEFAULT_JOB_TEST_FINISH_BEFORE_JOIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DefaultJobTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FinishBeforeJoin".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/libplatform/default-job-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    198,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/libplatform/default-job-unittest.cc".p(),
                198,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/libplatform/default-job-unittest.cc".p(),
                198,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDefaultJobTestFinishBeforeJoinTest>(
                    TestFactoryImpl::<DefaultJobTestFinishBeforeJoinTest>::new_default_job_test_finish_before_join_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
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
    pub max_concurrency: atomic<usize, __atomic_base<usize>>,
}

rt::derives!(DefaultJobTestFinishBeforeJoinTestTestBodyJobTest, base: JobTask);

impl DefaultJobTestFinishBeforeJoinTestTestBodyJobTest {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<JobTask>().m() = JobTask::new();
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_JOB_TEST_FINISH_BEFORE_JOIN_TEST_TEST_BODY_JOB_TEST_VTABLE));
        self.m().main_thread_id = OS::get_current_thread_id();
        self.mutex.construct();
        self.worker_ran.construct();
        self.m().worker_count = 0;
        self.m().max_concurrency = atomic::<usize, __atomic_base<usize>>::from_value(4 * 5);
    }

    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<DefaultJobTestFinishBeforeJoinTestTestBodyJobTestVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_JOB_TEST_FINISH_BEFORE_JOIN_TEST_TEST_BODY_JOB_TEST_VTABLE));
        self.worker_ran.destroy();
        self.mutex.destroy();
        JobTask::destroy(self);
    }

    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.m().worker_count = self.worker_count.wrapping_add(1);
        // Assert that main thread doesn't contribute in this test.
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_i32(c"main_thread_id".p(), c"base::OS::GetCurrentThreadId()".p(), self.main_thread_id.p(), Ptr::to(&mut OS::get_current_thread_id())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/libplatform/default-job-unittest.cc".p(),
                        211,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        self.worker_ran.notify_all();
        self.max_concurrency.dec();
    }

    #[inline]
    pub unsafe fn get_max_concurrency(&self, p1: usize) -> usize { self.max_concurrency.load(MEMORY_ORDER_RELAXED) }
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
    type_info: ptr::null(),
    slots: DefaultJobTestFinishBeforeJoinTestTestBodyJobTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
        get_max_concurrency: |p0, p1| unsafe { (*p0).get_max_concurrency(p1) },
    },
},));

impl DefaultJobTestFinishBeforeJoinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_JOB_TEST_FINISH_BEFORE_JOIN_TEST_VTABLE));
        // Verify that join() doesn't contribute if the Job is already finished.
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: DefaultJobTestFinishBeforeJoinTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// Verify that destroying a DefaultJobHandle triggers a DCHECK if neither join()
/// or cancel() was called.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestLeakHandleTest {
    pub base: Test,
}

rt::derives!(DefaultJobTestLeakHandleTest, base: Test);

impl DefaultJobTestLeakHandleTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            platform =
                DefaultPlatform::construct(0, IdleTaskSupport::Disabled, unique_ptr::new(), PriorityMode::DontApply)
        );
        rt::scoped!(unique_ptr<DefaultJobTestLeakHandleTestTestBodyJobTest, default_delete<DefaultJobTestLeakHandleTestTestBodyJobTest>>, job = make_unique::<_, unique_ptr<DefaultJobTestLeakHandleTestTestBodyJobTest, default_delete<DefaultJobTestLeakHandleTestTestBodyJobTest>>>(DefaultJobTestLeakHandleTestTestBodyJobTest::new()));
        rt::scoped!(
            shared_ptr<DefaultJobState>,
            state = make_shared_2::<
                DefaultJobState,
                unique_ptr<
                    DefaultJobTestLeakHandleTestTestBodyJobTest,
                    default_delete<DefaultJobTestLeakHandleTestTestBodyJobTest>,
                >,
                TaskPriority,
                i32,
                DefaultPlatform,
                Ptr<
                    unique_ptr<
                        DefaultJobTestLeakHandleTestTestBodyJobTest,
                        default_delete<DefaultJobTestLeakHandleTestTestBodyJobTest>,
                    >,
                >,
                TaskPriority,
                Ptr<i32>,
                DefaultPlatform,
            >(platform, job.p(), Ptr::to(&mut TaskPriority::UserVisible), Ptr::to(&mut 1))
        );
        rt::scoped!(unique_ptr<DefaultJobHandle, default_delete<DefaultJobHandle>>, handle = make_unique_with_args_default_job_handle(state.p()));
        handle.join();
    }
}

pub static DEFAULT_JOB_TEST_LEAK_HANDLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_default_job_test_leak_handle_test_test_info() {
    *DEFAULT_JOB_TEST_LEAK_HANDLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DefaultJobTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LeakHandle".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/libplatform/default-job-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    247,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/libplatform/default-job-unittest.cc".p(),
                247,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/libplatform/default-job-unittest.cc".p(),
                247,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDefaultJobTestLeakHandleTest>(
                    TestFactoryImpl::<DefaultJobTestLeakHandleTest>::new_default_job_test_leak_handle_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestLeakHandleTestTestBodyJobTest {
    pub base: JobTask,
}

rt::derives!(DefaultJobTestLeakHandleTestTestBodyJobTest, base: JobTask);

impl DefaultJobTestLeakHandleTestTestBodyJobTest {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: JobTask::new() };
        this.vptr = Ptr::new(rt::table!(DEFAULT_JOB_TEST_LEAK_HANDLE_TEST_TEST_BODY_JOB_TEST_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<DefaultJobTestLeakHandleTestTestBodyJobTestVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { JobTask::destroy(self); }

    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {}

    #[inline]
    pub unsafe fn get_max_concurrency(&self, p1: usize) -> usize { 0 }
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
    type_info: ptr::null(),
    slots: DefaultJobTestLeakHandleTestTestBodyJobTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
        get_max_concurrency: |p0, p1| unsafe { (*p0).get_max_concurrency(p1) },
    },
},));

impl DefaultJobTestLeakHandleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_JOB_TEST_LEAK_HANDLE_TEST_VTABLE));
        // Verify that destroying a DefaultJobHandle triggers a DCHECK if neither join()
        // or cancel() was called.
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: DefaultJobTestLeakHandleTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestAcquireTaskIdTest {
    pub base: Test,
}

rt::derives!(DefaultJobTestAcquireTaskIdTest, base: Test);

impl DefaultJobTestAcquireTaskIdTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            platform =
                DefaultPlatform::construct(0, IdleTaskSupport::Disabled, unique_ptr::new(), PriorityMode::DontApply)
        );
        rt::scoped!(unique_ptr<DefaultJobTestAcquireTaskIdTestTestBodyJobTest, default_delete<DefaultJobTestAcquireTaskIdTestTestBodyJobTest>>, job = make_unique::<_, unique_ptr<DefaultJobTestAcquireTaskIdTestTestBodyJobTest, default_delete<DefaultJobTestAcquireTaskIdTestTestBodyJobTest>>>(DefaultJobTestAcquireTaskIdTestTestBodyJobTest::new()));
        rt::scoped!(
            shared_ptr<DefaultJobState>,
            state = make_shared_2::<
                DefaultJobState,
                unique_ptr<
                    DefaultJobTestAcquireTaskIdTestTestBodyJobTest,
                    default_delete<DefaultJobTestAcquireTaskIdTestTestBodyJobTest>,
                >,
                TaskPriority,
                i32,
                DefaultPlatform,
                Ptr<
                    unique_ptr<
                        DefaultJobTestAcquireTaskIdTestTestBodyJobTest,
                        default_delete<DefaultJobTestAcquireTaskIdTestTestBodyJobTest>,
                    >,
                >,
                TaskPriority,
                Ptr<i32>,
                DefaultPlatform,
            >(platform, job.p(), Ptr::to(&mut TaskPriority::UserVisible), Ptr::to(&mut 1))
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut state.acquire_task_id()),
            u32,
            u8,
            c"0U",
            c"state->AcquireTaskId()",
            c"../../test/unittests/libplatform/default-job-unittest.cc",
            287
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut state.acquire_task_id()),
            u32,
            u8,
            c"1U",
            c"state->AcquireTaskId()",
            c"../../test/unittests/libplatform/default-job-unittest.cc",
            288
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut state.acquire_task_id()),
            u32,
            u8,
            c"2U",
            c"state->AcquireTaskId()",
            c"../../test/unittests/libplatform/default-job-unittest.cc",
            289
        );
        expect_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut state.acquire_task_id()),
            u32,
            u8,
            c"3U",
            c"state->AcquireTaskId()",
            c"../../test/unittests/libplatform/default-job-unittest.cc",
            290
        );
        expect_eq!(
            Ptr::to(&mut 4),
            Ptr::to(&mut state.acquire_task_id()),
            u32,
            u8,
            c"4U",
            c"state->AcquireTaskId()",
            c"../../test/unittests/libplatform/default-job-unittest.cc",
            291
        );
        state.release_task_id(1);
        state.release_task_id(3);
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut state.acquire_task_id()),
            u32,
            u8,
            c"1U",
            c"state->AcquireTaskId()",
            c"../../test/unittests/libplatform/default-job-unittest.cc",
            294
        );
        expect_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut state.acquire_task_id()),
            u32,
            u8,
            c"3U",
            c"state->AcquireTaskId()",
            c"../../test/unittests/libplatform/default-job-unittest.cc",
            295
        );
        expect_eq_2!(
            Ptr::to(&mut 5),
            Ptr::to(&mut state.acquire_task_id()),
            u32,
            u8,
            c"5U",
            c"state->AcquireTaskId()",
            c"../../test/unittests/libplatform/default-job-unittest.cc",
            296
        );
    }
}

pub static DEFAULT_JOB_TEST_ACQUIRE_TASK_ID_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_default_job_test_acquire_task_id_test_test_info() {
    *DEFAULT_JOB_TEST_ACQUIRE_TASK_ID_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DefaultJobTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"AcquireTaskId".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/libplatform/default-job-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    270,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/libplatform/default-job-unittest.cc".p(),
                270,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/libplatform/default-job-unittest.cc".p(),
                270,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDefaultJobTestAcquireTaskIdTest>(
                    TestFactoryImpl::<DefaultJobTestAcquireTaskIdTest>::new_default_job_test_acquire_task_id_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTestAcquireTaskIdTestTestBodyJobTest {
    pub base: JobTask,
}

rt::derives!(DefaultJobTestAcquireTaskIdTestTestBodyJobTest, base: JobTask);

impl DefaultJobTestAcquireTaskIdTestTestBodyJobTest {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: JobTask::new() };
        this.vptr = Ptr::new(rt::table!(DEFAULT_JOB_TEST_ACQUIRE_TASK_ID_TEST_TEST_BODY_JOB_TEST_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<DefaultJobTestAcquireTaskIdTestTestBodyJobTestVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { JobTask::destroy(self); }

    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {}

    #[inline]
    pub unsafe fn get_max_concurrency(&self, p1: usize) -> usize { 0 }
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
    type_info: ptr::null(),
    slots: DefaultJobTestAcquireTaskIdTestTestBodyJobTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
        get_max_concurrency: |p0, p1| unsafe { (*p0).get_max_concurrency(p1) },
    },
},));

impl DefaultJobTestAcquireTaskIdTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_JOB_TEST_ACQUIRE_TASK_ID_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: DefaultJobTestAcquireTaskIdTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
