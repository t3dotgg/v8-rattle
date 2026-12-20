// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc

use crate::include::v8_platform::{Task, TaskRunner};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{
    __Cr___atomic_base_65f19, __Cr___atomic_base_b8bb1, __Cr_atomic_93441, __atomic_base_f64_0, atomic_i32,
};
use crate::lib::__atomic::memory_order::memory_order_seq_cst;
use crate::lib::__functional::function::__Cr_function_fn_d0930;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_9293_89293, __Cr_unique_ptr_Task_abff1, make_unique_T_712, unique_ptr_1b34, unique_ptr_284e,
    unique_ptr_5324, unique_ptr_6f70, unique_ptr_ba70,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_i32;
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::thread_priority;
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::{TimeConstants, TimeDelta, TimeTicks};
use crate::src::libplatform::default_worker_threads_task_runner::DefaultWorkerThreadsTaskRunner;
use crate::test_::unittests::copies::lib::__algorithm::count::count___wrap_iter_i32_ptr_i32;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_TestTask_Lambda_0_Lambda_ref_712_006a1, __Cr_make_unique_TestTask_Lambda_0_Lambda_ref_712_0b554,
    __Cr_make_unique_TestTask_Lambda_0_Lambda_ref_712_105be, __Cr_make_unique_TestTask_Lambda_0_Lambda_ref_712_1c79f,
    __Cr_make_unique_TestTask_Lambda_0_Lambda_ref_712_26c93, __Cr_make_unique_TestTask_Lambda_0_Lambda_ref_712_370ab,
    __Cr_make_unique_TestTask_Lambda_0_Lambda_ref_712_53ab2, __Cr_make_unique_TestTask_Lambda_0_Lambda_ref_712_54444,
    __Cr_make_unique_TestTask_Lambda_0_Lambda_ref_712_5d5d7, __Cr_make_unique_TestTask_Lambda_0_Lambda_ref_712_697b3,
    __Cr_make_unique_TestTask_Lambda_0_Lambda_ref_712_70598, __Cr_make_unique_TestTask_Lambda_0_Lambda_ref_712_77463,
    __Cr_make_unique_TestTask_Lambda_0_Lambda_ref_712_789f7, __Cr_make_unique_TestTask_Lambda_0_Lambda_ref_712_8e11a,
    __Cr_make_unique_TestTask_Lambda_0_Lambda_ref_712_9b213, __Cr_make_unique_TestTask_Lambda_0_Lambda_ref_712_9dac3,
    __Cr_make_unique_TestTask_Lambda_0_Lambda_ref_712_cccb8, __Cr_make_unique_TestTask_Lambda_0_Lambda_ref_712_ea3ff,
};
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_1d23a, __Cr_source_location___impl_value_309ce,
    __Cr_source_location___impl_value_493dc, __Cr_source_location___impl_value_5d897,
    __Cr_source_location___impl_value_60063, __Cr_source_location___impl_value_60d2c,
    __Cr_source_location___impl_value_67927, __Cr_source_location___impl_value_6e942,
    __Cr_source_location___impl_value_94b95, __Cr_source_location___impl_value_98083,
    __Cr_source_location___impl_value_99455, __Cr_source_location___impl_value_a3c6d,
    __Cr_source_location___impl_value_aa68f, __Cr_source_location___impl_value_aeeca,
    __Cr_source_location___impl_value_bf5b8, __Cr_source_location___impl_value_c0ff5,
    __Cr_source_location___impl_value_c7e2b, __Cr_source_location___impl_value_ec0fd,
};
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
pub struct TestTask {
    pub base: Task,
    pub f_: __Cr_function_fn_d0930,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestTask_vtable {
    pub destroy: unsafe fn(*mut TestTask),
    pub delete: unsafe fn(*mut TestTask),
    pub Run: unsafe fn(*mut TestTask),
}

pub static TestTask_VTABLE: rt::Const<(rt::VTable<TestTask_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestTask_vtable {
        destroy: TestTask::dtor,
        delete: |p0| unsafe {
            TestTask::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: TestTask::Run,
    },
},));

impl TestTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const TestTask_VTABLE.0.0.slots as *const rt::Table;
        __Cr_function_fn_d0930::dtor(&raw mut (*this).f_);
        Task::dtor(this as *mut Task);
    }

    #[inline]
    pub unsafe fn new(f: *mut __Cr_function_fn_d0930) -> Self {
        let mut this = Self { base: Task::new(), f_: __Cr_function_fn_d0930::__Cr_new_function_fn_ref_12d81(f) };
        this.base.vptr = &raw const TestTask_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) { __Cr_function_fn_d0930::call(&raw const (*this).f_); }
}

