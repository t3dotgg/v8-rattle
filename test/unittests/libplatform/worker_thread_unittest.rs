// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/libplatform/worker-thread-unittest.cc

use crate::include::v8_platform::Task;
use crate::lib::functional::function_6;
use crate::lib::memory::{
    UniquePtrMockTask, UniquePtrTask, UniquePtrWorkerThreadTestBasicTest, UniquePtrWorkerThreadTestPostSingleTaskTest,
    allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::lib::tuple::tuple_5;
use crate::src::libplatform::task_queue::TaskQueue;
use crate::src::libplatform::worker_thread::WorkerThread;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_nice_strict::StrictMock;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    FunctionMocker, InSequence, MockSpec, UntypedFunctionMockerBase,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::WithoutMatchers;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTask {
    pub base: Task,
    pub gmock00_run_22: FunctionMocker,
    pub gmock00_die_23: FunctionMocker,
}

impl MockTask {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut Task) = Task::new();
        (*this).base.vptr = &raw const MOCK_TASK_VTABLE.0.0.slots as *const rt::Table;
        FunctionMocker::construct_12(&raw mut (*this).gmock00_run_22);
        FunctionMocker::construct_12(&raw mut (*this).gmock00_die_23);
    }

    /// See issue v8:8185
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MOCK_TASK_VTABLE.0.0.slots as *const rt::Table;
        Self::die(this);
        FunctionMocker::destroy_12(&raw mut (*this).gmock00_die_23);
        FunctionMocker::destroy_12(&raw mut (*this).gmock00_run_22);
        Task::destroy(this as *mut Task);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock00_run_22.base,
            this as *const rt::c_void,
            c"Run".as_ptr(),
        );
        FunctionMocker::invoke_fn(&raw mut (*this).gmock00_run_22);
    }

    #[inline]
    pub unsafe fn gmock_run(this: *mut Self) -> MockSpec<tuple_5> {
        UntypedFunctionMockerBase::register_owner(&raw mut (*this).gmock00_run_22.base, this as *const rt::c_void);
        FunctionMocker::with_2(&raw mut (*this).gmock00_run_22)
    }

    #[inline]
    pub unsafe fn die(this: *mut Self) {
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock00_die_23.base,
            this as *const rt::c_void,
            c"Die".as_ptr(),
        );
        FunctionMocker::invoke_fn(&raw mut (*this).gmock00_die_23);
    }

    #[inline]
    pub unsafe fn gmock_die(this: *mut Self) -> MockSpec<tuple_5> {
        UntypedFunctionMockerBase::register_owner(&raw mut (*this).gmock00_die_23.base, this as *const rt::c_void);
        FunctionMocker::with_2(&raw mut (*this).gmock00_die_23)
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
    type_info: std::ptr::null(),
    slots: MockTaskVtable {
        destroy: MockTask::destroy,
        delete: |p0| unsafe {
            MockTask::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: MockTask::run,
    },
},));

/// Needs to be in v8::platform due to block_until_queue_empty_for_testing
/// being private.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkerThreadTestPostSingleTaskTest {
    pub base: Test,
}

impl WorkerThreadTestPostSingleTaskTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(queue = TaskQueue::construct());
        rt::object!(thread1 = WorkerThread::construct(queue));
        rt::object!(thread2 = WorkerThread::construct(queue));
        rt::object!(s = InSequence::construct());
        let p = rt::operator_new(size_of::<StrictMock<MockTask>>()) as *mut StrictMock<MockTask>;
        StrictMock::<MockTask>::construct(p);
        rt::scoped!(UniquePtrMockTask, task = UniquePtrMockTask::with_p(p));
        MockSpec::<tuple_5>::internal_expected_at::<tuple_5, function_6>(
            MockSpec::<tuple_5>::call(
                &mut MockTask::gmock_run(task.get() as *mut MockTask),
                WithoutMatchers::get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/worker-thread-unittest.cc".as_ptr(),
            37,
            c"*task.get()".as_ptr(),
            c"Run()".as_ptr(),
        );
        MockSpec::<tuple_5>::internal_expected_at::<tuple_5, function_6>(
            MockSpec::<tuple_5>::call(
                &mut MockTask::gmock_die(task.get() as *mut MockTask),
                WithoutMatchers::get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/worker-thread-unittest.cc".as_ptr(),
            38,
            c"*task.get()".as_ptr(),
            c"Die()".as_ptr(),
        );
        TaskQueue::append(
            queue,
            UniquePtrTask::from_unique_ptr::<UniquePtrMockTask, StrictMock<MockTask>>(&raw mut task),
        );
        // The next call should not time out.
        TaskQueue::block_until_queue_empty_for_testing(queue);
        TaskQueue::terminate(queue);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWorkerThreadTestPostSingleTaskTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WorkerThreadTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PostSingleTask".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/libplatform/worker-thread-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    30,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/libplatform/worker-thread-unittest.cc".as_ptr(),
                30,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/libplatform/worker-thread-unittest.cc".as_ptr(),
                30,
            ),
            UniquePtrWorkerThreadTestPostSingleTaskTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WorkerThreadTestPostSingleTaskTest>>(TestFactoryImplVtable::<WorkerThreadTestPostSingleTaskTest>::new_worker_thread_test_post_single_task_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WorkerThreadTestPostSingleTaskTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const WORKER_THREAD_TEST_POST_SINGLE_TASK_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Needs to be in v8::platform due to block_until_queue_empty_for_testing
        // being private.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: WorkerThreadTestPostSingleTaskTestVtable {
        destroy: WorkerThreadTestPostSingleTaskTest::destroy,
        delete: |p0| unsafe {
            WorkerThreadTestPostSingleTaskTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WorkerThreadTestPostSingleTaskTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkerThreadTestBasicTest {
    pub base: Test,
}

impl WorkerThreadTestBasicTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(queue = TaskQueue::construct());
        for _ in 0..NUM_TASKS {
            rt::object!(s = InSequence::construct());
            let p = rt::operator_new(size_of::<StrictMock<MockTask>>()) as *mut StrictMock<MockTask>;
            StrictMock::<MockTask>::construct(p);
            rt::scoped!(UniquePtrMockTask, task = UniquePtrMockTask::with_p(p));
            MockSpec::<tuple_5>::internal_expected_at::<tuple_5, function_6>(
                MockSpec::<tuple_5>::call(
                    &mut MockTask::gmock_run(task.get() as *mut MockTask),
                    WithoutMatchers::get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/libplatform/worker-thread-unittest.cc".as_ptr(),
                55,
                c"*task.get()".as_ptr(),
                c"Run()".as_ptr(),
            );
            MockSpec::<tuple_5>::internal_expected_at::<tuple_5, function_6>(
                MockSpec::<tuple_5>::call(
                    &mut MockTask::gmock_die(task.get() as *mut MockTask),
                    WithoutMatchers::get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/libplatform/worker-thread-unittest.cc".as_ptr(),
                56,
                c"*task.get()".as_ptr(),
                c"Die()".as_ptr(),
            );
            TaskQueue::append(
                queue,
                UniquePtrTask::from_unique_ptr::<UniquePtrMockTask, StrictMock<MockTask>>(&raw mut task),
            );
        }
        rt::object!(thread1 = WorkerThread::construct(queue));
        rt::object!(thread2 = WorkerThread::construct(queue));
        // TaskQueue DCHECKS that it's empty in its destructor.
        TaskQueue::terminate(queue);
    }
}

pub static WORKER_THREAD_TEST_BASIC_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_worker_thread_test_basic_test_test_info() {
    *WORKER_THREAD_TEST_BASIC_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrWorkerThreadTestBasicTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"WorkerThreadTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"Basic".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/libplatform/worker-thread-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        48,
                    );
                    t_2.live()
                },
                get_test_type_id(),
                SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                    c"../../test/unittests/libplatform/worker-thread-unittest.cc".as_ptr(),
                    48,
                ),
                SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                    c"../../test/unittests/libplatform/worker-thread-unittest.cc".as_ptr(),
                    48,
                ),
                UniquePtrWorkerThreadTestBasicTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<WorkerThreadTestBasicTest>>(
                        TestFactoryImplVtable::<WorkerThreadTestBasicTest>::new_worker_thread_test_basic_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

pub const NUM_TASKS: usize = 10;

impl WorkerThreadTestBasicTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const WORKER_THREAD_TEST_BASIC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: WorkerThreadTestBasicTestVtable {
            destroy: WorkerThreadTestBasicTest::destroy,
            delete: |p0| unsafe {
                WorkerThreadTestBasicTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WorkerThreadTestBasicTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
