// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc

use std::ptr;
use crate::imports::{getrlimit, setrlimit};
use crate::include::v8_platform::Task;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm;
use crate::lib::atomic::{
    AtomicBaseFalse, AtomicBool, MEMORY_ORDER_SEQ_CST, __atomic_base, __cxx_atomic_base_impl, atomic, atomic_2,
};
use crate::lib::functional::function_6;
use crate::lib::memory::{
    UniquePtrDefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTest,
    UniquePtrDefaultWorkerThreadsTaskRunnerUnittestNewThreadsCannotWriteCodeTest,
    UniquePtrDefaultWorkerThreadsTaskRunnerUnittestNoIdleTasksTest,
    UniquePtrDefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTest,
    UniquePtrDefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTest,
    UniquePtrDefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2Test,
    UniquePtrDefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTest,
    UniquePtrDefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTest,
    UniquePtrDefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTest,
    UniquePtrDefaultWorkerThreadsTaskRunnerUnittestPostWhileTerminatingTest,
    UniquePtrDefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTest, allocator, default_delete,
    make_unique, make_unique_with_args_test_task, unique_ptr,
};
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::vector::{VectorPostingThread, vector};
use crate::lib::x86_64_linux_gnu::bits::resource::{__RLIMIT_NPROC, rlimit};
use crate::src::base::platform::memory_protection_key::{MemoryProtectionKey, MemoryProtectionKeyPermission};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::{OS, Thread, ThreadOptions, ThreadPriority};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::{TimeConstants, TimeDelta, TimeTicks};
use crate::src::libplatform::default_worker_threads_task_runner::DefaultWorkerThreadsTaskRunner;
use crate::test_::unittests::copies::lib::memory::make_unique_posting_thread;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_105_VALUE, SOURCE_LOCATION_IMPL_166_VALUE, SOURCE_LOCATION_IMPL_231_VALUE,
    SOURCE_LOCATION_IMPL_233_VALUE, SOURCE_LOCATION_IMPL_281_VALUE, SOURCE_LOCATION_IMPL_282_VALUE,
    SOURCE_LOCATION_IMPL_301_VALUE, SOURCE_LOCATION_IMPL_303_VALUE, SOURCE_LOCATION_IMPL_309_VALUE,
    SOURCE_LOCATION_IMPL_315_VALUE, SOURCE_LOCATION_IMPL_323_VALUE, SOURCE_LOCATION_IMPL_374_VALUE,
    SOURCE_LOCATION_IMPL_376_VALUE, SOURCE_LOCATION_IMPL_392_VALUE, SOURCE_LOCATION_IMPL_39_VALUE,
    SOURCE_LOCATION_IMPL_416_VALUE, SOURCE_LOCATION_IMPL_495_VALUE, SOURCE_LOCATION_IMPL_498_VALUE,
    SOURCE_LOCATION_IMPL_542_VALUE, SOURCE_LOCATION_IMPL_546_VALUE, SOURCE_LOCATION_IMPL_551_VALUE,
    SOURCE_LOCATION_IMPL_55_VALUE, SOURCE_LOCATION_IMPL_566_VALUE, SOURCE_LOCATION_IMPL_573_VALUE,
    SOURCE_LOCATION_IMPL_592_VALUE, SOURCE_LOCATION_IMPL_63_VALUE,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_eq, assert_eq_2, assert_false, assert_true_2,
    expect_eq, expect_eq_2, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestTask {
    pub base: Task,
    pub f: function_6,
}

rt::derives!(TestTask, base: Task);

impl TestTask {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TestTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TEST_TASK_VTABLE));
        self.f.destroy();
        Task::destroy(self);
    }

    #[inline]
    pub unsafe fn new(f: Ptr<function_6>) -> Self {
        let mut this = Self { base: Task::new(), f: function_6::new_move(f) };
        this.vptr = Ptr::new(rt::table!(TEST_TASK_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn run(&self) { self.f.call(); }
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
    type_info: ptr::null(),
    slots: TestTaskVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
    },
},));