pub unsafe fn RealTime() -> f64 {
    TimeTicks::Now().base.ToInternalValue() as f64 / TimeConstants::kMicrosecondsPerSecond as f64
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test_vtable {
    pub destroy: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test),
    pub delete: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test),
    pub SetUp: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test),
    pub TearDown: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test),
    pub TestBody: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test),
    pub Setup: unsafe fn(
        *mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test_VTABLE: rt::Const<(
    rt::VTable<DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test_vtable {
        destroy: DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test::dtor,
        delete: |p0| unsafe {
            DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(runner, DefaultWorkerThreadsTaskRunner);
        DefaultWorkerThreadsTaskRunner::ctor(runner, 1, Some(RealTime), thread_priority::kDefault);
        let _runner = rt::guard(runner);
        let mut order = vector_i32::new();
        let _order = rt::guard(&raw mut order);
        rt::local!(semaphore, Semaphore);
        Semaphore::ctor(semaphore, 0);
        let _semaphore = rt::guard(semaphore);
        let mut task1 = __Cr_make_unique_TestTask_Lambda_0_Lambda_ref_712_cccb8(
            &mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test_TestBody_Lambda_41 { order: &raw mut order },
        );
        let _task1 = rt::guard(&raw mut task1);
        let mut task2 = __Cr_make_unique_TestTask_Lambda_0_Lambda_ref_712_105be(
            &mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test_TestBody_Lambda_43 { order: &raw mut order },
        );
        let _task2 = rt::guard(&raw mut task2);
        let mut task3 = __Cr_make_unique_TestTask_Lambda_0_Lambda_ref_712_5d5d7(
            &mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test_TestBody_Lambda_44 {
                order: &raw mut order,
                semaphore,
            },
        );
        let _task3 = rt::guard(&raw mut task3);
        TaskRunner::PostTask(
            runner as *mut TaskRunner,
            __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<TestTask>(&raw mut task1),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_aeeca.p() }),
        );
        TaskRunner::PostTask(
            runner as *mut TaskRunner,
            __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<TestTask>(&raw mut task2),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bf5b8.p() }),
        );
        TaskRunner::PostTask(
            runner as *mut TaskRunner,
            __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<TestTask>(&raw mut task3),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a3c6d.p() }),
        );
        Semaphore::Wait(semaphore);
        DefaultWorkerThreadsTaskRunner::Terminate(runner);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"3UL".as_ptr(),
                c"order.size()".as_ptr(),
                &3,
                &vector_i32::size(&raw const order),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"order[0]".as_ptr(),
                &1,
                vector_i32::op_index(&raw mut order, 0),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"order[1]".as_ptr(),
                &2,
                vector_i32::op_index(&raw mut order, 1),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"order[2]".as_ptr(),
                &3,
                vector_i32::op_index(&raw mut order, 2),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
                return;
            }
        }
    }
}

pub static DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test_test_info_() {
    *DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1b34);
        <basic_string<i8>>::ctor_0(
            t_1.p(),
            c"DefaultWorkerThreadsTaskRunnerUnittest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PostTaskOrder".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    34,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                34,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                34,
            ),
            unique_ptr_1b34::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test>,
                >(TestFactoryImpl::<
                    DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test,
                >::internal_new_40420());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test_TestBody_Lambda_41 {
    pub order: *mut vector_i32,
}

