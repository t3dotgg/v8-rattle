// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/libplatform/default-job-unittest.cc

use crate::include::libplatform::libplatform::{idle_task_support, priority_mode};
use crate::include::v8_platform::{JobDelegate, JobDelegate_vtable, JobTask, task_priority};
use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_usize_0};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::{
    __Cr_make_shared_DefaultPlatform_ptr_ref_unique_ptr_JobTest_ref__587c3,
    __Cr_make_shared_DefaultPlatform_ptr_ref_unique_ptr_JobTest_ref__f6b1d,
};
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_33c1_333c1, __Cr_unique_ptr_6f06_86f06, __Cr_unique_ptr_TracingController_f7ec3, make_unique_T_712,
    unique_ptr_2061, unique_ptr_6e2b, unique_ptr_b7eb, unique_ptr_dc0b, unique_ptr_f27c,
};
use crate::lib::string::string;
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::OS;
use crate::src::copies::lib::__memory::unique_ptr::make_unique_DefaultJobHandle_09ce;
use crate::src::libplatform::default_job::{DefaultJobHandle, DefaultJobState};
use crate::src::libplatform::default_platform::DefaultPlatform;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_JobTest_0_712_7773b, __Cr_make_unique_JobTest_0_712_8631b, __Cr_make_unique_JobTest_0_712_8aabd,
    __Cr_make_unique_JobTest_0_712_9692b, __Cr_make_unique_JobTest_0_712_dd85d,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperNE_i32_i32;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetTestTypeId, MakeAndRegisterTestInfo};

/// Verify that Cancel() on a job stops running the worker task and causes
/// current workers to yield.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTest_CancelJob_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTest_CancelJob_Test_vtable {
    pub destroy: unsafe fn(*mut DefaultJobTest_CancelJob_Test),
    pub delete: unsafe fn(*mut DefaultJobTest_CancelJob_Test),
    pub SetUp: unsafe fn(*mut DefaultJobTest_CancelJob_Test),
    pub TearDown: unsafe fn(*mut DefaultJobTest_CancelJob_Test),
    pub TestBody: unsafe fn(*mut DefaultJobTest_CancelJob_Test),
    pub Setup: unsafe fn(*mut DefaultJobTest_CancelJob_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DefaultJobTest_CancelJob_Test_VTABLE: rt::Const<(rt::VTable<DefaultJobTest_CancelJob_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DefaultJobTest_CancelJob_Test_vtable {
            destroy: DefaultJobTest_CancelJob_Test::dtor,
            delete: |p0| unsafe {
                DefaultJobTest_CancelJob_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: DefaultJobTest_CancelJob_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DefaultJobTest_CancelJob_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DefaultJobTest_CancelJob_Test_VTABLE.0.0.slots as *const rt::Table;
        // Verify that Cancel() on a job stops running the worker task and causes
        // current workers to yield.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(platform, DefaultPlatform);
        DefaultPlatform::ctor(
            platform,
            DefaultJobTest_CancelJob_Test_TestBody_kMaxTask as i32,
            idle_task_support::kDisabled,
            __Cr_unique_ptr_TracingController_f7ec3::new_157(),
            priority_mode::kDontApply,
        );
        let _platform = rt::guard(platform);
        // This Job notifies |threads_running| once started and loops until
        // ShouldYield() returns true, and then returns.
        let mut job = __Cr_make_unique_JobTest_0_712_8aabd();
        let _job = rt::guard(&raw mut job);
        let job_raw = job.get();
        let mut state = __Cr_make_shared_DefaultPlatform_ptr_ref_unique_ptr_JobTest_ref__f6b1d::<
            DefaultJobTest_CancelJob_Test_TestBody_JobTest,
        >(
            platform,
            &raw mut job,
            &mut task_priority::kUserVisible,
            DefaultJobTest_CancelJob_Test_TestBody_kMaxTask_.p(),
        );
        let _state = rt::guard(&raw mut state);
        DefaultJobState::NotifyConcurrencyIncrease(state.op_arrow());
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*job_raw).mutex));
            while (*job_raw).worker_count < DefaultJobTest_CancelJob_Test_TestBody_kMaxTask {
                ConditionVariable::Wait(&raw mut (*job_raw).threads_running, &raw mut (*job_raw).mutex);
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"kMaxTask".as_ptr(),
                    c"job_raw->worker_count".as_ptr(),
                    DefaultJobTest_CancelJob_Test_TestBody_kMaxTask_.p(),
                    &raw const (*job_raw).worker_count,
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
                            c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                            60,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
        DefaultJobState::CancelAndWait(state.op_arrow());
        // Workers should return and this test should not hang.
    }
}

