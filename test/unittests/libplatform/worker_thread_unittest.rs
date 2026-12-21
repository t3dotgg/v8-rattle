// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/libplatform/worker-thread-unittest.cc

use std::ptr;
use crate::include::v8_platform::Task;
use crate::lib::functional::function_6;
use crate::lib::memory::{
    UniquePtrMockTask, UniquePtrWorkerThreadTestBasicTest, UniquePtrWorkerThreadTestPostSingleTaskTest, allocator,
    default_delete, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::tuple::tuple_0;
use crate::src::libplatform::task_queue::TaskQueue;
use crate::src::libplatform::worker_thread::WorkerThread;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_nice_strict::StrictMock;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    FunctionMocker, InSequence, MockSpec,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::WithoutMatchers;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTask {
    pub base: Task,
    pub gmock00_run_22: FunctionMocker,
    pub gmock00_die_23: FunctionMocker,
}

rt::derives!(MockTask, base: Task);

impl MockTask {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<Task>().m() = Task::new();
        self.m().vptr = Ptr::new(rt::table!(MOCK_TASK_VTABLE));
        self.gmock00_run_22.construct_12();
        self.gmock00_die_23.construct_12();
    }

    /// See issue v8:8185
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MOCK_TASK_VTABLE));
        self.die();
        self.gmock00_die_23.destroy::<tuple_0, tuple_0, function_6>();
        self.gmock00_run_22.destroy::<tuple_0, tuple_0, function_6>();
        Task::destroy(self);
    }

    #[inline]
    pub unsafe fn run(&self) {
        self.gmock00_run_22.set_owner_and_name(self.p().cast(), c"Run".p());
        self.gmock00_run_22.invoke_fn();
    }

    #[inline]
    pub unsafe fn gmock_run(&self) -> MockSpec<tuple_0> {
        self.gmock00_run_22.register_owner(self.p().cast());
        self.gmock00_run_22.with_2()
    }

    #[inline]
    pub unsafe fn die(&self) {
        self.gmock00_die_23.set_owner_and_name(self.p().cast(), c"Die".p());
        self.gmock00_die_23.invoke_fn();
    }

    #[inline]
    pub unsafe fn gmock_die(&self) -> MockSpec<tuple_0> {
        self.gmock00_die_23.register_owner(self.p().cast());
        self.gmock00_die_23.with_2()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTaskVtable {
    pub destroy: unsafe fn(*mut MockTask),
    pub delete: unsafe fn(*mut MockTask),
    pub run: unsafe fn(*mut MockTask),
}

pub static MOCK_TASK_VTABLE: rt::Const<(rt::VTable<MockTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MockTaskVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
    },
},));

/// Needs to be in v8::platform due to block_until_queue_empty_for_testing
/// being private.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkerThreadTestPostSingleTaskTest {
    pub base: Test,
}

rt::derives!(WorkerThreadTestPostSingleTaskTest, base: Test);