impl DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test_TestBody_Lambda_41 {
    #[inline]
    pub unsafe fn call(this: *const Self) { vector_i32::__Cr_push_back_T_780bf((*this).order, 1); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test_TestBody_Lambda_43 {
    pub order: *mut vector_i32,
}

impl DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test_TestBody_Lambda_43 {
    #[inline]
    pub unsafe fn call(this: *const Self) { vector_i32::__Cr_push_back_T_780bf((*this).order, 2); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test_TestBody_Lambda_44 {
    pub order: *mut vector_i32,
    pub semaphore: *mut Semaphore,
}

impl DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test_TestBody_Lambda_44 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_i32::__Cr_push_back_T_780bf((*this).order, 3);
        Semaphore::Signal((*this).semaphore);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_vtable {
    pub destroy: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test),
    pub delete: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test),
    pub SetUp: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test),
    pub TearDown: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test),
    pub TestBody: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test),
    pub Setup: unsafe fn(
        *mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_VTABLE: rt::Const<(
    rt::VTable<DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_vtable {
        destroy: DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test::dtor,
        delete: |p0| unsafe {
            DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(runner, DefaultWorkerThreadsTaskRunner);
        DefaultWorkerThreadsTaskRunner::ctor(runner, 4, Some(RealTime), thread_priority::kDefault);
        let _runner = rt::guard(runner);
        rt::local!(vector_lock, Mutex);
        Mutex::ctor(vector_lock);
        let _vector_lock = rt::guard(vector_lock);
        let mut order = vector_i32::new();
        let _order = rt::guard(&raw mut order);
        let mut count = atomic_i32::__Cr_new_T_c444d(0);
        let mut task1 = __Cr_make_unique_TestTask_Lambda_0_Lambda_ref_712_77463(
            &mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_69 {
                vector_lock,
                order: &raw mut order,
                count: &raw mut count,
            },
        );
        let _task1 = rt::guard(&raw mut task1);
        let mut task2 = __Cr_make_unique_TestTask_Lambda_0_Lambda_ref_712_0b554(
            &mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_74 {
                vector_lock,
                order: &raw mut order,
                count: &raw mut count,
            },
        );
        let _task2 = rt::guard(&raw mut task2);
        let mut task3 = __Cr_make_unique_TestTask_Lambda_0_Lambda_ref_712_26c93(
            &mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_79 {
                vector_lock,
                order: &raw mut order,
                count: &raw mut count,
            },
        );
        let _task3 = rt::guard(&raw mut task3);
        let mut task4 = __Cr_make_unique_TestTask_Lambda_0_Lambda_ref_712_697b3(
            &mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_84 {
                vector_lock,
                order: &raw mut order,
                count: &raw mut count,
            },
        );
        let _task4 = rt::guard(&raw mut task4);
        let mut task5 = __Cr_make_unique_TestTask_Lambda_0_Lambda_ref_712_006a1(
            &mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_89 {
                vector_lock,
                order: &raw mut order,
                count: &raw mut count,
            },
        );
        let _task5 = rt::guard(&raw mut task5);
        TaskRunner::PostTask(
            runner as *mut TaskRunner,
            __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<TestTask>(&raw mut task1),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_94b95.p() }),
        );
        TaskRunner::PostTask(
            runner as *mut TaskRunner,
            __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<TestTask>(&raw mut task2),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c0ff5.p() }),
        );
        TaskRunner::PostTask(
            runner as *mut TaskRunner,
            __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<TestTask>(&raw mut task3),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_67927.p() }),
        );
        TaskRunner::PostTask(
            runner as *mut TaskRunner,
            __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<TestTask>(&raw mut task4),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ec0fd.p() }),
        );
        TaskRunner::PostTask(
            runner as *mut TaskRunner,
            __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<TestTask>(&raw mut task5),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_99455.p() }),
        );
        // We can't observe any ordering when there are multiple worker threads. The
        // tasks are guaranteed to be dispatched to workers in the input order, but
        // the workers are different threads and can be scheduled arbitrarily. Just
        // check that all of the tasks were run once.
        while <__Cr___atomic_base_65f19<i32>>::to_i32(&raw const count.base.base) != 5 {}
        DefaultWorkerThreadsTaskRunner::Terminate(runner);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"5UL".as_ptr(),
                c"order.size()".as_ptr(),
                &5,
                &vector_i32::size(&raw const order),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        109,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"std::count(order.begin(), order.end(), 1)".as_ptr(),
                &1,
                &count___wrap_iter_i32_ptr_i32(vector_i32::begin(&raw mut order), vector_i32::end(&raw mut order), &1),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        110,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"std::count(order.begin(), order.end(), 2)".as_ptr(),
                &1,
                &count___wrap_iter_i32_ptr_i32(vector_i32::begin(&raw mut order), vector_i32::end(&raw mut order), &2),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        111,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"std::count(order.begin(), order.end(), 3)".as_ptr(),
                &1,
                &count___wrap_iter_i32_ptr_i32(vector_i32::begin(&raw mut order), vector_i32::end(&raw mut order), &3),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        112,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"std::count(order.begin(), order.end(), 4)".as_ptr(),
                &1,
                &count___wrap_iter_i32_ptr_i32(vector_i32::begin(&raw mut order), vector_i32::end(&raw mut order), &4),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        113,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"std::count(order.begin(), order.end(), 5)".as_ptr(),
                &1,
                &count___wrap_iter_i32_ptr_i32(vector_i32::begin(&raw mut order), vector_i32::end(&raw mut order), &5),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        114,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
                return;
            }
        }
    }
}

pub static DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_test_info_() {
    *DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ba70);
        <basic_string<i8>>::ctor_0(
            t_1.p(),
            c"DefaultWorkerThreadsTaskRunnerUnittest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PostTaskOrderMultipleWorkers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                62,
            ),
            unique_ptr_ba70::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test>,
                >(TestFactoryImpl::<
                    DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test,
                >::internal_new_48fe7());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_69 {
    pub vector_lock: *mut Mutex,
    pub order: *mut vector_i32,
    pub count: *mut atomic_i32,
}

