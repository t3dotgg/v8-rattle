// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc

use crate::experimental::redline::commands::roundtrip_command::Call;
use crate::include::v8_platform::{Task, TaskRunner};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm;
use crate::lib::atomic::{AtomicBaseF64, AtomicBaseI32, AtomicBaseTrue, AtomicI32, MEMORY_ORDER_SEQ_CST, atomic_2};
use crate::lib::functional::function_6;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    UniquePtrDefaultWorkerThreadsTaskRunnerUnittestNoIdleTasksTest,
    UniquePtrDefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTest,
    UniquePtrDefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2Test,
    UniquePtrDefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTest,
    UniquePtrDefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTest,
    UniquePtrDefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTest, UniquePtrTask, UniquePtrTestTask_2, allocator,
    make_unique, make_unique_with_args_test_task,
};
use crate::lib::source_location::source_location;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorI32Allocator;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::ThreadPriority;
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::{TimeConstants, TimeDelta, TimeTicks};
use crate::src::libplatform::default_worker_threads_task_runner::DefaultWorkerThreadsTaskRunner;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_149_VALUE, SOURCE_LOCATION_IMPL_220_VALUE, SOURCE_LOCATION_IMPL_221_VALUE,
    SOURCE_LOCATION_IMPL_264_VALUE, SOURCE_LOCATION_IMPL_284_VALUE, SOURCE_LOCATION_IMPL_311_VALUE,
    SOURCE_LOCATION_IMPL_349_VALUE, SOURCE_LOCATION_IMPL_351_VALUE, SOURCE_LOCATION_IMPL_386_VALUE,
    SOURCE_LOCATION_IMPL_396_VALUE, SOURCE_LOCATION_IMPL_404_VALUE, SOURCE_LOCATION_IMPL_408_VALUE,
    SOURCE_LOCATION_IMPL_418_VALUE, SOURCE_LOCATION_IMPL_440_VALUE, SOURCE_LOCATION_IMPL_49_VALUE,
    SOURCE_LOCATION_IMPL_573_VALUE, SOURCE_LOCATION_IMPL_577_VALUE, SOURCE_LOCATION_IMPL_74_VALUE,
};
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
pub struct TestTask {
    pub base: Task,
    pub f: function_6,
}

impl TestTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TEST_TASK_VTABLE.0.0.slots as *const rt::Table;
        function_6::destroy(&raw mut (*this).f);
        Task::destroy(this as *mut Task);
    }

    #[inline]
    pub unsafe fn new(f: *mut function_6) -> Self {
        let mut this = Self { base: Task::new(), f: function_6::new_move(f) };
        this.base.vptr = &raw const TEST_TASK_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) { function_6::call(&raw const (*this).f); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestTaskVtable {
    pub destroy: unsafe fn(*mut TestTask),
    pub delete: unsafe fn(*mut TestTask),
    pub run: unsafe fn(*mut TestTask),
}

pub static TEST_TASK_VTABLE: rt::Const<(rt::VTable<TestTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestTaskVtable {
        destroy: TestTask::destroy,
        delete: |p0| unsafe {
            TestTask::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: TestTask::run,
    },
},));