pub static DefaultJobTest_CancelJob_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DefaultJobTest_CancelJob_Test_test_info_() {
    *DefaultJobTest_CancelJob_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dc0b);
        string::ctor_0(t_1.p(), c"DefaultJobTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CancelJob".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    18,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                18,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                18,
            ),
            unique_ptr_dc0b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DefaultJobTest_CancelJob_Test>>(TestFactoryImpl::<
                    DefaultJobTest_CancelJob_Test,
                >::internal_new_97540(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DefaultJobTest_CancelJob_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub const DefaultJobTest_CancelJob_Test_TestBody_kTooManyTasks: usize = 1000;

pub const DefaultJobTest_CancelJob_Test_TestBody_kMaxTask: usize = 4;

pub static DefaultJobTest_CancelJob_Test_TestBody_kMaxTask_: rt::Const<usize> =
    rt::Const::new(DefaultJobTest_CancelJob_Test_TestBody_kMaxTask);

/// This Job notifies |threads_running| once started and loops until
/// ShouldYield() returns true, and then returns.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTest_CancelJob_Test_TestBody_JobTest {
    pub base: JobTask,
    pub mutex: Mutex,
    pub threads_running: ConditionVariable,
    pub worker_count: usize,
    pub max_concurrency: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTest_CancelJob_Test_TestBody_JobTest_vtable {
    pub destroy: unsafe fn(*mut DefaultJobTest_CancelJob_Test_TestBody_JobTest),
    pub delete: unsafe fn(*mut DefaultJobTest_CancelJob_Test_TestBody_JobTest),
    pub Run: unsafe fn(*mut DefaultJobTest_CancelJob_Test_TestBody_JobTest, *mut JobDelegate),
    pub GetMaxConcurrency: unsafe fn(*const DefaultJobTest_CancelJob_Test_TestBody_JobTest, usize) -> usize,
}

pub static DefaultJobTest_CancelJob_Test_TestBody_JobTest_VTABLE: rt::Const<(
    rt::VTable<DefaultJobTest_CancelJob_Test_TestBody_JobTest_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultJobTest_CancelJob_Test_TestBody_JobTest_vtable {
        destroy: DefaultJobTest_CancelJob_Test_TestBody_JobTest::dtor,
        delete: |p0| unsafe {
            DefaultJobTest_CancelJob_Test_TestBody_JobTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: DefaultJobTest_CancelJob_Test_TestBody_JobTest::Run,
        GetMaxConcurrency: DefaultJobTest_CancelJob_Test_TestBody_JobTest::GetMaxConcurrency,
    },
},));

impl DefaultJobTest_CancelJob_Test_TestBody_JobTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut JobTask) = JobTask::new();
        (*this).base.vptr =
            &raw const DefaultJobTest_CancelJob_Test_TestBody_JobTest_VTABLE.0.0.slots as *const rt::Table;
        Mutex::ctor(&raw mut (*this).mutex);
        ConditionVariable::ctor(&raw mut (*this).threads_running);
        (*this).worker_count = 0;
        (*this).max_concurrency = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(
            DefaultJobTest_CancelJob_Test_TestBody_kTooManyTasks,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr =
            &raw const DefaultJobTest_CancelJob_Test_TestBody_JobTest_VTABLE.0.0.slots as *const rt::Table;
        ConditionVariable::dtor(&raw mut (*this).threads_running);
        Mutex::dtor(&raw mut (*this).mutex);
        JobTask::dtor(this as *mut JobTask);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, delegate: *mut JobDelegate) {
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
            (*this).worker_count = (*this).worker_count.wrapping_add(1);
        }
        ConditionVariable::NotifyOne(&raw mut (*this).threads_running);
        while !((**(delegate as *const *const JobDelegate_vtable)).ShouldYield)(delegate) {}
    }

    #[inline]
    pub unsafe fn GetMaxConcurrency(this: *const Self, p1: usize) -> usize {
        __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).max_concurrency.base.base,
            memory_order_relaxed,
        )
    }
}