impl DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_69 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new((*this).vector_lock));
        vector_i32::__Cr_push_back_T_780bf((*this).order, 1);
        __Cr___atomic_base_b8bb1::<i32>::__Cr_op_post_inc_i32_e96f3(
            (*this).count as *mut __Cr___atomic_base_b8bb1<i32>,
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_74 {
    pub vector_lock: *mut Mutex,
    pub order: *mut vector_i32,
    pub count: *mut atomic_i32,
}

impl DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_74 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new((*this).vector_lock));
        vector_i32::__Cr_push_back_T_780bf((*this).order, 2);
        __Cr___atomic_base_b8bb1::<i32>::__Cr_op_post_inc_i32_e96f3(
            (*this).count as *mut __Cr___atomic_base_b8bb1<i32>,
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_79 {
    pub vector_lock: *mut Mutex,
    pub order: *mut vector_i32,
    pub count: *mut atomic_i32,
}

impl DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_79 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new((*this).vector_lock));
        vector_i32::__Cr_push_back_T_780bf((*this).order, 3);
        __Cr___atomic_base_b8bb1::<i32>::__Cr_op_post_inc_i32_e96f3(
            (*this).count as *mut __Cr___atomic_base_b8bb1<i32>,
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_84 {
    pub vector_lock: *mut Mutex,
    pub order: *mut vector_i32,
    pub count: *mut atomic_i32,
}

impl DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_84 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new((*this).vector_lock));
        vector_i32::__Cr_push_back_T_780bf((*this).order, 4);
        __Cr___atomic_base_b8bb1::<i32>::__Cr_op_post_inc_i32_e96f3(
            (*this).count as *mut __Cr___atomic_base_b8bb1<i32>,
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_89 {
    pub vector_lock: *mut Mutex,
    pub order: *mut vector_i32,
    pub count: *mut atomic_i32,
}

impl DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_89 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new((*this).vector_lock));
        vector_i32::__Cr_push_back_T_780bf((*this).order, 5);
        __Cr___atomic_base_b8bb1::<i32>::__Cr_op_post_inc_i32_e96f3(
            (*this).count as *mut __Cr___atomic_base_b8bb1<i32>,
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FakeClock {
    pub _empty: u8,
}

impl FakeClock {
    #[inline]
    pub unsafe fn time() -> f64 {
        __atomic_base_f64_0::__Cr_load_memory_order_const_a0a8f(
            FakeClock_time_.p() as *const __atomic_base_f64_0,
            memory_order_seq_cst,
        )
    }

    #[inline]
    pub unsafe fn set_time(time: f64) {
        __atomic_base_f64_0::store(FakeClock_time_.p() as *mut __atomic_base_f64_0, time, memory_order_seq_cst);
    }

    #[inline]
    pub unsafe fn set_time_and_wake_up_runner(time: f64, runner: *mut DefaultWorkerThreadsTaskRunner) {
        __atomic_base_f64_0::store(FakeClock_time_.p() as *mut __atomic_base_f64_0, time, memory_order_seq_cst);
        // PostTask will cause the condition variable WaitFor() call to be notified
        // early, rather than waiting for the real amount of time. WaitFor() listens
        // to the system clock and not our FakeClock.
        TaskRunner::PostTask(
            runner as *mut TaskRunner,
            __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<TestTask>(
                &mut rt::scoped(__Cr_make_unique_TestTask_Lambda_0_Lambda_ref_712_53ab2(
                    &mut FakeClock_set_time_and_wake_up_runner_Lambda { _empty: 0 },
                ))
                .0,
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_aa68f.p() }),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FakeClock_set_time_and_wake_up_runner_Lambda {
    pub _empty: u8,
}

pub static FakeClock_time_: rt::Global<__Cr_atomic_93441<f64>> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test_vtable {
    pub destroy: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test),
    pub delete: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test),
    pub SetUp: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test),
    pub TearDown: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test),
    pub TestBody: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test),
    pub Setup: unsafe fn(
        *mut DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test_VTABLE: rt::Const<(
    rt::VTable<DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test_vtable {
        destroy: DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test::dtor,
        delete: |p0| unsafe {
            DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FakeClock::set_time(0.0);
        rt::local!(runner, DefaultWorkerThreadsTaskRunner);
        DefaultWorkerThreadsTaskRunner::ctor(runner, 1, Some(FakeClock::time), thread_priority::kDefault);
        let _runner = rt::guard(runner);
        let mut order = vector_i32::new();
        let _order = rt::guard(&raw mut order);
        rt::local!(task1_semaphore, Semaphore);
        Semaphore::ctor(task1_semaphore, 0);
        let _task1_semaphore = rt::guard(task1_semaphore);
        rt::local!(task3_semaphore, Semaphore);
        Semaphore::ctor(task3_semaphore, 0);
        let _task3_semaphore = rt::guard(task3_semaphore);
        let mut task1 = __Cr_make_unique_TestTask_Lambda_0_Lambda_ref_712_9b213(
            &mut DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test_TestBody_Lambda_144 {
                order: &raw mut order,
                task1_semaphore,
            },
        );
        let _task1 = rt::guard(&raw mut task1);
        let mut task2 = __Cr_make_unique_TestTask_Lambda_0_Lambda_ref_712_789f7(
            &mut DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test_TestBody_Lambda_149 {
                order: &raw mut order,
            },
        );
        let _task2 = rt::guard(&raw mut task2);
        let mut task3 = __Cr_make_unique_TestTask_Lambda_0_Lambda_ref_712_370ab(
            &mut DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test_TestBody_Lambda_150 {
                order: &raw mut order,
                task3_semaphore,
            },
        );
        let _task3 = rt::guard(&raw mut task3);
        TaskRunner::PostDelayedTask(
            runner as *mut TaskRunner,
            __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<TestTask>(&raw mut task1),
            1e02,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6e942.p() }),
        );
        TaskRunner::PostTask(
            runner as *mut TaskRunner,
            __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<TestTask>(&raw mut task2),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_493dc.p() }),
        );
        TaskRunner::PostTask(
            runner as *mut TaskRunner,
            __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<TestTask>(&raw mut task3),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c7e2b.p() }),
        );
        FakeClock::set_time_and_wake_up_runner(99.0, runner);
        Semaphore::Wait(task3_semaphore);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"2UL".as_ptr(),
                c"order.size()".as_ptr(),
                &2,
                &vector_i32::size(&raw const order),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"order[0]".as_ptr(),
                &2,
                vector_i32::op_index(&raw mut order, 0),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        163,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"order[1]".as_ptr(),
                &3,
                vector_i32::op_index(&raw mut order, 1),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        164,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        FakeClock::set_time_and_wake_up_runner(101.0, runner);
        Semaphore::Wait(task1_semaphore);
        DefaultWorkerThreadsTaskRunner::Terminate(runner);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"3UL".as_ptr(),
                c"order.size()".as_ptr(),
                &3,
                &vector_i32::size(&raw const order),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        170,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"order[0]".as_ptr(),
                &2,
                vector_i32::op_index(&raw mut order, 0),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        171,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"order[1]".as_ptr(),
                &3,
                vector_i32::op_index(&raw mut order, 1),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        172,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"order[2]".as_ptr(),
                &1,
                vector_i32::op_index(&raw mut order, 2),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        173,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
                return;
            }
        }
    }
}