impl WorkerThreadTestPostSingleTaskTest {
    pub unsafe fn test_body(&self) {
        rt::object!(queue = TaskQueue::construct());
        rt::object!(thread1 = WorkerThread::construct(queue));
        rt::object!(thread2 = WorkerThread::construct(queue));
        rt::object!(s = InSequence::construct());
        let p = rt::operator_new(size_of::<StrictMock<MockTask>>()).cast::<StrictMock<MockTask>>();
        p.construct();
        rt::scoped!(UniquePtrMockTask, task = UniquePtrMockTask::with_ptr(p));
        Ptr::to(&mut task.get().gmock_run())
            .call(WithoutMatchers::get(), Ptr::null())
            .internal_expected_at::<tuple_0, function_6>(
                c"../../test/unittests/libplatform/worker-thread-unittest.cc".p(),
                37,
                c"*task.get()".p(),
                c"Run()".p(),
            );
        Ptr::to(&mut task.get().gmock_die())
            .call(WithoutMatchers::get(), Ptr::null())
            .internal_expected_at::<tuple_0, function_6>(
                c"../../test/unittests/libplatform/worker-thread-unittest.cc".p(),
                38,
                c"*task.get()".p(),
                c"Die()".p(),
            );
        queue.append(unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(task.p()));
        // The next call should not time out.
        queue.block_until_queue_empty_for_testing();
        queue.terminate();
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WorkerThreadTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"PostSingleTask".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/libplatform/worker-thread-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    30,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/libplatform/worker-thread-unittest.cc".p(),
                30,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/libplatform/worker-thread-unittest.cc".p(),
                30,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWorkerThreadTestPostSingleTaskTest>(
                    TestFactoryImpl::<WorkerThreadTestPostSingleTaskTest>::new_worker_thread_test_post_single_task_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WorkerThreadTestPostSingleTaskTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WORKER_THREAD_TEST_POST_SINGLE_TASK_TEST_VTABLE));
        // Needs to be in v8::platform due to block_until_queue_empty_for_testing
        // being private.
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkerThreadTestPostSingleTaskTestVtable {
    pub destroy: unsafe fn(*mut WorkerThreadTestPostSingleTaskTest),
    pub delete: unsafe fn(*mut WorkerThreadTestPostSingleTaskTest),
    pub set_up: unsafe fn(*mut WorkerThreadTestPostSingleTaskTest),
    pub tear_down: unsafe fn(*mut WorkerThreadTestPostSingleTaskTest),
    pub test_body: unsafe fn(*mut WorkerThreadTestPostSingleTaskTest),
    pub setup: unsafe fn(*mut WorkerThreadTestPostSingleTaskTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORKER_THREAD_TEST_POST_SINGLE_TASK_TEST_VTABLE: rt::Const<(
    rt::VTable<WorkerThreadTestPostSingleTaskTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WorkerThreadTestPostSingleTaskTestVtable {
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
pub struct WorkerThreadTestBasicTest {
    pub base: Test,
}

rt::derives!(WorkerThreadTestBasicTest, base: Test);

impl WorkerThreadTestBasicTest {
    pub unsafe fn test_body(&self) {
        rt::object!(queue = TaskQueue::construct());
        for _ in 0..NUM_TASKS {
            rt::object!(s = InSequence::construct());
            let p = rt::operator_new(size_of::<StrictMock<MockTask>>()).cast::<StrictMock<MockTask>>();
            p.construct();
            rt::scoped!(UniquePtrMockTask, task = UniquePtrMockTask::with_ptr(p));
            Ptr::to(&mut task.get().gmock_run())
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<tuple_0, function_6>(
                    c"../../test/unittests/libplatform/worker-thread-unittest.cc".p(),
                    55,
                    c"*task.get()".p(),
                    c"Run()".p(),
                );
            Ptr::to(&mut task.get().gmock_die())
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<tuple_0, function_6>(
                    c"../../test/unittests/libplatform/worker-thread-unittest.cc".p(),
                    56,
                    c"*task.get()".p(),
                    c"Die()".p(),
                );
            queue.append(unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(task.p()));
        }
        rt::object!(thread1 = WorkerThread::construct(queue));
        rt::object!(thread2 = WorkerThread::construct(queue));
        // TaskQueue DCHECKS that it's empty in its destructor.
        queue.terminate();
    }
}

pub static WORKER_THREAD_TEST_BASIC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_worker_thread_test_basic_test_test_info() {
    *WORKER_THREAD_TEST_BASIC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WorkerThreadTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Basic".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/libplatform/worker-thread-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    48,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/libplatform/worker-thread-unittest.cc".p(),
                48,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/libplatform/worker-thread-unittest.cc".p(),
                48,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWorkerThreadTestBasicTest>(
                    TestFactoryImpl::<WorkerThreadTestBasicTest>::new_worker_thread_test_basic_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub const NUM_TASKS: usize = 10;

impl WorkerThreadTestBasicTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WORKER_THREAD_TEST_BASIC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkerThreadTestBasicTestVtable {
    pub destroy: unsafe fn(*mut WorkerThreadTestBasicTest),
    pub delete: unsafe fn(*mut WorkerThreadTestBasicTest),
    pub set_up: unsafe fn(*mut WorkerThreadTestBasicTest),
    pub tear_down: unsafe fn(*mut WorkerThreadTestBasicTest),
    pub test_body: unsafe fn(*mut WorkerThreadTestBasicTest),
    pub setup: unsafe fn(*mut WorkerThreadTestBasicTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORKER_THREAD_TEST_BASIC_TEST_VTABLE: rt::Const<(rt::VTable<WorkerThreadTestBasicTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WorkerThreadTestBasicTestVtable {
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