/// Verify that Join() on a job contributes to max concurrency and waits for all
/// workers to return.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTest_JoinJobContributes_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTest_JoinJobContributes_Test_vtable {
    pub destroy: unsafe fn(*mut DefaultJobTest_JoinJobContributes_Test),
    pub delete: unsafe fn(*mut DefaultJobTest_JoinJobContributes_Test),
    pub SetUp: unsafe fn(*mut DefaultJobTest_JoinJobContributes_Test),
    pub TearDown: unsafe fn(*mut DefaultJobTest_JoinJobContributes_Test),
    pub TestBody: unsafe fn(*mut DefaultJobTest_JoinJobContributes_Test),
    pub Setup: unsafe fn(*mut DefaultJobTest_JoinJobContributes_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DefaultJobTest_JoinJobContributes_Test_VTABLE: rt::Const<(
    rt::VTable<DefaultJobTest_JoinJobContributes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultJobTest_JoinJobContributes_Test_vtable {
        destroy: DefaultJobTest_JoinJobContributes_Test::dtor,
        delete: |p0| unsafe {
            DefaultJobTest_JoinJobContributes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DefaultJobTest_JoinJobContributes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DefaultJobTest_JoinJobContributes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DefaultJobTest_JoinJobContributes_Test_VTABLE.0.0.slots as *const rt::Table;
        // Verify that Join() on a job contributes to max concurrency and waits for all
        // workers to return.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(platform, DefaultPlatform);
        DefaultPlatform::ctor(
            platform,
            DefaultJobTest_JoinJobContributes_Test_TestBody_kMaxTask as i32,
            idle_task_support::kDisabled,
            __Cr_unique_ptr_TracingController_f7ec3::new_157(),
            priority_mode::kDontApply,
        );
        let _platform = rt::guard(platform);
        // This Job notifies |threads_running| once started and blocks on a barrier
        // until kMaxTask + 1 threads reach that point, and then returns.
        let mut job = __Cr_make_unique_JobTest_0_712_8631b();
        let _job = rt::guard(&raw mut job);
        let job_raw = job.get();
        let mut state = __Cr_make_shared_DefaultPlatform_ptr_ref_unique_ptr_JobTest_ref__f6b1d::<
            DefaultJobTest_JoinJobContributes_Test_TestBody_JobTest,
        >(
            platform,
            &raw mut job,
            &mut task_priority::kUserVisible,
            DefaultJobTest_JoinJobContributes_Test_TestBody_kMaxTask_.p(),
        );
        let _state = rt::guard(&raw mut state);
        DefaultJobState::NotifyConcurrencyIncrease(state.op_arrow());
        // The main thread contributing is necessary for |worker_count| to reach
        // kMaxTask + 1 thus, Join() should not hang.
        DefaultJobState::Join(state.op_arrow());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_atomic_usize(
                &raw mut gtest_ar,
                c"0U".as_ptr(),
                c"job_raw->max_concurrency".as_ptr(),
                &0,
                &raw const (*job_raw).max_concurrency,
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
                        c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static DefaultJobTest_JoinJobContributes_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DefaultJobTest_JoinJobContributes_Test_test_info_() {
    *DefaultJobTest_JoinJobContributes_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_6e2b);
            string::ctor_0(t_1.p(), c"DefaultJobTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"JoinJobContributes".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        68,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                    68,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                    68,
                ),
                unique_ptr_6e2b::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<DefaultJobTest_JoinJobContributes_Test>>(
                        TestFactoryImpl::<DefaultJobTest_JoinJobContributes_Test>::internal_new_af41b(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl DefaultJobTest_JoinJobContributes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub const DefaultJobTest_JoinJobContributes_Test_TestBody_kMaxTask: usize = 4;

pub static DefaultJobTest_JoinJobContributes_Test_TestBody_kMaxTask_: rt::Const<usize> =
    rt::Const::new(DefaultJobTest_JoinJobContributes_Test_TestBody_kMaxTask);

/// This Job notifies |threads_running| once started and blocks on a barrier
/// until kMaxTask + 1 threads reach that point, and then returns.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTest_JoinJobContributes_Test_TestBody_JobTest {
    pub base: JobTask,
    pub mutex: Mutex,
    pub threads_running: ConditionVariable,
    pub worker_count: usize,
    pub max_concurrency: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTest_JoinJobContributes_Test_TestBody_JobTest_vtable {
    pub destroy: unsafe fn(*mut DefaultJobTest_JoinJobContributes_Test_TestBody_JobTest),
    pub delete: unsafe fn(*mut DefaultJobTest_JoinJobContributes_Test_TestBody_JobTest),
    pub Run: unsafe fn(*mut DefaultJobTest_JoinJobContributes_Test_TestBody_JobTest, *mut JobDelegate),
    pub GetMaxConcurrency: unsafe fn(*const DefaultJobTest_JoinJobContributes_Test_TestBody_JobTest, usize) -> usize,
}

pub static DefaultJobTest_JoinJobContributes_Test_TestBody_JobTest_VTABLE: rt::Const<(
    rt::VTable<DefaultJobTest_JoinJobContributes_Test_TestBody_JobTest_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultJobTest_JoinJobContributes_Test_TestBody_JobTest_vtable {
        destroy: DefaultJobTest_JoinJobContributes_Test_TestBody_JobTest::dtor,
        delete: |p0| unsafe {
            DefaultJobTest_JoinJobContributes_Test_TestBody_JobTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: DefaultJobTest_JoinJobContributes_Test_TestBody_JobTest::Run,
        GetMaxConcurrency: DefaultJobTest_JoinJobContributes_Test_TestBody_JobTest::GetMaxConcurrency,
    },
},));

impl DefaultJobTest_JoinJobContributes_Test_TestBody_JobTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut JobTask) = JobTask::new();
        (*this).base.vptr =
            &raw const DefaultJobTest_JoinJobContributes_Test_TestBody_JobTest_VTABLE.0.0.slots as *const rt::Table;
        Mutex::ctor(&raw mut (*this).mutex);
        ConditionVariable::ctor(&raw mut (*this).threads_running);
        (*this).worker_count = 0;
        (*this).max_concurrency = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(4 + 1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr =
            &raw const DefaultJobTest_JoinJobContributes_Test_TestBody_JobTest_VTABLE.0.0.slots as *const rt::Table;
        ConditionVariable::dtor(&raw mut (*this).threads_running);
        Mutex::dtor(&raw mut (*this).mutex);
        JobTask::dtor(this as *mut JobTask);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, delegate: *mut JobDelegate) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        (*this).worker_count = (*this).worker_count.wrapping_add(1);
        ConditionVariable::NotifyAll(&raw mut (*this).threads_running);
        while (*this).worker_count < 4 + 1 {
            ConditionVariable::Wait(&raw mut (*this).threads_running, &raw mut (*this).mutex);
        }
        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_dec_c1eef(&raw mut (*this).max_concurrency.base);
    }

    #[inline]
    pub unsafe fn GetMaxConcurrency(this: *const Self, p1: usize) -> usize {
        __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).max_concurrency.base.base,
            memory_order_relaxed,
        )
    }
}

/// Verify that Join() on a job that uses |worker_count| eventually converges
/// and doesn't hang.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTest_WorkerCount_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTest_WorkerCount_Test_vtable {
    pub destroy: unsafe fn(*mut DefaultJobTest_WorkerCount_Test),
    pub delete: unsafe fn(*mut DefaultJobTest_WorkerCount_Test),
    pub SetUp: unsafe fn(*mut DefaultJobTest_WorkerCount_Test),
    pub TearDown: unsafe fn(*mut DefaultJobTest_WorkerCount_Test),
    pub TestBody: unsafe fn(*mut DefaultJobTest_WorkerCount_Test),
    pub Setup: unsafe fn(*mut DefaultJobTest_WorkerCount_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DefaultJobTest_WorkerCount_Test_VTABLE: rt::Const<(rt::VTable<DefaultJobTest_WorkerCount_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DefaultJobTest_WorkerCount_Test_vtable {
            destroy: DefaultJobTest_WorkerCount_Test::dtor,
            delete: |p0| unsafe {
                DefaultJobTest_WorkerCount_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: DefaultJobTest_WorkerCount_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DefaultJobTest_WorkerCount_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DefaultJobTest_WorkerCount_Test_VTABLE.0.0.slots as *const rt::Table;
        // Verify that Join() on a job that uses |worker_count| eventually converges
        // and doesn't hang.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(platform, DefaultPlatform);
        DefaultPlatform::ctor(
            platform,
            DefaultJobTest_WorkerCount_Test_TestBody_kMaxTask as i32,
            idle_task_support::kDisabled,
            __Cr_unique_ptr_TracingController_f7ec3::new_157(),
            priority_mode::kDontApply,
        );
        let _platform = rt::guard(platform);
        // This Job spawns a workers until the first worker task completes.
        let mut job = __Cr_make_unique_JobTest_0_712_7773b();
        let _job = rt::guard(&raw mut job);
        let job_raw = job.get();
        let mut state = __Cr_make_shared_DefaultPlatform_ptr_ref_unique_ptr_JobTest_ref__f6b1d::<
            DefaultJobTest_WorkerCount_Test_TestBody_JobTest,
        >(
            platform,
            &raw mut job,
            &mut task_priority::kUserVisible,
            DefaultJobTest_WorkerCount_Test_TestBody_kMaxTask_.p(),
        );
        let _state = rt::guard(&raw mut state);
        DefaultJobState::NotifyConcurrencyIncrease(state.op_arrow());
        // GetMaxConcurrency() eventually returns 0 thus, Join() should not hang.
        DefaultJobState::Join(state.op_arrow());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_atomic_usize(
                &raw mut gtest_ar,
                c"0U".as_ptr(),
                c"job_raw->max_concurrency".as_ptr(),
                &0,
                &raw const (*job_raw).max_concurrency,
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
                        c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                        140,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static DefaultJobTest_WorkerCount_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DefaultJobTest_WorkerCount_Test_test_info_() {
    *DefaultJobTest_WorkerCount_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b7eb);
        string::ctor_0(t_1.p(), c"DefaultJobTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WorkerCount".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    110,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                110,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                110,
            ),
            unique_ptr_b7eb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DefaultJobTest_WorkerCount_Test>>(TestFactoryImpl::<
                    DefaultJobTest_WorkerCount_Test,
                >::internal_new_daaf3(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DefaultJobTest_WorkerCount_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub const DefaultJobTest_WorkerCount_Test_TestBody_kMaxTask: usize = 4;

pub static DefaultJobTest_WorkerCount_Test_TestBody_kMaxTask_: rt::Const<usize> =
    rt::Const::new(DefaultJobTest_WorkerCount_Test_TestBody_kMaxTask);

/// This Job spawns a workers until the first worker task completes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTest_WorkerCount_Test_TestBody_JobTest {
    pub base: JobTask,
    pub mutex: Mutex,
    pub max_concurrency: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTest_WorkerCount_Test_TestBody_JobTest_vtable {
    pub destroy: unsafe fn(*mut DefaultJobTest_WorkerCount_Test_TestBody_JobTest),
    pub delete: unsafe fn(*mut DefaultJobTest_WorkerCount_Test_TestBody_JobTest),
    pub Run: unsafe fn(*mut DefaultJobTest_WorkerCount_Test_TestBody_JobTest, *mut JobDelegate),
    pub GetMaxConcurrency: unsafe fn(*const DefaultJobTest_WorkerCount_Test_TestBody_JobTest, usize) -> usize,
}

pub static DefaultJobTest_WorkerCount_Test_TestBody_JobTest_VTABLE: rt::Const<(
    rt::VTable<DefaultJobTest_WorkerCount_Test_TestBody_JobTest_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultJobTest_WorkerCount_Test_TestBody_JobTest_vtable {
        destroy: DefaultJobTest_WorkerCount_Test_TestBody_JobTest::dtor,
        delete: |p0| unsafe {
            DefaultJobTest_WorkerCount_Test_TestBody_JobTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: DefaultJobTest_WorkerCount_Test_TestBody_JobTest::Run,
        GetMaxConcurrency: DefaultJobTest_WorkerCount_Test_TestBody_JobTest::GetMaxConcurrency,
    },
},));

impl DefaultJobTest_WorkerCount_Test_TestBody_JobTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut JobTask) = JobTask::new();
        (*this).base.vptr =
            &raw const DefaultJobTest_WorkerCount_Test_TestBody_JobTest_VTABLE.0.0.slots as *const rt::Table;
        Mutex::ctor(&raw mut (*this).mutex);
        (*this).max_concurrency = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(
            DefaultJobTest_WorkerCount_Test_TestBody_kMaxTask,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr =
            &raw const DefaultJobTest_WorkerCount_Test_TestBody_JobTest_VTABLE.0.0.slots as *const rt::Table;
        Mutex::dtor(&raw mut (*this).mutex);
        JobTask::dtor(this as *mut JobTask);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, delegate: *mut JobDelegate) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        if __atomic_base_usize_0::to_usize(&raw const (*this).max_concurrency.base.base) > 0 {
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_dec_c1eef(&raw mut (*this).max_concurrency.base);
        }
    }

    #[inline]
    pub unsafe fn GetMaxConcurrency(this: *const Self, worker_count: usize) -> usize {
        worker_count.wrapping_add(__atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).max_concurrency.base.base,
            memory_order_relaxed,
        ))
    }
}

/// Verify that calling NotifyConcurrencyIncrease() (re-)schedules tasks with the
/// intended concurrency.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTest_JobNotifyConcurrencyIncrease_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTest_JobNotifyConcurrencyIncrease_Test_vtable {
    pub destroy: unsafe fn(*mut DefaultJobTest_JobNotifyConcurrencyIncrease_Test),
    pub delete: unsafe fn(*mut DefaultJobTest_JobNotifyConcurrencyIncrease_Test),
    pub SetUp: unsafe fn(*mut DefaultJobTest_JobNotifyConcurrencyIncrease_Test),
    pub TearDown: unsafe fn(*mut DefaultJobTest_JobNotifyConcurrencyIncrease_Test),
    pub TestBody: unsafe fn(*mut DefaultJobTest_JobNotifyConcurrencyIncrease_Test),
    pub Setup:
        unsafe fn(*mut DefaultJobTest_JobNotifyConcurrencyIncrease_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DefaultJobTest_JobNotifyConcurrencyIncrease_Test_VTABLE: rt::Const<(
    rt::VTable<DefaultJobTest_JobNotifyConcurrencyIncrease_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultJobTest_JobNotifyConcurrencyIncrease_Test_vtable {
        destroy: DefaultJobTest_JobNotifyConcurrencyIncrease_Test::dtor,
        delete: |p0| unsafe {
            DefaultJobTest_JobNotifyConcurrencyIncrease_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DefaultJobTest_JobNotifyConcurrencyIncrease_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DefaultJobTest_JobNotifyConcurrencyIncrease_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const DefaultJobTest_JobNotifyConcurrencyIncrease_Test_VTABLE.0.0.slots as *const rt::Table;
        // Verify that calling NotifyConcurrencyIncrease() (re-)schedules tasks with the
        // intended concurrency.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(platform, DefaultPlatform);
        DefaultPlatform::ctor(
            platform,
            DefaultJobTest_JobNotifyConcurrencyIncrease_Test_TestBody_kMaxTask as i32,
            idle_task_support::kDisabled,
            __Cr_unique_ptr_TracingController_f7ec3::new_157(),
            priority_mode::kDontApply,
        );
        let _platform = rt::guard(platform);
        // This Job notifies |threads_running| once started and blocks on a barrier
        // until kMaxTask threads reach that point, and then returns.
        let mut job = __Cr_make_unique_JobTest_0_712_9692b();
        let _job = rt::guard(&raw mut job);
        let job_raw = job.get();
        let mut state = __Cr_make_shared_DefaultPlatform_ptr_ref_unique_ptr_JobTest_ref__f6b1d::<
            DefaultJobTest_JobNotifyConcurrencyIncrease_Test_TestBody_JobTest,
        >(
            platform,
            &raw mut job,
            &mut task_priority::kUserVisible,
            DefaultJobTest_JobNotifyConcurrencyIncrease_Test_TestBody_kMaxTask_.p(),
        );
        let _state = rt::guard(&raw mut state);
        DefaultJobState::NotifyConcurrencyIncrease(state.op_arrow());
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*job_raw).mutex));
            while (*job_raw).worker_count < 4 / 2 {
                ConditionVariable::Wait(&raw mut (*job_raw).threads_running, &raw mut (*job_raw).mutex);
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"kMaxTask / 2".as_ptr(),
                    c"job_raw->worker_count".as_ptr(),
                    &(4 / 2),
                    &raw const (*job_raw).worker_count,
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
                            c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                            186,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::op_assign(
                &raw mut (*job_raw).max_concurrency,
                DefaultJobTest_JobNotifyConcurrencyIncrease_Test_TestBody_kMaxTask,
            );
        }
        DefaultJobState::NotifyConcurrencyIncrease(state.op_arrow());
        // Workers should reach |continue_flag| and eventually return thus, Join()
        // should not hang.
        DefaultJobState::Join(state.op_arrow());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_atomic_usize(
                &raw mut gtest_ar,
                c"0U".as_ptr(),
                c"job_raw->max_concurrency".as_ptr(),
                &0,
                &raw const (*job_raw).max_concurrency,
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
                        c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                        194,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static DefaultJobTest_JobNotifyConcurrencyIncrease_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DefaultJobTest_JobNotifyConcurrencyIncrease_Test_test_info_() {
    *DefaultJobTest_JobNotifyConcurrencyIncrease_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_33c1_333c1);
        string::ctor_0(t_1.p(), c"DefaultJobTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JobNotifyConcurrencyIncrease".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    145,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                145,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                145,
            ),
            __Cr_unique_ptr_33c1_333c1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DefaultJobTest_JobNotifyConcurrencyIncrease_Test>>(
                    TestFactoryImpl::<DefaultJobTest_JobNotifyConcurrencyIncrease_Test>::internal_new_3f313(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DefaultJobTest_JobNotifyConcurrencyIncrease_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub const DefaultJobTest_JobNotifyConcurrencyIncrease_Test_TestBody_kMaxTask: usize = 4;

pub static DefaultJobTest_JobNotifyConcurrencyIncrease_Test_TestBody_kMaxTask_: rt::Const<usize> =
    rt::Const::new(DefaultJobTest_JobNotifyConcurrencyIncrease_Test_TestBody_kMaxTask);

/// This Job notifies |threads_running| once started and blocks on a barrier
/// until kMaxTask threads reach that point, and then returns.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTest_JobNotifyConcurrencyIncrease_Test_TestBody_JobTest {
    pub base: JobTask,
    pub mutex: Mutex,
    pub threads_running: ConditionVariable,
    pub continue_flag: bool,
    pub worker_count: usize,
    pub max_concurrency: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTest_JobNotifyConcurrencyIncrease_Test_TestBody_JobTest_vtable {
    pub destroy: unsafe fn(*mut DefaultJobTest_JobNotifyConcurrencyIncrease_Test_TestBody_JobTest),
    pub delete: unsafe fn(*mut DefaultJobTest_JobNotifyConcurrencyIncrease_Test_TestBody_JobTest),
    pub Run: unsafe fn(*mut DefaultJobTest_JobNotifyConcurrencyIncrease_Test_TestBody_JobTest, *mut JobDelegate),
    pub GetMaxConcurrency:
        unsafe fn(*const DefaultJobTest_JobNotifyConcurrencyIncrease_Test_TestBody_JobTest, usize) -> usize,
}

pub static DefaultJobTest_JobNotifyConcurrencyIncrease_Test_TestBody_JobTest_VTABLE: rt::Const<(
    rt::VTable<DefaultJobTest_JobNotifyConcurrencyIncrease_Test_TestBody_JobTest_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultJobTest_JobNotifyConcurrencyIncrease_Test_TestBody_JobTest_vtable {
        destroy: DefaultJobTest_JobNotifyConcurrencyIncrease_Test_TestBody_JobTest::dtor,
        delete: |p0| unsafe {
            DefaultJobTest_JobNotifyConcurrencyIncrease_Test_TestBody_JobTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: DefaultJobTest_JobNotifyConcurrencyIncrease_Test_TestBody_JobTest::Run,
        GetMaxConcurrency: DefaultJobTest_JobNotifyConcurrencyIncrease_Test_TestBody_JobTest::GetMaxConcurrency,
    },
},));

impl DefaultJobTest_JobNotifyConcurrencyIncrease_Test_TestBody_JobTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut JobTask) = JobTask::new();
        (*this).base.vptr =
            &raw const DefaultJobTest_JobNotifyConcurrencyIncrease_Test_TestBody_JobTest_VTABLE.0.0.slots
                as *const rt::Table;
        Mutex::ctor(&raw mut (*this).mutex);
        ConditionVariable::ctor(&raw mut (*this).threads_running);
        (*this).continue_flag = false;
        (*this).worker_count = 0;
        (*this).max_concurrency = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(4 / 2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr =
            &raw const DefaultJobTest_JobNotifyConcurrencyIncrease_Test_TestBody_JobTest_VTABLE.0.0.slots
                as *const rt::Table;
        ConditionVariable::dtor(&raw mut (*this).threads_running);
        Mutex::dtor(&raw mut (*this).mutex);
        JobTask::dtor(this as *mut JobTask);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, delegate: *mut JobDelegate) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        (*this).worker_count = (*this).worker_count.wrapping_add(1);
        ConditionVariable::NotifyAll(&raw mut (*this).threads_running);
        // Wait synchronously until |kMaxTask| workers reach this point.
        while (*this).worker_count < DefaultJobTest_JobNotifyConcurrencyIncrease_Test_TestBody_kMaxTask {
            ConditionVariable::Wait(&raw mut (*this).threads_running, &raw mut (*this).mutex);
        }
        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_dec_c1eef(&raw mut (*this).max_concurrency.base);
    }

    #[inline]
    pub unsafe fn GetMaxConcurrency(this: *const Self, p1: usize) -> usize {
        __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).max_concurrency.base.base,
            memory_order_relaxed,
        )
    }
}