pub unsafe fn real_time() -> f64 {
    TimeTicks::now().base.to_internal_value() as f64 / TimeConstants::MICROSECONDS_PER_SECOND as f64
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTest {
    pub base: Test,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(runner = DefaultWorkerThreadsTaskRunner::construct(1, Some(real_time), ThreadPriority::Default));
        rt::scoped!(VectorI32Allocator, order = VectorI32Allocator::new());
        rt::object!(semaphore = Semaphore::construct(0));
        rt::scoped!(
            UniquePtrTestTask_2,
            task1 = make_unique_with_args_test_task::<
                DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure,
            >(&mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure {
                order: &raw mut order
            })
        );
        rt::scoped!(
            UniquePtrTestTask_2,
            task2 = make_unique_with_args_test_task::<
                DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2,
            >(&mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2 {
                order: &raw mut order
            })
        );
        rt::scoped!(
            UniquePtrTestTask_2,
            task3 = make_unique_with_args_test_task::<
                DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3,
            >(&mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3 {
                order: &raw mut order,
                semaphore
            })
        );
        TaskRunner::post_task(
            runner as *mut TaskRunner,
            UniquePtrTask::from_unique_ptr::<UniquePtrTestTask_2, TestTask>(&raw mut task1),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_349_VALUE.p() }),
        );
        TaskRunner::post_task(
            runner as *mut TaskRunner,
            UniquePtrTask::from_unique_ptr::<UniquePtrTestTask_2, TestTask>(&raw mut task2),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_74_VALUE.p() }),
        );
        TaskRunner::post_task(
            runner as *mut TaskRunner,
            UniquePtrTask::from_unique_ptr::<UniquePtrTestTask_2, TestTask>(&raw mut task3),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_577_VALUE.p() }),
        );
        Semaphore::wait(semaphore);
        DefaultWorkerThreadsTaskRunner::terminate(runner);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"3UL".as_ptr(),
                c"order.size()".as_ptr(),
                &3,
                &VectorI32Allocator::size(&raw const order),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"order[0]".as_ptr(),
                &1,
                VectorI32Allocator::index(&raw mut order, 0),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"order[1]".as_ptr(),
                &2,
                VectorI32Allocator::index(&raw mut order, 1),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"order[2]".as_ptr(),
                &3,
                VectorI32Allocator::index(&raw mut order, 2),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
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
        rt::temp!(t_4, UniquePtrDefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"DefaultWorkerThreadsTaskRunnerUnittest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"PostTaskOrder".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                34,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                34,
            ),
            UniquePtrDefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTest>>(TestFactoryImplVtable::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTest>::new_default_worker_threads_task_runner_unittest_post_task_order_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure {
    pub order: *mut VectorI32Allocator,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) { VectorI32Allocator::push_back_move_move((*this).order, 1); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2 {
    pub order: *mut VectorI32Allocator,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) { VectorI32Allocator::push_back_move_move((*this).order, 2); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3 {
    pub order: *mut VectorI32Allocator,
    pub semaphore: *mut Semaphore,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        VectorI32Allocator::push_back_move_move((*this).order, 3);
        Semaphore::signal((*this).semaphore);
    }
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_POST_TASK_ORDER_TEST_VTABLE.0.0.slots
            as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestVtable {
    pub destroy: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTest),
    pub delete: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTest),
    pub set_up: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTest),
    pub tear_down: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTest),
    pub test_body: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTest),
    pub setup:
        unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_POST_TASK_ORDER_TEST_VTABLE: rt::Const<(
    rt::VTable<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestVtable {
        destroy: DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTest::destroy,
        delete: |p0| unsafe {
            DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure::call(this)
    }
}

impl Call for DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2::call(this)
    }
}