pub unsafe fn real_time() -> f64 {
    TimeTicks::now().to_internal_value() as f64 / TimeConstants::MICROSECONDS_PER_SECOND as f64
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTest {
    pub base: Test,
}

rt::derives!(DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTest, base: Test);

impl DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            runner = DefaultWorkerThreadsTaskRunner::construct(1, Some(real_time), ThreadPriority::Default, -1)
        );
        rt::scoped!(vector<i32, allocator<i32>>, order = vector::<i32, allocator<i32>>::new());
        rt::object!(semaphore = Semaphore::construct(0));
        rt::scoped!(unique_ptr<TestTask, default_delete<TestTask>>, task1 = make_unique_with_args_test_task(Ptr::to(&mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure { order: order.p() })));
        rt::scoped!(unique_ptr<TestTask, default_delete<TestTask>>, task2 = make_unique_with_args_test_task(Ptr::to(&mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2 { order: order.p() })));
        rt::scoped!(unique_ptr<TestTask, default_delete<TestTask>>, task3 = make_unique_with_args_test_task(Ptr::to(&mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3 { order: order.p(), semaphore })));
        runner.post_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(task1.p()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_551_VALUE.p() }),
        );
        runner.post_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(task2.p()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_303_VALUE.p() }),
        );
        runner.post_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(task3.p()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_376_VALUE.p() }),
        );
        semaphore.wait();
        runner.terminate();
        assert_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut order.size()),
            usize,
            usize,
            c"3UL",
            c"order.size()",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            62
        );
        assert_eq!(
            Ptr::to(&mut 1),
            order.index_mut(0),
            i32,
            i32,
            c"1",
            c"order[0]",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            63
        );
        assert_eq!(
            Ptr::to(&mut 2),
            order.index_mut(1),
            i32,
            i32,
            c"2",
            c"order[1]",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            64
        );
        assert_eq_2!(
            Ptr::to(&mut 3),
            order.index_mut(2),
            i32,
            i32,
            c"3",
            c"order[2]",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            65
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DefaultWorkerThreadsTaskRunnerUnittest".p(), rt::zeroed!(allocator<i8>))).0), c"PostTaskOrder".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 40)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".p(), 40), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".p(), 40), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTest>(TestFactoryImpl::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTest>::new_default_worker_threads_task_runner_unittest_post_task_order_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure {
    pub order: Ptr<vector<i32, allocator<i32>>>,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self) { self.order.push_back_move(1); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2 {
    pub order: Ptr<vector<i32, allocator<i32>>>,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(&self) { self.order.push_back_move(2); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3 {
    pub order: Ptr<vector<i32, allocator<i32>>>,
    pub semaphore: Ptr<Semaphore>,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3 {
    #[inline]
    pub unsafe fn call(&self) {
        self.order.push_back_move(3);
        self.semaphore.signal();
    }
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_POST_TASK_ORDER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestVtable {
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
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTest {
    pub base: Test,
}

rt::derives!(DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTest, base: Test);

impl DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            runner = DefaultWorkerThreadsTaskRunner::construct(4, Some(real_time), ThreadPriority::Default, -1)
        );
        rt::object!(vector_lock = Mutex::construct());
        rt::scoped!(vector<i32, allocator<i32>>, order = vector::<i32, allocator<i32>>::new());
        let mut count = atomic::<i32, __atomic_base<i32>>::from_value(0);
        rt::scoped!(unique_ptr<TestTask, default_delete<TestTask>>, task1 = make_unique_with_args_test_task(Ptr::to(&mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure { vector_lock, order: order.p(), count: count.p() })));
        rt::scoped!(unique_ptr<TestTask, default_delete<TestTask>>, task2 = make_unique_with_args_test_task(Ptr::to(&mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2 { vector_lock, order: order.p(), count: count.p() })));
        rt::scoped!(unique_ptr<TestTask, default_delete<TestTask>>, task3 = make_unique_with_args_test_task(Ptr::to(&mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3 { vector_lock, order: order.p(), count: count.p() })));
        rt::scoped!(unique_ptr<TestTask, default_delete<TestTask>>, task4 = make_unique_with_args_test_task(Ptr::to(&mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4 { vector_lock, order: order.p(), count: count.p() })));
        rt::scoped!(unique_ptr<TestTask, default_delete<TestTask>>, task5 = make_unique_with_args_test_task(Ptr::to(&mut DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5 { vector_lock, order: order.p(), count: count.p() })));
        runner.post_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(task1.p()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_231_VALUE.p() }),
        );
        runner.post_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(task2.p()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_105_VALUE.p() }),
        );
        runner.post_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(task3.p()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_592_VALUE.p() }),
        );
        runner.post_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(task4.p()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_301_VALUE.p() }),
        );
        runner.post_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(task5.p()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_546_VALUE.p() }),
        );
        // We can't observe any ordering when there are multiple worker threads. The
        // tasks are guaranteed to be dispatched to workers in the input order, but
        // the workers are different threads and can be scheduled arbitrarily. Just
        // check that all of the tasks were run once.
        while count.to_value() != 5 {}
        runner.terminate();
        assert_eq!(
            Ptr::to(&mut 5),
            Ptr::to(&mut order.size()),
            usize,
            usize,
            c"5UL",
            c"order.size()",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            115
        );
        assert_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut algorithm::count::<_, Ptr<i32>>(order.begin_mut(), order.end_mut(), Ptr::to(&mut 1))),
            i32,
            isize,
            c"1",
            c"std::count(order.begin(), order.end(), 1)",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            116
        );
        assert_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut algorithm::count::<_, Ptr<i32>>(order.begin_mut(), order.end_mut(), Ptr::to(&mut 2))),
            i32,
            isize,
            c"1",
            c"std::count(order.begin(), order.end(), 2)",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            117
        );
        assert_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut algorithm::count::<_, Ptr<i32>>(order.begin_mut(), order.end_mut(), Ptr::to(&mut 3))),
            i32,
            isize,
            c"1",
            c"std::count(order.begin(), order.end(), 3)",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            118
        );
        assert_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut algorithm::count::<_, Ptr<i32>>(order.begin_mut(), order.end_mut(), Ptr::to(&mut 4))),
            i32,
            isize,
            c"1",
            c"std::count(order.begin(), order.end(), 4)",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            119
        );
        assert_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut algorithm::count::<_, Ptr<i32>>(order.begin_mut(), order.end_mut(), Ptr::to(&mut 5))),
            i32,
            isize,
            c"1",
            c"std::count(order.begin(), order.end(), 5)",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            120
        );
    }
}