/// Verify that Join() doesn't contribute if the Job is already finished.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTest_FinishBeforeJoin_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTest_FinishBeforeJoin_Test_vtable {
    pub destroy: unsafe fn(*mut DefaultJobTest_FinishBeforeJoin_Test),
    pub delete: unsafe fn(*mut DefaultJobTest_FinishBeforeJoin_Test),
    pub SetUp: unsafe fn(*mut DefaultJobTest_FinishBeforeJoin_Test),
    pub TearDown: unsafe fn(*mut DefaultJobTest_FinishBeforeJoin_Test),
    pub TestBody: unsafe fn(*mut DefaultJobTest_FinishBeforeJoin_Test),
    pub Setup: unsafe fn(*mut DefaultJobTest_FinishBeforeJoin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DefaultJobTest_FinishBeforeJoin_Test_VTABLE: rt::Const<(
    rt::VTable<DefaultJobTest_FinishBeforeJoin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultJobTest_FinishBeforeJoin_Test_vtable {
        destroy: DefaultJobTest_FinishBeforeJoin_Test::dtor,
        delete: |p0| unsafe {
            DefaultJobTest_FinishBeforeJoin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DefaultJobTest_FinishBeforeJoin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DefaultJobTest_FinishBeforeJoin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DefaultJobTest_FinishBeforeJoin_Test_VTABLE.0.0.slots as *const rt::Table;
        // Verify that Join() doesn't contribute if the Job is already finished.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(platform, DefaultPlatform);
        DefaultPlatform::ctor(
            platform,
            DefaultJobTest_FinishBeforeJoin_Test_TestBody_kMaxTask as i32,
            idle_task_support::kDisabled,
            __Cr_unique_ptr_TracingController_f7ec3::new_157(),
            priority_mode::kDontApply,
        );
        let _platform = rt::guard(platform);
        // This Job notifies |threads_running| once started and returns.
        let mut job = __Cr_make_unique_JobTest_0_712_dd85d();
        let _job = rt::guard(&raw mut job);
        let job_raw = job.get();
        let mut state = __Cr_make_shared_DefaultPlatform_ptr_ref_unique_ptr_JobTest_ref__f6b1d::<
            DefaultJobTest_FinishBeforeJoin_Test_TestBody_JobTest,
        >(
            platform,
            &raw mut job,
            &mut task_priority::kUserVisible,
            DefaultJobTest_FinishBeforeJoin_Test_TestBody_kMaxTask_.p(),
        );
        let _state = rt::guard(&raw mut state);
        DefaultJobState::NotifyConcurrencyIncrease(state.op_arrow());
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*job_raw).mutex));
            while (*job_raw).worker_count < 4 * 5 {
                ConditionVariable::Wait(&raw mut (*job_raw).worker_ran, &raw mut (*job_raw).mutex);
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"kMaxTask * 5".as_ptr(),
                    c"job_raw->worker_count".as_ptr(),
                    &(4 * 5),
                    &raw const (*job_raw).worker_count,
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
                            c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                            238,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
        DefaultJobState::Join(state.op_arrow());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_atomic_usize(
                &raw mut gtest_ar,
                c"0U".as_ptr(),
                c"job_raw->max_concurrency".as_ptr(),
                &0,
                &raw const (*job_raw).max_concurrency,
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
                        c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                        242,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static DefaultJobTest_FinishBeforeJoin_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DefaultJobTest_FinishBeforeJoin_Test_test_info_() {
    *DefaultJobTest_FinishBeforeJoin_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f27c);
        string::ctor_0(t_1.p(), c"DefaultJobTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FinishBeforeJoin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    198,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                198,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                198,
            ),
            unique_ptr_f27c::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<DefaultJobTest_FinishBeforeJoin_Test>>(TestFactoryImpl::<
                        DefaultJobTest_FinishBeforeJoin_Test,
                    >::internal_new_dbc4e(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DefaultJobTest_FinishBeforeJoin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub const DefaultJobTest_FinishBeforeJoin_Test_TestBody_kMaxTask: usize = 4;

pub static DefaultJobTest_FinishBeforeJoin_Test_TestBody_kMaxTask_: rt::Const<usize> =
    rt::Const::new(DefaultJobTest_FinishBeforeJoin_Test_TestBody_kMaxTask);

/// This Job notifies |threads_running| once started and returns.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTest_FinishBeforeJoin_Test_TestBody_JobTest {
    pub base: JobTask,
    pub main_thread_id: i32,
    pub mutex: Mutex,
    pub worker_ran: ConditionVariable,
    pub worker_count: usize,
    pub max_concurrency: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTest_FinishBeforeJoin_Test_TestBody_JobTest_vtable {
    pub destroy: unsafe fn(*mut DefaultJobTest_FinishBeforeJoin_Test_TestBody_JobTest),
    pub delete: unsafe fn(*mut DefaultJobTest_FinishBeforeJoin_Test_TestBody_JobTest),
    pub Run: unsafe fn(*mut DefaultJobTest_FinishBeforeJoin_Test_TestBody_JobTest, *mut JobDelegate),
    pub GetMaxConcurrency: unsafe fn(*const DefaultJobTest_FinishBeforeJoin_Test_TestBody_JobTest, usize) -> usize,
}

pub static DefaultJobTest_FinishBeforeJoin_Test_TestBody_JobTest_VTABLE: rt::Const<(
    rt::VTable<DefaultJobTest_FinishBeforeJoin_Test_TestBody_JobTest_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultJobTest_FinishBeforeJoin_Test_TestBody_JobTest_vtable {
        destroy: DefaultJobTest_FinishBeforeJoin_Test_TestBody_JobTest::dtor,
        delete: |p0| unsafe {
            DefaultJobTest_FinishBeforeJoin_Test_TestBody_JobTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: DefaultJobTest_FinishBeforeJoin_Test_TestBody_JobTest::Run,
        GetMaxConcurrency: DefaultJobTest_FinishBeforeJoin_Test_TestBody_JobTest::GetMaxConcurrency,
    },
},));

impl DefaultJobTest_FinishBeforeJoin_Test_TestBody_JobTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut JobTask) = JobTask::new();
        (*this).base.vptr =
            &raw const DefaultJobTest_FinishBeforeJoin_Test_TestBody_JobTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).main_thread_id = OS::GetCurrentThreadId();
        Mutex::ctor(&raw mut (*this).mutex);
        ConditionVariable::ctor(&raw mut (*this).worker_ran);
        (*this).worker_count = 0;
        (*this).max_concurrency = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(4 * 5);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr =
            &raw const DefaultJobTest_FinishBeforeJoin_Test_TestBody_JobTest_VTABLE.0.0.slots as *const rt::Table;
        ConditionVariable::dtor(&raw mut (*this).worker_ran);
        Mutex::dtor(&raw mut (*this).mutex);
        JobTask::dtor(this as *mut JobTask);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, delegate: *mut JobDelegate) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        (*this).worker_count = (*this).worker_count.wrapping_add(1);
        // Assert that main thread doesn't contribute in this test.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_i32_i32(
                &raw mut gtest_ar,
                c"main_thread_id".as_ptr(),
                c"base::OS::GetCurrentThreadId()".as_ptr(),
                &raw const (*this).main_thread_id,
                &OS::GetCurrentThreadId(),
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
                        c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                        211,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        ConditionVariable::NotifyAll(&raw mut (*this).worker_ran);
        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_dec_c1eef(&raw mut (*this).max_concurrency.base);
    }

    #[inline]
    pub unsafe fn GetMaxConcurrency(this: *const Self, p1: usize) -> usize {
        __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).max_concurrency.base.base,
            memory_order_relaxed,
        )
    }
}