impl Call for DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3::call(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTest {
    pub base: Test,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(runner = DefaultWorkerThreadsTaskRunner::construct(4, Some(real_time), ThreadPriority::Default));
        rt::object!(vector_lock = Mutex::construct());
        rt::scoped!(VectorI32Allocator, order = VectorI32Allocator::new());
        let mut count = AtomicI32::from_d(0);
        rt::scoped!(
            UniquePtrTestTask_2,
            task1 = make_unique_with_args_test_task::<
                DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure,
            >(
                &mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure {
                    vector_lock,
                    order: &raw mut order,
                    count: &raw mut count
                }
            )
        );
        rt::scoped!(
            UniquePtrTestTask_2,
            task2 = make_unique_with_args_test_task::<
                DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2,
            >(
                &mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2 {
                    vector_lock,
                    order: &raw mut order,
                    count: &raw mut count
                }
            )
        );
        rt::scoped!(
            UniquePtrTestTask_2,
            task3 = make_unique_with_args_test_task::<
                DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3,
            >(
                &mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3 {
                    vector_lock,
                    order: &raw mut order,
                    count: &raw mut count
                }
            )
        );
        rt::scoped!(
            UniquePtrTestTask_2,
            task4 = make_unique_with_args_test_task::<
                DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4,
            >(
                &mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4 {
                    vector_lock,
                    order: &raw mut order,
                    count: &raw mut count
                }
            )
        );
        rt::scoped!(
            UniquePtrTestTask_2,
            task5 = make_unique_with_args_test_task::<
                DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5,
            >(
                &mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5 {
                    vector_lock,
                    order: &raw mut order,
                    count: &raw mut count
                }
            )
        );
        TaskRunner::post_task(
            runner as *mut TaskRunner,
            UniquePtrTask::from_unique_ptr::<UniquePtrTestTask_2, TestTask>(&raw mut task1),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_440_VALUE.p() }),
        );
        TaskRunner::post_task(
            runner as *mut TaskRunner,
            UniquePtrTask::from_unique_ptr::<UniquePtrTestTask_2, TestTask>(&raw mut task2),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_351_VALUE.p() }),
        );
        TaskRunner::post_task(
            runner as *mut TaskRunner,
            UniquePtrTask::from_unique_ptr::<UniquePtrTestTask_2, TestTask>(&raw mut task3),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_264_VALUE.p() }),
        );
        TaskRunner::post_task(
            runner as *mut TaskRunner,
            UniquePtrTask::from_unique_ptr::<UniquePtrTestTask_2, TestTask>(&raw mut task4),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_404_VALUE.p() }),
        );
        TaskRunner::post_task(
            runner as *mut TaskRunner,
            UniquePtrTask::from_unique_ptr::<UniquePtrTestTask_2, TestTask>(&raw mut task5),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_220_VALUE.p() }),
        );
        // We can't observe any ordering when there are multiple worker threads. The
        // tasks are guaranteed to be dispatched to workers in the input order, but
        // the workers are different threads and can be scheduled arbitrarily. Just
        // check that all of the tasks were run once.
        while AtomicBaseI32::to_i32(&raw const count.base.base) != 5 {}
        DefaultWorkerThreadsTaskRunner::terminate(runner);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"5UL".as_ptr(),
                c"order.size()".as_ptr(),
                &5,
                &VectorI32Allocator::size(&raw const order),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        109,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"std::count(order.begin(), order.end(), 1)".as_ptr(),
                &1,
                &algorithm::count::<__wrap_iter<*mut i32>, *const i32>(
                    VectorI32Allocator::begin(&raw mut order),
                    VectorI32Allocator::end(&raw mut order),
                    &1,
                ),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        110,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"std::count(order.begin(), order.end(), 2)".as_ptr(),
                &1,
                &algorithm::count::<__wrap_iter<*mut i32>, *const i32>(
                    VectorI32Allocator::begin(&raw mut order),
                    VectorI32Allocator::end(&raw mut order),
                    &2,
                ),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        111,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"std::count(order.begin(), order.end(), 3)".as_ptr(),
                &1,
                &algorithm::count::<__wrap_iter<*mut i32>, *const i32>(
                    VectorI32Allocator::begin(&raw mut order),
                    VectorI32Allocator::end(&raw mut order),
                    &3,
                ),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        112,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"std::count(order.begin(), order.end(), 4)".as_ptr(),
                &1,
                &algorithm::count::<__wrap_iter<*mut i32>, *const i32>(
                    VectorI32Allocator::begin(&raw mut order),
                    VectorI32Allocator::end(&raw mut order),
                    &4,
                ),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        113,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"std::count(order.begin(), order.end(), 5)".as_ptr(),
                &1,
                &algorithm::count::<__wrap_iter<*mut i32>, *const i32>(
                    VectorI32Allocator::begin(&raw mut order),
                    VectorI32Allocator::end(&raw mut order),
                    &5,
                ),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        114,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_POST_TASK_ORDER_MULTIPLE_WORKERS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_default_worker_threads_task_runner_unittest_post_task_order_multiple_workers_test_test_info() {
    *DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_POST_TASK_ORDER_MULTIPLE_WORKERS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"DefaultWorkerThreadsTaskRunnerUnittest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"PostTaskOrderMultipleWorkers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                62,
            ),
            UniquePtrDefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTest>>(TestFactoryImplVtable::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTest>::new_default_worker_threads_task_runner_unittest_post_task_order_multiple_workers_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure {
    pub vector_lock: *mut Mutex,
    pub order: *mut VectorI32Allocator,
    pub count: *mut AtomicI32,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new((*this).vector_lock));
        VectorI32Allocator::push_back_move_move((*this).order, 1);
        AtomicBaseTrue::<i32>::post_inc((*this).count as *mut AtomicBaseTrue<i32>, 0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2 {
    pub vector_lock: *mut Mutex,
    pub order: *mut VectorI32Allocator,
    pub count: *mut AtomicI32,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new((*this).vector_lock));
        VectorI32Allocator::push_back_move_move((*this).order, 2);
        AtomicBaseTrue::<i32>::post_inc((*this).count as *mut AtomicBaseTrue<i32>, 0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3 {
    pub vector_lock: *mut Mutex,
    pub order: *mut VectorI32Allocator,
    pub count: *mut AtomicI32,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new((*this).vector_lock));
        VectorI32Allocator::push_back_move_move((*this).order, 3);
        AtomicBaseTrue::<i32>::post_inc((*this).count as *mut AtomicBaseTrue<i32>, 0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4 {
    pub vector_lock: *mut Mutex,
    pub order: *mut VectorI32Allocator,
    pub count: *mut AtomicI32,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new((*this).vector_lock));
        VectorI32Allocator::push_back_move_move((*this).order, 4);
        AtomicBaseTrue::<i32>::post_inc((*this).count as *mut AtomicBaseTrue<i32>, 0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5 {
    pub vector_lock: *mut Mutex,
    pub order: *mut VectorI32Allocator,
    pub count: *mut AtomicI32,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new((*this).vector_lock));
        VectorI32Allocator::push_back_move_move((*this).order, 5);
        AtomicBaseTrue::<i32>::post_inc((*this).count as *mut AtomicBaseTrue<i32>, 0);
    }
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_POST_TASK_ORDER_MULTIPLE_WORKERS_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestVtable {
    pub destroy: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTest),
    pub delete: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTest),
    pub set_up: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTest),
    pub tear_down: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTest),
    pub test_body: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTest),
    pub setup: unsafe fn(
        *mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_POST_TASK_ORDER_MULTIPLE_WORKERS_TEST_VTABLE: rt::Const<(
    rt::VTable<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestVtable {
        destroy: DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTest::destroy,
        delete: |p0| unsafe {
            DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure::call(this)
    }
}

impl Call for DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2::call(this)
    }
}