pub static DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_POST_TASK_ORDER_MULTIPLE_WORKERS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_default_worker_threads_task_runner_unittest_post_task_order_multiple_workers_test_test_info() {
    *DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_POST_TASK_ORDER_MULTIPLE_WORKERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DefaultWorkerThreadsTaskRunnerUnittest".p(), rt::zeroed!(allocator<i8>))).0), c"PostTaskOrderMultipleWorkers".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 68)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".p(), 68), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".p(), 68), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTest>(TestFactoryImpl::<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTest>::new_default_worker_threads_task_runner_unittest_post_task_order_multiple_workers_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure {
    pub vector_lock: Ptr<Mutex>,
    pub order: Ptr<vector<i32, allocator<i32>>>,
    pub count: Ptr<atomic<i32, __atomic_base<i32>>>,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self) {
        let _guard = rt::scoped(MutexGuard::new(self.vector_lock));
        self.order.push_back_move(1);
        self.count.post_inc(0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2 {
    pub vector_lock: Ptr<Mutex>,
    pub order: Ptr<vector<i32, allocator<i32>>>,
    pub count: Ptr<atomic<i32, __atomic_base<i32>>>,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(&self) {
        let _guard = rt::scoped(MutexGuard::new(self.vector_lock));
        self.order.push_back_move(2);
        self.count.post_inc(0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3 {
    pub vector_lock: Ptr<Mutex>,
    pub order: Ptr<vector<i32, allocator<i32>>>,
    pub count: Ptr<atomic<i32, __atomic_base<i32>>>,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3 {
    #[inline]
    pub unsafe fn call(&self) {
        let _guard = rt::scoped(MutexGuard::new(self.vector_lock));
        self.order.push_back_move(3);
        self.count.post_inc(0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4 {
    pub vector_lock: Ptr<Mutex>,
    pub order: Ptr<vector<i32, allocator<i32>>>,
    pub count: Ptr<atomic<i32, __atomic_base<i32>>>,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4 {
    #[inline]
    pub unsafe fn call(&self) {
        let _guard = rt::scoped(MutexGuard::new(self.vector_lock));
        self.order.push_back_move(4);
        self.count.post_inc(0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5 {
    pub vector_lock: Ptr<Mutex>,
    pub order: Ptr<vector<i32, allocator<i32>>>,
    pub count: Ptr<atomic<i32, __atomic_base<i32>>>,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5 {
    #[inline]
    pub unsafe fn call(&self) {
        let _guard = rt::scoped(MutexGuard::new(self.vector_lock));
        self.order.push_back_move(5);
        self.count.post_inc(0);
    }
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(
            DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_POST_TASK_ORDER_MULTIPLE_WORKERS_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestVtable {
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
pub struct FakeClock {
    pub _empty: u8,
}

impl FakeClock {
    #[inline]
    pub unsafe fn time() -> f64 { FAKE_CLOCK_TIME.p().load(MEMORY_ORDER_SEQ_CST) }

    #[inline]
    pub unsafe fn set_time(time: f64) { FAKE_CLOCK_TIME.p().store(time, MEMORY_ORDER_SEQ_CST); }

    #[inline]
    pub unsafe fn set_time_and_wake_up_runner(time: f64, runner: Ptr<DefaultWorkerThreadsTaskRunner>) {
        FAKE_CLOCK_TIME.p().store(time, MEMORY_ORDER_SEQ_CST);
        // post_task will cause the condition variable wait_for() call to be notified
        // early, rather than waiting for the real amount of time. wait_for() listens
        // to the system clock and not our FakeClock.
        runner.post_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_with_args_test_task(Ptr::to(&mut SetTimeAndWakeUpRunnerClosure {
                    _empty: 0,
                })))
                .0,
            )),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_39_VALUE.p() }),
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

rt::derives!(DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTest, base: Test);

impl DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTest {
    pub unsafe fn test_body(&self) {
        FakeClock::set_time(0.0);
        rt::object!(
            runner = DefaultWorkerThreadsTaskRunner::construct(1, Some(FakeClock::time), ThreadPriority::Default, -1)
        );
        rt::scoped!(vector<i32, allocator<i32>>, order = vector::<i32, allocator<i32>>::new());
        rt::object!(task1_semaphore = Semaphore::construct(0));
        rt::object!(task3_semaphore = Semaphore::construct(0));
        rt::scoped!(unique_ptr<TestTask, default_delete<TestTask>>, task1 = make_unique_with_args_test_task(Ptr::to(&mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure { order: order.p(), task1_semaphore })));
        rt::scoped!(unique_ptr<TestTask, default_delete<TestTask>>, task2 = make_unique_with_args_test_task(Ptr::to(&mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2 { order: order.p() })));
        rt::scoped!(unique_ptr<TestTask, default_delete<TestTask>>, task3 = make_unique_with_args_test_task(Ptr::to(&mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3 { order: order.p(), task3_semaphore })));
        runner.post_delayed_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(task1.p()),
            1e02,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_416_VALUE.p() }),
        );
        runner.post_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(task2.p()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_55_VALUE.p() }),
        );
        runner.post_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(task3.p()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_392_VALUE.p() }),
        );
        FakeClock::set_time_and_wake_up_runner(99.0, runner);
        task3_semaphore.wait();
        assert_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut order.size()),
            usize,
            usize,
            c"2UL",
            c"order.size()",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            168
        );
        assert_eq!(
            Ptr::to(&mut 2),
            order.index_mut(0),
            i32,
            i32,
            c"2",
            c"order[0]",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            169
        );
        assert_eq!(
            Ptr::to(&mut 3),
            order.index_mut(1),
            i32,
            i32,
            c"3",
            c"order[1]",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            170
        );
        FakeClock::set_time_and_wake_up_runner(101.0, runner);
        task1_semaphore.wait();
        runner.terminate();
        assert_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut order.size()),
            usize,
            usize,
            c"3UL",
            c"order.size()",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            176
        );
        assert_eq!(
            Ptr::to(&mut 2),
            order.index_mut(0),
            i32,
            i32,
            c"2",
            c"order[0]",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            177
        );
        assert_eq!(
            Ptr::to(&mut 3),
            order.index_mut(1),
            i32,
            i32,
            c"3",
            c"order[1]",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            178
        );
        assert_eq_2!(
            Ptr::to(&mut 1),
            order.index_mut(2),
            i32,
            i32,
            c"1",
            c"order[2]",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            179
        );
    }
}

pub static DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_POST_DELAYED_TASK_ORDER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_default_worker_threads_task_runner_unittest_post_delayed_task_order_test_test_info() {
    *DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_POST_DELAYED_TASK_ORDER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DefaultWorkerThreadsTaskRunnerUnittest".p(), rt::zeroed!(allocator<i8>))).0), c"PostDelayedTaskOrder".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 142)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".p(), 142), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".p(), 142), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTest>(TestFactoryImpl::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTest>::new_default_worker_threads_task_runner_unittest_post_delayed_task_order_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure {
    pub order: Ptr<vector<i32, allocator<i32>>>,
    pub task1_semaphore: Ptr<Semaphore>,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self) {
        self.order.push_back_move(1);
        self.task1_semaphore.signal();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2 {
    pub order: Ptr<vector<i32, allocator<i32>>>,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(&self) { self.order.push_back_move(2); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3 {
    pub order: Ptr<vector<i32, allocator<i32>>>,
    pub task3_semaphore: Ptr<Semaphore>,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3 {
    #[inline]
    pub unsafe fn call(&self) {
        self.order.push_back_move(3);
        self.task3_semaphore.signal();
    }
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_POST_DELAYED_TASK_ORDER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestVtable {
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
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2Test {
    pub base: Test,
}

rt::derives!(DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2Test, base: Test);

impl DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2Test {
    pub unsafe fn test_body(&self) {
        FakeClock::set_time(0.0);
        rt::object!(
            runner = DefaultWorkerThreadsTaskRunner::construct(1, Some(FakeClock::time), ThreadPriority::Default, -1)
        );
        rt::scoped!(vector<i32, allocator<i32>>, order = vector::<i32, allocator<i32>>::new());
        rt::object!(task1_semaphore = Semaphore::construct(0));
        rt::object!(task2_semaphore = Semaphore::construct(0));
        rt::object!(task3_semaphore = Semaphore::construct(0));
        rt::scoped!(unique_ptr<TestTask, default_delete<TestTask>>, task1 = make_unique_with_args_test_task(Ptr::to(&mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure { order: order.p(), task1_semaphore })));
        rt::scoped!(unique_ptr<TestTask, default_delete<TestTask>>, task2 = make_unique_with_args_test_task(Ptr::to(&mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2 { order: order.p(), task2_semaphore })));
        rt::scoped!(unique_ptr<TestTask, default_delete<TestTask>>, task3 = make_unique_with_args_test_task(Ptr::to(&mut DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3 { order: order.p(), task3_semaphore })));
        runner.post_delayed_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(task1.p()),
            5e02,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_281_VALUE.p() }),
        );
        runner.post_delayed_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(task2.p()),
            1e02,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_309_VALUE.p() }),
        );
        runner.post_delayed_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(task3.p()),
            2e02,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_282_VALUE.p() }),
        );
        FakeClock::set_time_and_wake_up_runner(101.0, runner);
        task2_semaphore.wait();
        assert_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut order.size()),
            usize,
            usize,
            c"1UL",
            c"order.size()",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            211
        );
        assert_eq!(
            Ptr::to(&mut 2),
            order.index_mut(0),
            i32,
            i32,
            c"2",
            c"order[0]",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            212
        );
        FakeClock::set_time_and_wake_up_runner(201.0, runner);
        task3_semaphore.wait();
        assert_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut order.size()),
            usize,
            usize,
            c"2UL",
            c"order.size()",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            217
        );
        assert_eq!(
            Ptr::to(&mut 2),
            order.index_mut(0),
            i32,
            i32,
            c"2",
            c"order[0]",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            218
        );
        assert_eq!(
            Ptr::to(&mut 3),
            order.index_mut(1),
            i32,
            i32,
            c"3",
            c"order[1]",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            219
        );
        FakeClock::set_time_and_wake_up_runner(501.0, runner);
        task1_semaphore.wait();
        runner.terminate();
        assert_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut order.size()),
            usize,
            usize,
            c"3UL",
            c"order.size()",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            225
        );
        assert_eq!(
            Ptr::to(&mut 2),
            order.index_mut(0),
            i32,
            i32,
            c"2",
            c"order[0]",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            226
        );
        assert_eq!(
            Ptr::to(&mut 3),
            order.index_mut(1),
            i32,
            i32,
            c"3",
            c"order[1]",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            227
        );
        assert_eq_2!(
            Ptr::to(&mut 1),
            order.index_mut(2),
            i32,
            i32,
            c"1",
            c"order[2]",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            228
        );
    }
}