pub static DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test_test_info_() {
    *DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5324);
        <basic_string<i8>>::ctor_0(
            t_1.p(),
            c"DefaultWorkerThreadsTaskRunnerUnittest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PostDelayedTaskOrder".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    136,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                136,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                136,
            ),
            unique_ptr_5324::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test>,
                >(TestFactoryImpl::<
                    DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test,
                >::internal_new_b076d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test_TestBody_Lambda_144 {
    pub order: *mut vector_i32,
    pub task1_semaphore: *mut Semaphore,
}

impl DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test_TestBody_Lambda_144 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_i32::__Cr_push_back_T_780bf((*this).order, 1);
        Semaphore::Signal((*this).task1_semaphore);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test_TestBody_Lambda_149 {
    pub order: *mut vector_i32,
}

impl DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test_TestBody_Lambda_149 {
    #[inline]
    pub unsafe fn call(this: *const Self) { vector_i32::__Cr_push_back_T_780bf((*this).order, 2); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test_TestBody_Lambda_150 {
    pub order: *mut vector_i32,
    pub task3_semaphore: *mut Semaphore,
}

impl DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test_TestBody_Lambda_150 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_i32::__Cr_push_back_T_780bf((*this).order, 3);
        Semaphore::Signal((*this).task3_semaphore);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test_vtable {
    pub destroy: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test),
    pub delete: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test),
    pub SetUp: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test),
    pub TearDown: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test),
    pub TestBody: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test),
    pub Setup: unsafe fn(
        *mut DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test_VTABLE: rt::Const<(
    rt::VTable<DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test_vtable {
        destroy: DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test::dtor,
        delete: |p0| unsafe {
            DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FakeClock::set_time(0.0);
        rt::local!(runner, DefaultWorkerThreadsTaskRunner);
        DefaultWorkerThreadsTaskRunner::ctor(runner, 1, Some(FakeClock::time), thread_priority::kDefault);
        let _runner = rt::guard(runner);
        let mut order = vector_i32::new();
        let _order = rt::guard(&raw mut order);
        rt::local!(task1_semaphore, Semaphore);
        Semaphore::ctor(task1_semaphore, 0);
        let _task1_semaphore = rt::guard(task1_semaphore);
        rt::local!(task2_semaphore, Semaphore);
        Semaphore::ctor(task2_semaphore, 0);
        let _task2_semaphore = rt::guard(task2_semaphore);
        rt::local!(task3_semaphore, Semaphore);
        Semaphore::ctor(task3_semaphore, 0);
        let _task3_semaphore = rt::guard(task3_semaphore);
        let mut task1 = __Cr_make_unique_TestTask_Lambda_0_Lambda_ref_712_9dac3(
            &mut DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test_TestBody_Lambda_185 {
                order: &raw mut order,
                task1_semaphore,
            },
        );
        let _task1 = rt::guard(&raw mut task1);
        let mut task2 = __Cr_make_unique_TestTask_Lambda_0_Lambda_ref_712_ea3ff(
            &mut DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test_TestBody_Lambda_189 {
                order: &raw mut order,
                task2_semaphore,
            },
        );
        let _task2 = rt::guard(&raw mut task2);
        let mut task3 = __Cr_make_unique_TestTask_Lambda_0_Lambda_ref_712_54444(
            &mut DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test_TestBody_Lambda_193 {
                order: &raw mut order,
                task3_semaphore,
            },
        );
        let _task3 = rt::guard(&raw mut task3);
        TaskRunner::PostDelayedTask(
            runner as *mut TaskRunner,
            __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<TestTask>(&raw mut task1),
            5e02,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_98083.p() }),
        );
        TaskRunner::PostDelayedTask(
            runner as *mut TaskRunner,
            __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<TestTask>(&raw mut task2),
            1e02,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1d23a.p() }),
        );
        TaskRunner::PostDelayedTask(
            runner as *mut TaskRunner,
            __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<TestTask>(&raw mut task3),
            2e02,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5d897.p() }),
        );
        FakeClock::set_time_and_wake_up_runner(101.0, runner);
        Semaphore::Wait(task2_semaphore);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"1UL".as_ptr(),
                c"order.size()".as_ptr(),
                &1,
                &vector_i32::size(&raw const order),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        205,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"order[0]".as_ptr(),
                &2,
                vector_i32::op_index(&raw mut order, 0),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        206,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        FakeClock::set_time_and_wake_up_runner(201.0, runner);
        Semaphore::Wait(task3_semaphore);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"2UL".as_ptr(),
                c"order.size()".as_ptr(),
                &2,
                &vector_i32::size(&raw const order),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        211,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"order[0]".as_ptr(),
                &2,
                vector_i32::op_index(&raw mut order, 0),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        212,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"order[1]".as_ptr(),
                &3,
                vector_i32::op_index(&raw mut order, 1),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        213,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
                return;
            }
        }
        FakeClock::set_time_and_wake_up_runner(501.0, runner);
        Semaphore::Wait(task1_semaphore);
        DefaultWorkerThreadsTaskRunner::Terminate(runner);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"3UL".as_ptr(),
                c"order.size()".as_ptr(),
                &3,
                &vector_i32::size(&raw const order),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        219,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"order[0]".as_ptr(),
                &2,
                vector_i32::op_index(&raw mut order, 0),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        220,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"order[1]".as_ptr(),
                &3,
                vector_i32::op_index(&raw mut order, 1),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        221,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"order[2]".as_ptr(),
                &1,
                vector_i32::op_index(&raw mut order, 2),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        222,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
                return;
            }
        }
    }
}