impl Call for DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3::call(this)
    }
}

impl Call for DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4::call(this)
    }
}

impl Call for DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5 {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5::call(this)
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
        AtomicBaseF64::load(FAKE_CLOCK_TIME.p() as *const AtomicBaseF64, MEMORY_ORDER_SEQ_CST)
    }

    #[inline]
    pub unsafe fn set_time(time: f64) {
        AtomicBaseF64::store(FAKE_CLOCK_TIME.p() as *mut AtomicBaseF64, time, MEMORY_ORDER_SEQ_CST);
    }

    #[inline]
    pub unsafe fn set_time_and_wake_up_runner(time: f64, runner: *mut DefaultWorkerThreadsTaskRunner) {
        AtomicBaseF64::store(FAKE_CLOCK_TIME.p() as *mut AtomicBaseF64, time, MEMORY_ORDER_SEQ_CST);
        // post_task will cause the condition variable wait_for() call to be notified
        // early, rather than waiting for the real amount of time. wait_for() listens
        // to the system clock and not our FakeClock.
        TaskRunner::post_task(
            runner as *mut TaskRunner,
            UniquePtrTask::from_unique_ptr::<UniquePtrTestTask_2, TestTask>(
                &mut rt::scoped(make_unique_with_args_test_task::<SetTimeAndWakeUpRunnerClosure>(
                    &mut SetTimeAndWakeUpRunnerClosure { _empty: 0 },
                ))
                .0,
            ),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_221_VALUE.p() }),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetTimeAndWakeUpRunnerClosure {
    pub _empty: u8,
}