pub static DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_POST_DELAYED_TASK_ORDER2_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_default_worker_threads_task_runner_unittest_post_delayed_task_order2_test_test_info() {
    *DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_POST_DELAYED_TASK_ORDER2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DefaultWorkerThreadsTaskRunnerUnittest".p(), rt::zeroed!(allocator<i8>))).0), c"PostDelayedTaskOrder2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 182)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".p(), 182), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".p(), 182), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2Test>(TestFactoryImpl::<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2Test>::new_default_worker_threads_task_runner_unittest_post_delayed_task_order2_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure {
    pub order: Ptr<vector<i32, allocator<i32>>>,
    pub task1_semaphore: Ptr<Semaphore>,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self) {
        self.order.push_back_move(1);
        self.task1_semaphore.signal();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2 {
    pub order: Ptr<vector<i32, allocator<i32>>>,
    pub task2_semaphore: Ptr<Semaphore>,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(&self) {
        self.order.push_back_move(2);
        self.task2_semaphore.signal();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3 {
    pub order: Ptr<vector<i32, allocator<i32>>>,
    pub task3_semaphore: Ptr<Semaphore>,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3 {
    #[inline]
    pub unsafe fn call(&self) {
        self.order.push_back_move(3);
        self.task3_semaphore.signal();
    }
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_POST_DELAYED_TASK_ORDER2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestVtable {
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
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTest {
    pub base: Test,
}

rt::derives!(DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTest, base: Test);

impl DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTest {
    pub unsafe fn test_body(&self) {
        FakeClock::set_time(0.0);
        rt::object!(
            runner = DefaultWorkerThreadsTaskRunner::construct(1, Some(FakeClock::time), ThreadPriority::Default, -1)
        );
        rt::scoped!(vector<i32, allocator<i32>>, order = vector::<i32, allocator<i32>>::new());
        rt::object!(task1_semaphore = Semaphore::construct(0));
        rt::object!(task2_semaphore = Semaphore::construct(0));
        rt::object!(task3_semaphore = Semaphore::construct(0));
        rt::scoped!(unique_ptr<TestTask, default_delete<TestTask>>, task1 = make_unique_with_args_test_task(Ptr::to(&mut DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure { order: order.p(), task1_semaphore })));
        rt::scoped!(unique_ptr<TestTask, default_delete<TestTask>>, task2 = make_unique_with_args_test_task(Ptr::to(&mut DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2 { order: order.p(), task2_semaphore })));
        rt::scoped!(unique_ptr<TestTask, default_delete<TestTask>>, task3 = make_unique_with_args_test_task(Ptr::to(&mut DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3 { order: order.p(), task3_semaphore })));
        runner.post_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(task1.p()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_63_VALUE.p() }),
        );
        runner.post_delayed_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(task2.p()),
            1e02,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_573_VALUE.p() }),
        );
        task1_semaphore.wait();
        assert_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut order.size()),
            usize,
            usize,
            c"1UL",
            c"order.size()",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            257
        );
        assert_eq!(
            Ptr::to(&mut 1),
            order.index_mut(0),
            i32,
            i32,
            c"1",
            c"order[0]",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            258
        );
        runner.terminate();
        FakeClock::set_time_and_wake_up_runner(201.0, runner);
        // OK, we can't actually prove that this never executes. But wait a bit at
        // least.
        let mut signalled = task2_semaphore.wait_for(Ptr::to(&mut TimeDelta::from_milliseconds(100)));
        assert_false!(
            signalled,
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            c"signalled",
            266
        );
        assert_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut order.size()),
            usize,
            usize,
            c"1UL",
            c"order.size()",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            267
        );
        assert_eq!(
            Ptr::to(&mut 1),
            order.index_mut(0),
            i32,
            i32,
            c"1",
            c"order[0]",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            268
        );
        runner.post_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(task3.p()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_566_VALUE.p() }),
        );
        signalled = task3_semaphore.wait_for(Ptr::to(&mut TimeDelta::from_milliseconds(100)));
        assert_false!(
            signalled,
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            c"signalled",
            272
        );
        assert_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut order.size()),
            usize,
            usize,
            c"1UL",
            c"order.size()",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            273
        );
        assert_eq_2!(
            Ptr::to(&mut 1),
            order.index_mut(0),
            i32,
            i32,
            c"1",
            c"order[0]",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            274
        );
    }
}