pub static DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test_test_info_() {
    *DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6f70);
        <basic_string<i8>>::ctor_0(
            t_1.p(),
            c"DefaultWorkerThreadsTaskRunnerUnittest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PostDelayedTaskOrder2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    176,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                176,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                176,
            ),
            unique_ptr_6f70::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test>,
                >(TestFactoryImpl::<
                    DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test,
                >::internal_new_3c5a6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test_TestBody_Lambda_185 {
    pub order: *mut vector_i32,
    pub task1_semaphore: *mut Semaphore,
}

impl DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test_TestBody_Lambda_185 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_i32::__Cr_push_back_T_780bf((*this).order, 1);
        Semaphore::Signal((*this).task1_semaphore);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test_TestBody_Lambda_189 {
    pub order: *mut vector_i32,
    pub task2_semaphore: *mut Semaphore,
}

impl DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test_TestBody_Lambda_189 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_i32::__Cr_push_back_T_780bf((*this).order, 2);
        Semaphore::Signal((*this).task2_semaphore);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test_TestBody_Lambda_193 {
    pub order: *mut vector_i32,
    pub task3_semaphore: *mut Semaphore,
}

impl DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test_TestBody_Lambda_193 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_i32::__Cr_push_back_T_780bf((*this).order, 3);
        Semaphore::Signal((*this).task3_semaphore);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test_vtable {
    pub destroy: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test),
    pub delete: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test),
    pub SetUp: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test),
    pub TearDown: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test),
    pub TestBody: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test),
    pub Setup: unsafe fn(
        *mut DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test_VTABLE: rt::Const<(
    rt::VTable<DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test_vtable {
        destroy: DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test::dtor,
        delete: |p0| unsafe {
            DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FakeClock::set_time(0.0);
        rt::local!(runner, DefaultWorkerThreadsTaskRunner);
        DefaultWorkerThreadsTaskRunner::ctor(runner, 1, Some(FakeClock::time), thread_priority::kDefault);
        let _runner = rt::guard(runner);
        let mut order = vector_i32::new();
        let _order = rt::guard(&raw mut order);
        rt::local!(task1_semaphore, Semaphore);
        Semaphore::ctor(task1_semaphore, 0);
        let _task1_semaphore = rt::guard(task1_semaphore);
        rt::local!(task2_semaphore, Semaphore);
        Semaphore::ctor(task2_semaphore, 0);
        let _task2_semaphore = rt::guard(task2_semaphore);
        rt::local!(task3_semaphore, Semaphore);
        Semaphore::ctor(task3_semaphore, 0);
        let _task3_semaphore = rt::guard(task3_semaphore);
        let mut task1 = __Cr_make_unique_TestTask_Lambda_0_Lambda_ref_712_8e11a(
            &mut DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test_TestBody_Lambda_234 {
                order: &raw mut order,
                task1_semaphore,
            },
        );
        let _task1 = rt::guard(&raw mut task1);
        let mut task2 = __Cr_make_unique_TestTask_Lambda_0_Lambda_ref_712_1c79f(
            &mut DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test_TestBody_Lambda_238 {
                order: &raw mut order,
                task2_semaphore,
            },
        );
        let _task2 = rt::guard(&raw mut task2);
        let mut task3 = __Cr_make_unique_TestTask_Lambda_0_Lambda_ref_712_70598(
            &mut DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test_TestBody_Lambda_242 {
                order: &raw mut order,
                task3_semaphore,
            },
        );
        let _task3 = rt::guard(&raw mut task3);
        TaskRunner::PostTask(
            runner as *mut TaskRunner,
            __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<TestTask>(&raw mut task1),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_309ce.p() }),
        );
        TaskRunner::PostDelayedTask(
            runner as *mut TaskRunner,
            __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<TestTask>(&raw mut task2),
            1e02,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_60d2c.p() }),
        );
        Semaphore::Wait(task1_semaphore);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"1UL".as_ptr(),
                c"order.size()".as_ptr(),
                &1,
                &vector_i32::size(&raw const order),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        251,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"order[0]".as_ptr(),
                &1,
                vector_i32::op_index(&raw mut order, 0),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        252,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        DefaultWorkerThreadsTaskRunner::Terminate(runner);
        FakeClock::set_time_and_wake_up_runner(201.0, runner);
        // OK, we can't actually prove that this never executes. But wait a bit at
        // least.
        let mut signalled = Semaphore::WaitFor(task2_semaphore, &TimeDelta::FromMilliseconds(100));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(signalled),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc"
                                .as_ptr(),
                            __size_: 79,
                            _of: std::marker::PhantomData,
                        },
                        260,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"signalled".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"1UL".as_ptr(),
                c"order.size()".as_ptr(),
                &1,
                &vector_i32::size(&raw const order),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        261,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"order[0]".as_ptr(),
                &1,
                vector_i32::op_index(&raw mut order, 0),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        262,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
                return;
            }
        }
        TaskRunner::PostTask(
            runner as *mut TaskRunner,
            __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<TestTask>(&raw mut task3),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_60063.p() }),
        );
        signalled = Semaphore::WaitFor(task3_semaphore, &TimeDelta::FromMilliseconds(100));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(signalled),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, basic_string<i8>);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc"
                                .as_ptr(),
                            __size_: 79,
                            _of: std::marker::PhantomData,
                        },
                        266,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"signalled".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"1UL".as_ptr(),
                c"order.size()".as_ptr(),
                &1,
                &vector_i32::size(&raw const order),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor(
                        t_23.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        267,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"order[0]".as_ptr(),
                &1,
                vector_i32::op_index(&raw mut order, 0),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor(
                        t_26.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        268,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
                return;
            }
        }
    }
}