pub static FAKE_CLOCK_TIME: rt::Global<atomic_2<f64>> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTest {
    pub base: Test,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTest {
    pub unsafe fn test_body(this: *mut Self) {
        FakeClock::set_time(0.0);
        rt::object!(
            runner = DefaultWorkerThreadsTaskRunner::construct(1, Some(FakeClock::time), ThreadPriority::Default)
        );
        rt::scoped!(VectorI32Allocator, order = VectorI32Allocator::new());
        rt::object!(task1_semaphore = Semaphore::construct(0));
        rt::object!(task3_semaphore = Semaphore::construct(0));
        rt::scoped!(
            UniquePtrTestTask_2,
            task1 = make_unique_with_args_test_task::<
                DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure,
            >(&mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure {
                order: &raw mut order,
                task1_semaphore
            })
        );
        rt::scoped!(
            UniquePtrTestTask_2,
            task2 = make_unique_with_args_test_task::<
                DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2,
            >(
                &mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2 {
                    order: &raw mut order
                }
            )
        );
        rt::scoped!(
            UniquePtrTestTask_2,
            task3 = make_unique_with_args_test_task::<
                DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3,
            >(
                &mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3 {
                    order: &raw mut order,
                    task3_semaphore
                }
            )
        );
        TaskRunner::post_delayed_task(
            runner as *mut TaskRunner,
            UniquePtrTask::from_unique_ptr::<UniquePtrTestTask_2, TestTask>(&raw mut task1),
            1e02,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_149_VALUE.p() }),
        );
        TaskRunner::post_task(
            runner as *mut TaskRunner,
            UniquePtrTask::from_unique_ptr::<UniquePtrTestTask_2, TestTask>(&raw mut task2),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_418_VALUE.p() }),
        );
        TaskRunner::post_task(
            runner as *mut TaskRunner,
            UniquePtrTask::from_unique_ptr::<UniquePtrTestTask_2, TestTask>(&raw mut task3),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_408_VALUE.p() }),
        );
        FakeClock::set_time_and_wake_up_runner(99.0, runner);
        Semaphore::wait(task3_semaphore);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"2UL".as_ptr(),
                c"order.size()".as_ptr(),
                &2,
                &VectorI32Allocator::size(&raw const order),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"order[0]".as_ptr(),
                &2,
                VectorI32Allocator::index(&raw mut order, 0),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        163,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"order[1]".as_ptr(),
                &3,
                VectorI32Allocator::index(&raw mut order, 1),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        164,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        FakeClock::set_time_and_wake_up_runner(101.0, runner);
        Semaphore::wait(task1_semaphore);
        DefaultWorkerThreadsTaskRunner::terminate(runner);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"3UL".as_ptr(),
                c"order.size()".as_ptr(),
                &3,
                &VectorI32Allocator::size(&raw const order),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        170,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"order[0]".as_ptr(),
                &2,
                VectorI32Allocator::index(&raw mut order, 0),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        171,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"order[1]".as_ptr(),
                &3,
                VectorI32Allocator::index(&raw mut order, 1),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        172,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"order[2]".as_ptr(),
                &1,
                VectorI32Allocator::index(&raw mut order, 2),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        173,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_POST_DELAYED_TASK_ORDER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_default_worker_threads_task_runner_unittest_post_delayed_task_order_test_test_info() {
    *DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_POST_DELAYED_TASK_ORDER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"DefaultWorkerThreadsTaskRunnerUnittest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"PostDelayedTaskOrder".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                136,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                136,
            ),
            UniquePtrDefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTest>>(TestFactoryImplVtable::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTest>::new_default_worker_threads_task_runner_unittest_post_delayed_task_order_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure {
    pub order: *mut VectorI32Allocator,
    pub task1_semaphore: *mut Semaphore,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        VectorI32Allocator::push_back_move_move((*this).order, 1);
        Semaphore::signal((*this).task1_semaphore);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2 {
    pub order: *mut VectorI32Allocator,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) { VectorI32Allocator::push_back_move_move((*this).order, 2); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3 {
    pub order: *mut VectorI32Allocator,
    pub task3_semaphore: *mut Semaphore,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        VectorI32Allocator::push_back_move_move((*this).order, 3);
        Semaphore::signal((*this).task3_semaphore);
    }
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_POST_DELAYED_TASK_ORDER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestVtable {
    pub destroy: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTest),
    pub delete: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTest),
    pub set_up: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTest),
    pub tear_down: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTest),
    pub test_body: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTest),
    pub setup: unsafe fn(
        *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_POST_DELAYED_TASK_ORDER_TEST_VTABLE: rt::Const<(
    rt::VTable<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestVtable {
        destroy: DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTest::destroy,
        delete: |p0| unsafe {
            DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure::call(this)
    }
}

impl Call for DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2::call(this)
    }
}