pub static DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_POST_AFTER_TERMINATE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_default_worker_threads_task_runner_unittest_post_after_terminate_test_test_info() {
    *DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_POST_AFTER_TERMINATE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DefaultWorkerThreadsTaskRunnerUnittest".p(), rt::zeroed!(allocator<i8>))).0), c"PostAfterTerminate".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 231)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".p(), 231), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".p(), 231), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTest>(TestFactoryImpl::<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTest>::new_default_worker_threads_task_runner_unittest_post_after_terminate_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure {
    pub order: Ptr<vector<i32, allocator<i32>>>,
    pub task1_semaphore: Ptr<Semaphore>,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self) {
        self.order.push_back_move(1);
        self.task1_semaphore.signal();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2 {
    pub order: Ptr<vector<i32, allocator<i32>>>,
    pub task2_semaphore: Ptr<Semaphore>,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(&self) {
        self.order.push_back_move(2);
        self.task2_semaphore.signal();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3 {
    pub order: Ptr<vector<i32, allocator<i32>>>,
    pub task3_semaphore: Ptr<Semaphore>,
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3 {
    #[inline]
    pub unsafe fn call(&self) {
        self.order.push_back_move(3);
        self.task3_semaphore.signal();
    }
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_POST_AFTER_TERMINATE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestVtable {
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
pub struct DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTest {
    pub base: Test,
}

rt::derives!(DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTest, base: Test);

impl DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTest {
    pub unsafe fn test_body(&self) {
        let threads: i32 = 4;
        rt::object!(
            runner =
                DefaultWorkerThreadsTaskRunner::construct(threads as u32, Some(real_time), ThreadPriority::Default, -1)
        );
        rt::object!(started = Semaphore::construct(0));
        rt::object!(finish = Semaphore::construct(0));
        rt::object!(finished = Semaphore::construct(0));
        // No task ends before all of them run.
        for _ in 0..threads {
            runner.post_task(
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(make_unique_with_args_test_task(Ptr::to(
                        &mut DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestTestBodyClosure {
                            started,
                            finish,
                            finished,
                        },
                    )))
                    .0,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_166_VALUE.p() }),
            );
        }
        for _ in 0..threads {
            started.wait();
        }
        // One more than there are threads waits for a free one.
        runner.post_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_with_args_test_task(Ptr::to(
                    &mut DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestTestBodyClosure_2 {
                        finished,
                    },
                )))
                .0,
            )),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_374_VALUE.p() }),
        );
        for _ in 0..threads {
            finish.signal();
        }
        for _ in 0..4i32 + 1 {
            finished.wait();
        }
        runner.terminate();
    }
}

pub static DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_STARTS_A_THREAD_FOR_EACH_BUSY_ONE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_default_worker_threads_task_runner_unittest_starts_a_thread_for_each_busy_one_test_test_info() {
    *DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_STARTS_A_THREAD_FOR_EACH_BUSY_ONE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DefaultWorkerThreadsTaskRunnerUnittest".p(), rt::zeroed!(allocator<i8>))).0), c"StartsAThreadForEachBusyOne".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 277)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".p(), 277), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".p(), 277), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTest>(TestFactoryImpl::<DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTest>::new_default_worker_threads_task_runner_unittest_starts_a_thread_for_each_busy_one_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestTestBodyClosure {
    pub started: Ptr<Semaphore>,
    pub finish: Ptr<Semaphore>,
    pub finished: Ptr<Semaphore>,
}

impl DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self) {
        self.started.signal();
        self.finish.wait();
        self.finished.signal();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestTestBodyClosure_2 {
    pub finished: Ptr<Semaphore>,
}

impl DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(&self) { self.finished.signal(); }
}