pub static DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test_test_info_() {
    *DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9293_89293);
        <basic_string<i8>>::ctor_0(
            t_1.p(),
            c"DefaultWorkerThreadsTaskRunnerUnittest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PostAfterTerminate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    225,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                225,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                225,
            ),
            __Cr_unique_ptr_9293_89293::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test>,
                >(TestFactoryImpl::<
                    DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test,
                >::internal_new_91014());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test_TestBody_Lambda_234 {
    pub order: *mut vector_i32,
    pub task1_semaphore: *mut Semaphore,
}

impl DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test_TestBody_Lambda_234 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_i32::__Cr_push_back_T_780bf((*this).order, 1);
        Semaphore::Signal((*this).task1_semaphore);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test_TestBody_Lambda_238 {
    pub order: *mut vector_i32,
    pub task2_semaphore: *mut Semaphore,
}

impl DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test_TestBody_Lambda_238 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_i32::__Cr_push_back_T_780bf((*this).order, 2);
        Semaphore::Signal((*this).task2_semaphore);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test_TestBody_Lambda_242 {
    pub order: *mut vector_i32,
    pub task3_semaphore: *mut Semaphore,
}

impl DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test_TestBody_Lambda_242 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_i32::__Cr_push_back_T_780bf((*this).order, 3);
        Semaphore::Signal((*this).task3_semaphore);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittest_NoIdleTasks_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittest_NoIdleTasks_Test_vtable {
    pub destroy: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittest_NoIdleTasks_Test),
    pub delete: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittest_NoIdleTasks_Test),
    pub SetUp: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittest_NoIdleTasks_Test),
    pub TearDown: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittest_NoIdleTasks_Test),
    pub TestBody: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittest_NoIdleTasks_Test),
    pub Setup: unsafe fn(
        *mut DefaultWorkerThreadsTaskRunnerUnittest_NoIdleTasks_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DefaultWorkerThreadsTaskRunnerUnittest_NoIdleTasks_Test_VTABLE: rt::Const<(
    rt::VTable<DefaultWorkerThreadsTaskRunnerUnittest_NoIdleTasks_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultWorkerThreadsTaskRunnerUnittest_NoIdleTasks_Test_vtable {
        destroy: DefaultWorkerThreadsTaskRunnerUnittest_NoIdleTasks_Test::dtor,
        delete: |p0| unsafe {
            DefaultWorkerThreadsTaskRunnerUnittest_NoIdleTasks_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DefaultWorkerThreadsTaskRunnerUnittest_NoIdleTasks_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DefaultWorkerThreadsTaskRunnerUnittest_NoIdleTasks_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const DefaultWorkerThreadsTaskRunnerUnittest_NoIdleTasks_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(runner, DefaultWorkerThreadsTaskRunner);
        DefaultWorkerThreadsTaskRunner::ctor(runner, 1, Some(FakeClock::time), thread_priority::kDefault);
        let _runner = rt::guard(runner);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DefaultWorkerThreadsTaskRunner::IdleTasksEnabled(runner)),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc"
                                .as_ptr(),
                            __size_: 79,
                            _of: std::marker::PhantomData,
                        },
                        274,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"runner.IdleTasksEnabled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        DefaultWorkerThreadsTaskRunner::Terminate(runner);
    }
}

pub static DefaultWorkerThreadsTaskRunnerUnittest_NoIdleTasks_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DefaultWorkerThreadsTaskRunnerUnittest_NoIdleTasks_Test_test_info_() {
    *DefaultWorkerThreadsTaskRunnerUnittest_NoIdleTasks_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_284e);
        <basic_string<i8>>::ctor_0(
            t_1.p(),
            c"DefaultWorkerThreadsTaskRunnerUnittest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NoIdleTasks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    271,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                271,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                271,
            ),
            unique_ptr_284e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DefaultWorkerThreadsTaskRunnerUnittest_NoIdleTasks_Test>>(
                    TestFactoryImpl::<DefaultWorkerThreadsTaskRunnerUnittest_NoIdleTasks_Test>::internal_new_6d337(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DefaultWorkerThreadsTaskRunnerUnittest_NoIdleTasks_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