impl Call for DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3::call(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2Test {
    pub base: Test,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2Test {
    pub unsafe fn test_body(this: *mut Self) {
        FakeClock::set_time(0.0);
        rt::object!(
            runner = DefaultWorkerThreadsTaskRunner::construct(1, Some(FakeClock::time), ThreadPriority::Default)
        );
        rt::scoped!(VectorI32Allocator, order = VectorI32Allocator::new());
        rt::object!(task1_semaphore = Semaphore::construct(0));
        rt::object!(task2_semaphore = Semaphore::construct(0));
        rt::object!(task3_semaphore = Semaphore::construct(0));
        rt::scoped!(
            UniquePtrTestTask_2,
            task1 = make_unique_with_args_test_task::<
                DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure,
            >(
                &mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure {
                    order: &raw mut order,
                    task1_semaphore
                }
            )
        );
        rt::scoped!(
            UniquePtrTestTask_2,
            task2 = make_unique_with_args_test_task::<
                DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2,
            >(
                &mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2 {
                    order: &raw mut order,
                    task2_semaphore
                }
            )
        );
        rt::scoped!(
            UniquePtrTestTask_2,
            task3 = make_unique_with_args_test_task::<
                DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3,
            >(
                &mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3 {
                    order: &raw mut order,
                    task3_semaphore
                }
            )
        );
        TaskRunner::post_delayed_task(
            runner as *mut TaskRunner,
            UniquePtrTask::from_unique_ptr::<UniquePtrTestTask_2, TestTask>(&raw mut task1),
            5e02,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_311_VALUE.p() }),
        );
        TaskRunner::post_delayed_task(
            runner as *mut TaskRunner,
            UniquePtrTask::from_unique_ptr::<UniquePtrTestTask_2, TestTask>(&raw mut task2),
            1e02,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_396_VALUE.p() }),
        );
        TaskRunner::post_delayed_task(
            runner as *mut TaskRunner,
            UniquePtrTask::from_unique_ptr::<UniquePtrTestTask_2, TestTask>(&raw mut task3),
            2e02,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_49_VALUE.p() }),
        );
        FakeClock::set_time_and_wake_up_runner(101.0, runner);
        Semaphore::wait(task2_semaphore);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"1UL".as_ptr(),
                c"order.size()".as_ptr(),
                &1,
                &VectorI32Allocator::size(&raw const order),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        205,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"order[0]".as_ptr(),
                &2,
                VectorI32Allocator::index(&raw mut order, 0),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        206,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        FakeClock::set_time_and_wake_up_runner(201.0, runner);
        Semaphore::wait(task3_semaphore);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"2UL".as_ptr(),
                c"order.size()".as_ptr(),
                &2,
                &VectorI32Allocator::size(&raw const order),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        211,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"order[0]".as_ptr(),
                &2,
                VectorI32Allocator::index(&raw mut order, 0),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        212,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"order[1]".as_ptr(),
                &3,
                VectorI32Allocator::index(&raw mut order, 1),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        213,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        FakeClock::set_time_and_wake_up_runner(501.0, runner);
        Semaphore::wait(task1_semaphore);
        DefaultWorkerThreadsTaskRunner::terminate(runner);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"3UL".as_ptr(),
                c"order.size()".as_ptr(),
                &3,
                &VectorI32Allocator::size(&raw const order),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        219,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"order[0]".as_ptr(),
                &2,
                VectorI32Allocator::index(&raw mut order, 0),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        220,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"order[1]".as_ptr(),
                &3,
                VectorI32Allocator::index(&raw mut order, 1),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        221,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"order[2]".as_ptr(),
                &1,
                VectorI32Allocator::index(&raw mut order, 2),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        222,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_POST_DELAYED_TASK_ORDER2_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_default_worker_threads_task_runner_unittest_post_delayed_task_order2_test_test_info() {
    *DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_POST_DELAYED_TASK_ORDER2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"DefaultWorkerThreadsTaskRunnerUnittest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"PostDelayedTaskOrder2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                176,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                176,
            ),
            UniquePtrDefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2Test>>(TestFactoryImplVtable::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2Test>::new_default_worker_threads_task_runner_unittest_post_delayed_task_order2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure {
    pub order: *mut VectorI32Allocator,
    pub task1_semaphore: *mut Semaphore,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        VectorI32Allocator::push_back_move_move((*this).order, 1);
        Semaphore::signal((*this).task1_semaphore);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2 {
    pub order: *mut VectorI32Allocator,
    pub task2_semaphore: *mut Semaphore,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        VectorI32Allocator::push_back_move_move((*this).order, 2);
        Semaphore::signal((*this).task2_semaphore);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3 {
    pub order: *mut VectorI32Allocator,
    pub task3_semaphore: *mut Semaphore,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        VectorI32Allocator::push_back_move_move((*this).order, 3);
        Semaphore::signal((*this).task3_semaphore);
    }
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_POST_DELAYED_TASK_ORDER2_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestVtable {
    pub destroy: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2Test),
    pub delete: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2Test),
    pub set_up: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2Test),
    pub tear_down: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2Test),
    pub test_body: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2Test),
    pub setup: unsafe fn(
        *mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_POST_DELAYED_TASK_ORDER2_TEST_VTABLE: rt::Const<(
    rt::VTable<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestVtable {
        destroy: DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2Test::destroy,
        delete: |p0| unsafe {
            DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure::call(this)
    }
}

impl Call for DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2::call(this)
    }
}