impl DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(
            DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_STARTS_A_THREAD_FOR_EACH_BUSY_ONE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestVtable {
    pub destroy: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTest),
    pub delete: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTest),
    pub set_up: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTest),
    pub tear_down: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTest),
    pub test_body: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTest),
    pub setup: unsafe fn(
        *mut DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_STARTS_A_THREAD_FOR_EACH_BUSY_ONE_TEST_VTABLE: rt::Const<(
    rt::VTable<DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestVtable {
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
pub struct DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTest {
    pub base: Test,
}

rt::derives!(DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTest, base: Test);

impl DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            runner = DefaultWorkerThreadsTaskRunner::construct(2, Some(real_time), ThreadPriority::Default, -1)
        );
        rt::object!(started = Semaphore::construct(0));
        rt::object!(finish = Semaphore::construct(0));
        rt::object!(finished = Semaphore::construct(0));
        // The thread that waits for the time of this task isn't woken by a task.
        runner.post_delayed_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_with_args_test_task(Ptr::to(
                    &mut DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestTestBodyClosure {
                        started,
                        finish,
                        finished,
                    },
                )))
                .0,
            )),
            0.01,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_315_VALUE.p() }),
        );
        started.wait();
        // While it is busy, others get the next task.
        runner.post_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_with_args_test_task(Ptr::to(
                    &mut DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestTestBodyClosure_2 {
                        finished,
                    },
                )))
                .0,
            )),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_542_VALUE.p() }),
        );
        expect_true!(
            finished.wait_for(Ptr::to(&mut TimeDelta::from_seconds(10))),
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            c"finished.WaitFor(base::TimeDelta::FromSeconds(10))",
            319
        );
        finish.signal();
        finished.wait();
        runner.terminate();
    }
}

pub static DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_DELAYED_TASK_IS_NO_IDLE_THREAD_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_default_worker_threads_task_runner_unittest_delayed_task_is_no_idle_thread_test_test_info() {
    *DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_DELAYED_TASK_IS_NO_IDLE_THREAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DefaultWorkerThreadsTaskRunnerUnittest".p(), rt::zeroed!(allocator<i8>))).0), c"DelayedTaskIsNoIdleThread".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 302)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".p(), 302), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".p(), 302), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTest>(TestFactoryImpl::<DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTest>::new_default_worker_threads_task_runner_unittest_delayed_task_is_no_idle_thread_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestTestBodyClosure {
    pub started: Ptr<Semaphore>,
    pub finish: Ptr<Semaphore>,
    pub finished: Ptr<Semaphore>,
}

impl DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self) {
        self.started.signal();
        self.finish.wait();
        self.finished.signal();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestTestBodyClosure_2 {
    pub finished: Ptr<Semaphore>,
}

impl DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(&self) { self.finished.signal(); }
}

impl DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(
            DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_DELAYED_TASK_IS_NO_IDLE_THREAD_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestVtable {
    pub destroy: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTest),
    pub delete: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTest),
    pub set_up: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTest),
    pub tear_down: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTest),
    pub test_body: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTest),
    pub setup: unsafe fn(
        *mut DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_DELAYED_TASK_IS_NO_IDLE_THREAD_TEST_VTABLE: rt::Const<(
    rt::VTable<DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestVtable {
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
pub struct DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTest {
    pub base: Test,
}

rt::derives!(DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTest, base: Test);

impl DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            runner = DefaultWorkerThreadsTaskRunner::construct(2, Some(real_time), ThreadPriority::Default, -1)
        );
        rt::object!(started = Semaphore::construct(0));
        rt::object!(finish = Semaphore::construct(0));
        rt::object!(finished = Semaphore::construct(0));
        runner.post_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_with_args_test_task(Ptr::to(
                    &mut DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestTestBodyClosure {
                        started,
                        finish,
                    },
                )))
                .0,
            )),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_495_VALUE.p() }),
        );
        started.wait();
        // The only thread is busy, and only root can start another one now.
        let mut before = rt::room!(rlimit);
        assert_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut getrlimit(__RLIMIT_NPROC as i32, before.p().raw())),
            i32,
            i32,
            c"0",
            c"getrlimit(__RLIMIT_NPROC, &before)",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            341
        );
        let mut none = before;
        none.rlim_cur = 0;
        assert_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut setrlimit(__RLIMIT_NPROC as i32, none.p().raw())),
            i32,
            i32,
            c"0",
            c"setrlimit(__RLIMIT_NPROC, &none)",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            344
        );
        runner.post_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_with_args_test_task(Ptr::to(
                    &mut DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestTestBodyClosure_2 { finished },
                )))
                .0,
            )),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_233_VALUE.p() }),
        );
        assert_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut setrlimit(__RLIMIT_NPROC as i32, before.p().raw())),
            i32,
            i32,
            c"0",
            c"setrlimit(__RLIMIT_NPROC, &before)",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            346
        );
        // So the first one does this task, too.
        finish.signal();
        expect_true!(
            finished.wait_for(Ptr::to(&mut TimeDelta::from_seconds(10))),
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            c"finished.WaitFor(base::TimeDelta::FromSeconds(10))",
            350
        );
        runner.terminate();
    }
}

pub static DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_NO_ROOM_FOR_ANOTHER_THREAD_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_default_worker_threads_task_runner_unittest_no_room_for_another_thread_test_test_info() {
    *DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_NO_ROOM_FOR_ANOTHER_THREAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DefaultWorkerThreadsTaskRunnerUnittest".p(), rt::zeroed!(allocator<i8>))).0), c"NoRoomForAnotherThread".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 327)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".p(), 327), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".p(), 327), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTest>(TestFactoryImpl::<DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTest>::new_default_worker_threads_task_runner_unittest_no_room_for_another_thread_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestTestBodyClosure {
    pub started: Ptr<Semaphore>,
    pub finish: Ptr<Semaphore>,
}

impl DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self) {
        self.started.signal();
        self.finish.wait();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestTestBodyClosure_2 {
    pub finished: Ptr<Semaphore>,
}

impl DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(&self) { self.finished.signal(); }
}