/// Verify that destroying a DefaultJobHandle triggers a DCHECK if neither Join()
/// or Cancel() was called.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTest_LeakHandle_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTest_LeakHandle_Test_vtable {
    pub destroy: unsafe fn(*mut DefaultJobTest_LeakHandle_Test),
    pub delete: unsafe fn(*mut DefaultJobTest_LeakHandle_Test),
    pub SetUp: unsafe fn(*mut DefaultJobTest_LeakHandle_Test),
    pub TearDown: unsafe fn(*mut DefaultJobTest_LeakHandle_Test),
    pub TestBody: unsafe fn(*mut DefaultJobTest_LeakHandle_Test),
    pub Setup: unsafe fn(*mut DefaultJobTest_LeakHandle_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DefaultJobTest_LeakHandle_Test_VTABLE: rt::Const<(rt::VTable<DefaultJobTest_LeakHandle_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DefaultJobTest_LeakHandle_Test_vtable {
            destroy: DefaultJobTest_LeakHandle_Test::dtor,
            delete: |p0| unsafe {
                DefaultJobTest_LeakHandle_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: DefaultJobTest_LeakHandle_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DefaultJobTest_LeakHandle_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DefaultJobTest_LeakHandle_Test_VTABLE.0.0.slots as *const rt::Table;
        // Verify that destroying a DefaultJobHandle triggers a DCHECK if neither Join()
        // or Cancel() was called.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(platform, DefaultPlatform);
        DefaultPlatform::ctor(
            platform,
            0,
            idle_task_support::kDisabled,
            __Cr_unique_ptr_TracingController_f7ec3::new_157(),
            priority_mode::kDontApply,
        );
        let _platform = rt::guard(platform);
        let mut job = make_unique_T_712::<DefaultJobTest_LeakHandle_Test_TestBody_JobTest>(
            DefaultJobTest_LeakHandle_Test_TestBody_JobTest::new(),
        );
        let _job = rt::guard(&raw mut job);
        let mut state = __Cr_make_shared_DefaultPlatform_ptr_ref_unique_ptr_JobTest_ref__587c3::<
            DefaultJobTest_LeakHandle_Test_TestBody_JobTest,
        >(platform, &raw mut job, &mut task_priority::kUserVisible, &mut 1);
        let _state = rt::guard(&raw mut state);
        let mut handle = make_unique_DefaultJobHandle_09ce(&raw mut state);
        let _handle = rt::guard(&raw mut handle);
        let this_1 = handle.op_arrow();
        DefaultJobHandle::Join(this_1);
    }
}

pub static DefaultJobTest_LeakHandle_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DefaultJobTest_LeakHandle_Test_test_info_() {
    *DefaultJobTest_LeakHandle_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2061);
        string::ctor_0(t_1.p(), c"DefaultJobTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LeakHandle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    247,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                247,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                247,
            ),
            unique_ptr_2061::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DefaultJobTest_LeakHandle_Test>>(TestFactoryImpl::<
                    DefaultJobTest_LeakHandle_Test,
                >::internal_new_5d6d9(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DefaultJobTest_LeakHandle_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTest_LeakHandle_Test_TestBody_JobTest {
    pub base: JobTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTest_LeakHandle_Test_TestBody_JobTest_vtable {
    pub destroy: unsafe fn(*mut DefaultJobTest_LeakHandle_Test_TestBody_JobTest),
    pub delete: unsafe fn(*mut DefaultJobTest_LeakHandle_Test_TestBody_JobTest),
    pub Run: unsafe fn(*mut DefaultJobTest_LeakHandle_Test_TestBody_JobTest, *mut JobDelegate),
    pub GetMaxConcurrency: unsafe fn(*const DefaultJobTest_LeakHandle_Test_TestBody_JobTest, usize) -> usize,
}

pub static DefaultJobTest_LeakHandle_Test_TestBody_JobTest_VTABLE: rt::Const<(
    rt::VTable<DefaultJobTest_LeakHandle_Test_TestBody_JobTest_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultJobTest_LeakHandle_Test_TestBody_JobTest_vtable {
        destroy: DefaultJobTest_LeakHandle_Test_TestBody_JobTest::dtor,
        delete: |p0| unsafe {
            DefaultJobTest_LeakHandle_Test_TestBody_JobTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: DefaultJobTest_LeakHandle_Test_TestBody_JobTest::Run,
        GetMaxConcurrency: DefaultJobTest_LeakHandle_Test_TestBody_JobTest::GetMaxConcurrency,
    },
},));

impl DefaultJobTest_LeakHandle_Test_TestBody_JobTest {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: JobTask::new() };
        this.base.vptr =
            &raw const DefaultJobTest_LeakHandle_Test_TestBody_JobTest_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JobTask::dtor(this as *mut JobTask); }

    #[inline]
    pub unsafe fn Run(this: *mut Self, delegate: *mut JobDelegate) {}

    #[inline]
    pub unsafe fn GetMaxConcurrency(this: *const Self, p1: usize) -> usize { 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTest_AcquireTaskId_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTest_AcquireTaskId_Test_vtable {
    pub destroy: unsafe fn(*mut DefaultJobTest_AcquireTaskId_Test),
    pub delete: unsafe fn(*mut DefaultJobTest_AcquireTaskId_Test),
    pub SetUp: unsafe fn(*mut DefaultJobTest_AcquireTaskId_Test),
    pub TearDown: unsafe fn(*mut DefaultJobTest_AcquireTaskId_Test),
    pub TestBody: unsafe fn(*mut DefaultJobTest_AcquireTaskId_Test),
    pub Setup: unsafe fn(*mut DefaultJobTest_AcquireTaskId_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DefaultJobTest_AcquireTaskId_Test_VTABLE: rt::Const<
    (rt::VTable<DefaultJobTest_AcquireTaskId_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultJobTest_AcquireTaskId_Test_vtable {
        destroy: DefaultJobTest_AcquireTaskId_Test::dtor,
        delete: |p0| unsafe {
            DefaultJobTest_AcquireTaskId_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DefaultJobTest_AcquireTaskId_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DefaultJobTest_AcquireTaskId_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DefaultJobTest_AcquireTaskId_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(platform, DefaultPlatform);
        DefaultPlatform::ctor(
            platform,
            0,
            idle_task_support::kDisabled,
            __Cr_unique_ptr_TracingController_f7ec3::new_157(),
            priority_mode::kDontApply,
        );
        let _platform = rt::guard(platform);
        let mut job = make_unique_T_712::<DefaultJobTest_AcquireTaskId_Test_TestBody_JobTest>(
            DefaultJobTest_AcquireTaskId_Test_TestBody_JobTest::new(),
        );
        let _job = rt::guard(&raw mut job);
        let mut state = __Cr_make_shared_DefaultPlatform_ptr_ref_unique_ptr_JobTest_ref__587c3::<
            DefaultJobTest_AcquireTaskId_Test_TestBody_JobTest,
        >(platform, &raw mut job, &mut task_priority::kUserVisible, &mut 1);
        let _state = rt::guard(&raw mut state);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u8(
                &raw mut gtest_ar,
                c"0U".as_ptr(),
                c"state->AcquireTaskId()".as_ptr(),
                &0,
                &DefaultJobState::AcquireTaskId(state.op_arrow()),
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
                        c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                        287,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u8(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"state->AcquireTaskId()".as_ptr(),
                &1,
                &DefaultJobState::AcquireTaskId(state.op_arrow()),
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
                        c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                        288,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u8(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"state->AcquireTaskId()".as_ptr(),
                &2,
                &DefaultJobState::AcquireTaskId(state.op_arrow()),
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
                        c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                        289,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u8(
                &raw mut gtest_ar,
                c"3U".as_ptr(),
                c"state->AcquireTaskId()".as_ptr(),
                &3,
                &DefaultJobState::AcquireTaskId(state.op_arrow()),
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
                        c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                        290,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u8(
                &raw mut gtest_ar,
                c"4U".as_ptr(),
                c"state->AcquireTaskId()".as_ptr(),
                &4,
                &DefaultJobState::AcquireTaskId(state.op_arrow()),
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
                        c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                        291,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        DefaultJobState::ReleaseTaskId(state.op_arrow(), 1);
        DefaultJobState::ReleaseTaskId(state.op_arrow(), 3);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u8(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"state->AcquireTaskId()".as_ptr(),
                &1,
                &DefaultJobState::AcquireTaskId(state.op_arrow()),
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
                        c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                        294,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u8(
                &raw mut gtest_ar,
                c"3U".as_ptr(),
                c"state->AcquireTaskId()".as_ptr(),
                &3,
                &DefaultJobState::AcquireTaskId(state.op_arrow()),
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
                        c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                        295,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u8(
                &raw mut gtest_ar,
                c"5U".as_ptr(),
                c"state->AcquireTaskId()".as_ptr(),
                &5,
                &DefaultJobState::AcquireTaskId(state.op_arrow()),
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
                        c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                        296,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
    }
}

pub static DefaultJobTest_AcquireTaskId_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DefaultJobTest_AcquireTaskId_Test_test_info_() {
    *DefaultJobTest_AcquireTaskId_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6f06_86f06);
        string::ctor_0(t_1.p(), c"DefaultJobTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AcquireTaskId".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    270,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                270,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libplatform/default-job-unittest.cc".as_ptr(),
                270,
            ),
            __Cr_unique_ptr_6f06_86f06::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DefaultJobTest_AcquireTaskId_Test>>(TestFactoryImpl::<
                    DefaultJobTest_AcquireTaskId_Test,
                >::internal_new_32b56(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DefaultJobTest_AcquireTaskId_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTest_AcquireTaskId_Test_TestBody_JobTest {
    pub base: JobTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobTest_AcquireTaskId_Test_TestBody_JobTest_vtable {
    pub destroy: unsafe fn(*mut DefaultJobTest_AcquireTaskId_Test_TestBody_JobTest),
    pub delete: unsafe fn(*mut DefaultJobTest_AcquireTaskId_Test_TestBody_JobTest),
    pub Run: unsafe fn(*mut DefaultJobTest_AcquireTaskId_Test_TestBody_JobTest, *mut JobDelegate),
    pub GetMaxConcurrency: unsafe fn(*const DefaultJobTest_AcquireTaskId_Test_TestBody_JobTest, usize) -> usize,
}

pub static DefaultJobTest_AcquireTaskId_Test_TestBody_JobTest_VTABLE: rt::Const<(
    rt::VTable<DefaultJobTest_AcquireTaskId_Test_TestBody_JobTest_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultJobTest_AcquireTaskId_Test_TestBody_JobTest_vtable {
        destroy: DefaultJobTest_AcquireTaskId_Test_TestBody_JobTest::dtor,
        delete: |p0| unsafe {
            DefaultJobTest_AcquireTaskId_Test_TestBody_JobTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: DefaultJobTest_AcquireTaskId_Test_TestBody_JobTest::Run,
        GetMaxConcurrency: DefaultJobTest_AcquireTaskId_Test_TestBody_JobTest::GetMaxConcurrency,
    },
},));

impl DefaultJobTest_AcquireTaskId_Test_TestBody_JobTest {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: JobTask::new() };
        this.base.vptr =
            &raw const DefaultJobTest_AcquireTaskId_Test_TestBody_JobTest_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JobTask::dtor(this as *mut JobTask); }

    #[inline]
    pub unsafe fn Run(this: *mut Self, delegate: *mut JobDelegate) {}

    #[inline]
    pub unsafe fn GetMaxConcurrency(this: *const Self, p1: usize) -> usize { 0 }
}