impl Call for DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3::call(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTest {
    pub base: Test,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTest {
    pub unsafe fn test_body(this: *mut Self) {
        FakeClock::set_time(0.0);
        rt::object!(
            runner = DefaultWorkerThreadsTaskRunner::construct(1, Some(FakeClock::time), ThreadPriority::Default)
        );
        rt::scoped!(VectorI32Allocator, order = VectorI32Allocator::new());
        rt::object!(task1_semaphore = Semaphore::construct(0));
        rt::object!(task2_semaphore = Semaphore::construct(0));
        rt::object!(task3_semaphore = Semaphore::construct(0));
        rt::scoped!(
            UniquePtrTestTask_2,
            task1 = make_unique_with_args_test_task::<
                DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure,
            >(&mut DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure {
                order: &raw mut order,
                task1_semaphore
            })
        );
        rt::scoped!(
            UniquePtrTestTask_2,
            task2 = make_unique_with_args_test_task::<
                DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2,
            >(&mut DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2 {
                order: &raw mut order,
                task2_semaphore
            })
        );
        rt::scoped!(
            UniquePtrTestTask_2,
            task3 = make_unique_with_args_test_task::<
                DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3,
            >(&mut DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3 {
                order: &raw mut order,
                task3_semaphore
            })
        );
        TaskRunner::post_task(
            runner as *mut TaskRunner,
            UniquePtrTask::from_unique_ptr::<UniquePtrTestTask_2, TestTask>(&raw mut task1),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_386_VALUE.p() }),
        );
        TaskRunner::post_delayed_task(
            runner as *mut TaskRunner,
            UniquePtrTask::from_unique_ptr::<UniquePtrTestTask_2, TestTask>(&raw mut task2),
            1e02,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_573_VALUE.p() }),
        );
        Semaphore::wait(task1_semaphore);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"1UL".as_ptr(),
                c"order.size()".as_ptr(),
                &1,
                &VectorI32Allocator::size(&raw const order),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        251,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"order[0]".as_ptr(),
                &1,
                VectorI32Allocator::index(&raw mut order, 0),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        252,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        DefaultWorkerThreadsTaskRunner::terminate(runner);
        FakeClock::set_time_and_wake_up_runner(201.0, runner);
        // OK, we can't actually prove that this never executes. But wait a bit at
        // least.
        let mut signalled = Semaphore::wait_for(task2_semaphore, &TimeDelta::from_milliseconds(100));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(signalled),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc"
                                .as_ptr(),
                            __size: 79,
                            _of: std::marker::PhantomData,
                        },
                        260,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"signalled".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"1UL".as_ptr(),
                c"order.size()".as_ptr(),
                &1,
                &VectorI32Allocator::size(&raw const order),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        261,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"order[0]".as_ptr(),
                &1,
                VectorI32Allocator::index(&raw mut order, 0),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        262,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        TaskRunner::post_task(
            runner as *mut TaskRunner,
            UniquePtrTask::from_unique_ptr::<UniquePtrTestTask_2, TestTask>(&raw mut task3),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_284_VALUE.p() }),
        );
        signalled = Semaphore::wait_for(task3_semaphore, &TimeDelta::from_milliseconds(100));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(signalled),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc"
                                .as_ptr(),
                            __size: 79,
                            _of: std::marker::PhantomData,
                        },
                        266,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"signalled".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"1UL".as_ptr(),
                c"order.size()".as_ptr(),
                &1,
                &VectorI32Allocator::size(&raw const order),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        267,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"order[0]".as_ptr(),
                &1,
                VectorI32Allocator::index(&raw mut order, 0),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                        268,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_POST_AFTER_TERMINATE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_default_worker_threads_task_runner_unittest_post_after_terminate_test_test_info() {
    *DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_POST_AFTER_TERMINATE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"DefaultWorkerThreadsTaskRunnerUnittest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"PostAfterTerminate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                225,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                225,
            ),
            UniquePtrDefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTest>,
                >(TestFactoryImplVtable::<
                    DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTest,
                >::new_default_worker_threads_task_runner_unittest_post_after_terminate_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure {
    pub order: *mut VectorI32Allocator,
    pub task1_semaphore: *mut Semaphore,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        VectorI32Allocator::push_back_move_move((*this).order, 1);
        Semaphore::signal((*this).task1_semaphore);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2 {
    pub order: *mut VectorI32Allocator,
    pub task2_semaphore: *mut Semaphore,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        VectorI32Allocator::push_back_move_move((*this).order, 2);
        Semaphore::signal((*this).task2_semaphore);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3 {
    pub order: *mut VectorI32Allocator,
    pub task3_semaphore: *mut Semaphore,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        VectorI32Allocator::push_back_move_move((*this).order, 3);
        Semaphore::signal((*this).task3_semaphore);
    }
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_POST_AFTER_TERMINATE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestVtable {
    pub destroy: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTest),
    pub delete: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTest),
    pub set_up: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTest),
    pub tear_down: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTest),
    pub test_body: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTest),
    pub setup: unsafe fn(
        *mut DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_POST_AFTER_TERMINATE_TEST_VTABLE: rt::Const<(
    rt::VTable<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestVtable {
        destroy: DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTest::destroy,
        delete: |p0| unsafe {
            DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure::call(this)
    }
}

impl Call for DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2::call(this)
    }
}