impl DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_NO_ROOM_FOR_ANOTHER_THREAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestVtable {
    pub destroy: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTest),
    pub delete: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTest),
    pub set_up: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTest),
    pub tear_down: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTest),
    pub test_body: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTest),
    pub setup: unsafe fn(
        *mut DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_NO_ROOM_FOR_ANOTHER_THREAD_TEST_VTABLE: rt::Const<(
    rt::VTable<DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestVtable {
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
pub struct DefaultWorkerThreadsTaskRunnerUnittestNewThreadsCannotWriteCodeTest {
    pub base: Test,
}

rt::derives!(DefaultWorkerThreadsTaskRunnerUnittestNewThreadsCannotWriteCodeTest, base: Test);

impl DefaultWorkerThreadsTaskRunnerUnittestNewThreadsCannotWriteCodeTest {
    pub unsafe fn test_body(&self) {
        if !MemoryProtectionKey::has_memory_protection_key_apis() || !MemoryProtectionKey::test_key_allocation() {
            {
                rt::object!(t = Message::construct());
                let a = t.shl_i8_array::<41>(Ptr::new(rt::literal(b"No memory protection keys on this system\0")));
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::Skip,
                        c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".p(),
                        360,
                        Ptr::new(rt::EMPTY.as_ptr())
                    )
                );
                t_2.assign(a);
            }
            return;
        }
        let key = MemoryProtectionKey::allocate_key();
        MemoryProtectionKey::set_permissions_for_key(key, MemoryProtectionKeyPermission::NoRestrictions);
        rt::object!(
            runner = DefaultWorkerThreadsTaskRunner::construct(1, Some(real_time), ThreadPriority::Default, key)
        );
        rt::object!(semaphore = Semaphore::construct(0));
        let mut permission = MemoryProtectionKeyPermission::NoRestrictions;
        runner.post_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_with_args_test_task(Ptr::to(
                    &mut DefaultWorkerThreadsTaskRunnerUnittestNewThreadsCannotWriteCodeTestTestBodyClosure {
                        permission: permission.p(),
                        key: key.p(),
                        semaphore,
                    },
                )))
                .0,
            )),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_498_VALUE.p() }),
        );
        semaphore.wait();
        expect_eq!(
            Ptr::to(&mut MemoryProtectionKeyPermission::DisableWrite),
            permission.p(),
            MemoryProtectionKeyPermission,
            MemoryProtectionKeyPermission,
            c"base::MemoryProtectionKey::kDisableWrite",
            c"permission",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            376
        );
        // The thread that posts keeps its own.
        expect_eq!(
            Ptr::to(&mut MemoryProtectionKeyPermission::NoRestrictions),
            Ptr::to(&mut MemoryProtectionKey::get_key_permission(key)),
            MemoryProtectionKeyPermission,
            MemoryProtectionKeyPermission,
            c"base::MemoryProtectionKey::kNoRestrictions",
            c"base::MemoryProtectionKey::GetKeyPermission(key)",
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            379
        );
        runner.terminate();
        MemoryProtectionKey::free_key(key);
    }
}

pub static DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_NEW_THREADS_CANNOT_WRITE_CODE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_default_worker_threads_task_runner_unittest_new_threads_cannot_write_code_test_test_info() {
    *DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_NEW_THREADS_CANNOT_WRITE_CODE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DefaultWorkerThreadsTaskRunnerUnittest".p(), rt::zeroed!(allocator<i8>))).0), c"NewThreadsCannotWriteCode".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 357)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".p(), 357), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".p(), 357), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDefaultWorkerThreadsTaskRunnerUnittestNewThreadsCannotWriteCodeTest>(TestFactoryImpl::<DefaultWorkerThreadsTaskRunnerUnittestNewThreadsCannotWriteCodeTest>::new_default_worker_threads_task_runner_unittest_new_threads_cannot_write_code_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestNewThreadsCannotWriteCodeTestTestBodyClosure {
    pub permission: Ptr<MemoryProtectionKeyPermission>,
    pub key: Ptr<i32>,
    pub semaphore: Ptr<Semaphore>,
}

impl DefaultWorkerThreadsTaskRunnerUnittestNewThreadsCannotWriteCodeTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self) {
        *self.permission.m() = MemoryProtectionKey::get_key_permission(*self.key);
        self.semaphore.signal();
    }
}

impl DefaultWorkerThreadsTaskRunnerUnittestNewThreadsCannotWriteCodeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_NEW_THREADS_CANNOT_WRITE_CODE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestNewThreadsCannotWriteCodeTestVtable {
    pub destroy: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestNewThreadsCannotWriteCodeTest),
    pub delete: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestNewThreadsCannotWriteCodeTest),
    pub set_up: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestNewThreadsCannotWriteCodeTest),
    pub tear_down: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestNewThreadsCannotWriteCodeTest),
    pub test_body: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestNewThreadsCannotWriteCodeTest),
    pub setup: unsafe fn(
        *mut DefaultWorkerThreadsTaskRunnerUnittestNewThreadsCannotWriteCodeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_NEW_THREADS_CANNOT_WRITE_CODE_TEST_VTABLE: rt::Const<(
    rt::VTable<DefaultWorkerThreadsTaskRunnerUnittestNewThreadsCannotWriteCodeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DefaultWorkerThreadsTaskRunnerUnittestNewThreadsCannotWriteCodeTestVtable {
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
pub struct PostingThread {
    pub base: Thread,
    pub runner: Ptr<DefaultWorkerThreadsTaskRunner>,
    pub tasks_run: Ptr<atomic<i32, __atomic_base<i32>>>,
    pub stop: Ptr<AtomicBool>,
}

rt::derives!(PostingThread, base: Thread);

impl PostingThread {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<PostingThreadVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        runner: Ptr<DefaultWorkerThreadsTaskRunner>,
        tasks_run: Ptr<atomic<i32, __atomic_base<i32>>>,
        stop: Ptr<AtomicBool>,
    ) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"PostingThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(POSTING_THREAD_VTABLE));
        self.m().runner = runner;
        self.m().tasks_run = tasks_run;
        self.m().stop = stop;
    }

    #[inline]
    pub unsafe fn run(&self) {
        while !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&*self.stop, MEMORY_ORDER_SEQ_CST) {
            self.runner.post_task(
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(make_unique_with_args_test_task(Ptr::to(&mut PostingThreadRunClosure {
                        this_: self.p(),
                    })))
                    .0,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_323_VALUE.p() }),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PostingThreadRunClosure {
    pub this_: Ptr<PostingThread>,
}

impl PostingThreadRunClosure {
    #[inline]
    pub unsafe fn call(&self) { self.this_.tasks_run.fetch_add(1, MEMORY_ORDER_SEQ_CST); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PostingThreadVtable {
    pub destroy: unsafe fn(*mut PostingThread),
    pub delete: unsafe fn(*mut PostingThread),
    pub run: unsafe fn(*mut PostingThread),
    pub notify_started_and_dispatch: unsafe fn(*mut PostingThread),
    pub dispatch: unsafe fn(*mut PostingThread),
}

pub static POSTING_THREAD_VTABLE: rt::Const<(rt::VTable<PostingThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PostingThreadVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostWhileTerminatingTest {
    pub base: Test,
}

rt::derives!(DefaultWorkerThreadsTaskRunnerUnittestPostWhileTerminatingTest, base: Test);

impl DefaultWorkerThreadsTaskRunnerUnittestPostWhileTerminatingTest {
    pub unsafe fn test_body(&self) {
        // Whoever posts a task may be about to notify a worker thread while the
        // runner is terminated.
        for _ in 0..20i32 {
            rt::object!(
                runner = DefaultWorkerThreadsTaskRunner::construct(4, Some(real_time), ThreadPriority::Default, -1)
            );
            let mut tasks_run = atomic::<i32, __atomic_base<i32>>::from_value(0);
            let mut stop = AtomicBool::from_value(false);
            rt::scoped!(VectorPostingThread, threads = VectorPostingThread::new());
            for _ in 0..4i32 {
                threads
                    .push_back(Ptr::to(&mut rt::scoped(make_unique_posting_thread(runner, tasks_run.p(), stop.p())).0));
                assert_true_2!(
                    threads.back_mut().start(),
                    c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
                    c"threads.back()->Start()",
                    419
                );
            }
            while tasks_run.load(MEMORY_ORDER_SEQ_CST) < 100 {
                OS::sleep(TimeDelta::from_microseconds(100));
            }
            runner.terminate();
            let tasks_run_at_end = tasks_run.load(MEMORY_ORDER_SEQ_CST);
            OS::sleep(TimeDelta::from_microseconds(100));
            AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&stop, true, MEMORY_ORDER_SEQ_CST);
            for thread in rt::each(threads.begin_mut().__i, threads.end_mut().__i) {
                thread.join();
            }
            expect_eq_2!(
                tasks_run_at_end.p(),
                Ptr::to(&mut tasks_run.load(MEMORY_ORDER_SEQ_CST)),
                i32,
                i32,
                c"tasks_run_at_end",
                c"tasks_run.load()",
                c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
                429
            );
        }
    }
}

pub static DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_POST_WHILE_TERMINATING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_default_worker_threads_task_runner_unittest_post_while_terminating_test_test_info() {
    *DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_POST_WHILE_TERMINATING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DefaultWorkerThreadsTaskRunnerUnittest".p(), rt::zeroed!(allocator<i8>))).0), c"PostWhileTerminating".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 408)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".p(), 408), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".p(), 408), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDefaultWorkerThreadsTaskRunnerUnittestPostWhileTerminatingTest>(TestFactoryImpl::<DefaultWorkerThreadsTaskRunnerUnittestPostWhileTerminatingTest>::new_default_worker_threads_task_runner_unittest_post_while_terminating_test())).0).release().cast())
    };
}

impl DefaultWorkerThreadsTaskRunnerUnittestPostWhileTerminatingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_POST_WHILE_TERMINATING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerUnittestPostWhileTerminatingTestVtable {
    pub destroy: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestPostWhileTerminatingTest),
    pub delete: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestPostWhileTerminatingTest),
    pub set_up: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestPostWhileTerminatingTest),
    pub tear_down: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestPostWhileTerminatingTest),
    pub test_body: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerUnittestPostWhileTerminatingTest),
    pub setup: unsafe fn(
        *mut DefaultWorkerThreadsTaskRunnerUnittestPostWhileTerminatingTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_POST_WHILE_TERMINATING_TEST_VTABLE: rt::Const<(
    rt::VTable<DefaultWorkerThreadsTaskRunnerUnittestPostWhileTerminatingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DefaultWorkerThreadsTaskRunnerUnittestPostWhileTerminatingTestVtable {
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
pub struct DefaultWorkerThreadsTaskRunnerUnittestNoIdleTasksTest {
    pub base: Test,
}

rt::derives!(DefaultWorkerThreadsTaskRunnerUnittestNoIdleTasksTest, base: Test);

impl DefaultWorkerThreadsTaskRunnerUnittestNoIdleTasksTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            runner = DefaultWorkerThreadsTaskRunner::construct(1, Some(FakeClock::time), ThreadPriority::Default, -1)
        );
        assert_false!(
            runner.idle_tasks_enabled(),
            c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc",
            c"runner.IdleTasksEnabled()",
            436
        );
        runner.terminate();
    }
}

pub static DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_NO_IDLE_TASKS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_default_worker_threads_task_runner_unittest_no_idle_tasks_test_test_info() {
    *DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_NO_IDLE_TASKS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DefaultWorkerThreadsTaskRunnerUnittest".p(), rt::zeroed!(allocator<i8>))).0), c"NoIdleTasks".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 433)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".p(), 433), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/default-worker-threads-task-runner-unittest.cc".p(), 433), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDefaultWorkerThreadsTaskRunnerUnittestNoIdleTasksTest>(TestFactoryImpl::<DefaultWorkerThreadsTaskRunnerUnittestNoIdleTasksTest>::new_default_worker_threads_task_runner_unittest_no_idle_tasks_test())).0).release().cast())
    };
}

impl DefaultWorkerThreadsTaskRunnerUnittestNoIdleTasksTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_WORKER_THREADS_TASK_RUNNER_UNITTEST_NO_IDLE_TASKS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: DefaultWorkerThreadsTaskRunnerUnittestNoIdleTasksTestVtable {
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