impl Call for DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3::call(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestNoIdleTasksTest {
    pub base: Test,
}

impl DefaultWorkerThreadsTaskRunnerUnittestNoIdleTasksTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            runner = DefaultWorkerThreadsTaskRunner::construct(1, Some(FakeClock::time), ThreadPriority::Default)
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DefaultWorkerThreadsTaskRunner::idle_tasks_enabled(
                        runner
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc"
                                .as_ptr(),
                            __size: 79,
                            _of: std::marker::PhantomData,
                        },
                        274,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"runner.IdleTasksEnabled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        DefaultWorkerThreadsTaskRunner::terminate(runner);
    }
}

pub static DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_NO_IDLE_TASKS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_default_worker_threads_task_runner_unittest_no_idle_tasks_test_test_info() {
    *DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_NO_IDLE_TASKS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDefaultWorkerThreadsTaskRunnerUnittestNoIdleTasksTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"DefaultWorkerThreadsTaskRunnerUnittest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"NoIdleTasks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                271,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".as_ptr(),
                271,
            ),
            UniquePtrDefaultWorkerThreadsTaskRunnerUnittestNoIdleTasksTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DefaultWorkerThreadsTaskRunnerUnittestNoIdleTasksTest>>(TestFactoryImplVtable::<DefaultWorkerThreadsTaskRunnerUnittestNoIdleTasksTest>::new_default_worker_threads_task_runner_unittest_no_idle_tasks_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DefaultWorkerThreadsTaskRunnerUnittestNoIdleTasksTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_NO_IDLE_TASKS_TEST_VTABLE.0.0.slots
            as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestNoIdleTasksTestVtable {
    pub destroy: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestNoIdleTasksTest),
    pub delete: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestNoIdleTasksTest),
    pub set_up: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestNoIdleTasksTest),
    pub tear_down: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestNoIdleTasksTest),
    pub test_body: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestNoIdleTasksTest),
    pub setup:
        unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestNoIdleTasksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_NO_IDLE_TASKS_TEST_VTABLE: rt::Const<(
    rt::VTable<DefaultWorkerThreadsTaskRunnerUnittestNoIdleTasksTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultWorkerThreadsTaskRunnerUnittestNoIdleTasksTestVtable {
        destroy: DefaultWorkerThreadsTaskRunnerUnittestNoIdleTasksTest::destroy,
        delete: |p0| unsafe {
            DefaultWorkerThreadsTaskRunnerUnittestNoIdleTasksTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DefaultWorkerThreadsTaskRunnerUnittestNoIdleTasksTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
