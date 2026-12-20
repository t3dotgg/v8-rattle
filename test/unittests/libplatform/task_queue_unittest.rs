// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/libplatform/task-queue-unittest.cc

use crate::include::v8_platform::Task;
use crate::lib::functional::function_6;
use crate::lib::memory::{
    UniquePtrTaskQueueTestBasicTest, UniquePtrTaskQueueTestTerminateMultipleReadersTest, allocator, default_delete,
    make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::tuple::tuple_0;
use crate::src::base::logging::check;
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::libplatform::task_queue::TaskQueue;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    IsNullMatcher, PredicateFormatterFromMatcher, is_null, make_predicate_formatter_from_matcher_2,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    FunctionMocker, UntypedFunctionMockerBase,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTask {
    pub base: Task,
    pub gmock00_run_21: FunctionMocker,
}

impl MockTask {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut Task) = Task::new();
        (*this).base.vptr = rt::table!(MOCK_TASK_VTABLE);
        FunctionMocker::construct_12(&raw mut (*this).gmock00_run_21);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(MOCK_TASK_VTABLE);
        FunctionMocker::destroy::<tuple_0, tuple_0, function_6>(&raw mut (*this).gmock00_run_21);
        Task::destroy(this as *mut Task);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock00_run_21.base,
            this as *const rt::c_void,
            c"Run".as_ptr(),
        );
        FunctionMocker::invoke_fn(&raw mut (*this).gmock00_run_21);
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskQueueThread {
    pub base: Thread,
    pub queue: *mut TaskQueue,
}

impl TaskQueueThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, queue: *mut TaskQueue) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"libplatform TaskQueueThread".as_ptr(), 0));
        (*this).base.vptr = rt::table!(TASK_QUEUE_THREAD_VTABLE);
        (*this).queue = queue;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<PolymorphicMatcher<IsNullMatcher>>::call::<
                unique_ptr<Task, default_delete<Task>>,
                PolymorphicMatcher<IsNullMatcher>,
                0,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<IsNullMatcher>>(is_null()),
                c"queue_->GetNext()".as_ptr(),
                &rt::scoped(TaskQueue::get_next((*this).queue)).0,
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
                        c"../../test/unittests/libplatform/task-queue-unittest.cc".as_ptr(),
                        30,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskQueueThreadVtable {
    pub destroy: unsafe fn(*mut TaskQueueThread),
    pub delete: unsafe fn(*mut TaskQueueThread),
    pub run: unsafe fn(*mut TaskQueueThread),
    pub notify_started_and_dispatch: unsafe fn(*mut TaskQueueThread),
    pub dispatch: unsafe fn(*mut TaskQueueThread),
}

impl rt::Destroy for TaskQueueThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut TaskQueueThread) { TaskQueueThread::destroy(this) }
}

pub static TASK_QUEUE_THREAD_VTABLE: rt::Const<(rt::VTable<TaskQueueThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TaskQueueThreadVtable {
        destroy: TaskQueueThread::destroy,
        delete: |p0| unsafe {
            TaskQueueThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: TaskQueueThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskQueueTestBasicTest {
    pub base: Test,
}

impl TaskQueueTestBasicTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(queue = TaskQueue::construct());
        let p = rt::operator_new(size_of::<MockTask>()) as *mut MockTask;
        *p = rt::zeroed!(MockTask);
        MockTask::construct(p);
        rt::scoped!(unique_ptr<Task, default_delete<Task>>, task = unique_ptr::<Task, default_delete<Task>>::with_p(p as *mut Task));
        let ptr = task.get();
        TaskQueue::append(queue, unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut task));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Task, *mut Task>(
                &raw mut gtest_ar,
                c"ptr".as_ptr(),
                c"queue.GetNext().get()".as_ptr(),
                &raw const ptr,
                &rt::scoped(TaskQueue::get_next(queue)).0.get(),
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
                        c"../../test/unittests/libplatform/task-queue-unittest.cc".as_ptr(),
                        44,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        TaskQueue::terminate(queue);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<PolymorphicMatcher<IsNullMatcher>>::call::<
                unique_ptr<Task, default_delete<Task>>,
                PolymorphicMatcher<IsNullMatcher>,
                0,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<IsNullMatcher>>(is_null()),
                c"queue.GetNext()".as_ptr(),
                &rt::scoped(TaskQueue::get_next(queue)).0,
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
                        c"../../test/unittests/libplatform/task-queue-unittest.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TaskQueueTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Basic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/libplatform/task-queue-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                39,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/libplatform/task-queue-unittest.cc".as_ptr(),
                39,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/libplatform/task-queue-unittest.cc".as_ptr(),
                39,
            ),
            UniquePtrTaskQueueTestBasicTest::release(
                &mut rt::scoped(
                    make_unique::<TestFactoryImpl<TaskQueueTestBasicTest>, UniquePtrTaskQueueTestBasicTest>(
                        TestFactoryImpl::<TaskQueueTestBasicTest>::new_task_queue_test_basic_test(),
                    ),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TaskQueueTestBasicTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TASK_QUEUE_TEST_BASIC_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskQueueTestBasicTestVtable {
    pub destroy: unsafe fn(*mut TaskQueueTestBasicTest),
    pub delete: unsafe fn(*mut TaskQueueTestBasicTest),
    pub set_up: unsafe fn(*mut TaskQueueTestBasicTest),
    pub tear_down: unsafe fn(*mut TaskQueueTestBasicTest),
    pub test_body: unsafe fn(*mut TaskQueueTestBasicTest),
    pub setup: unsafe fn(*mut TaskQueueTestBasicTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TASK_QUEUE_TEST_BASIC_TEST_VTABLE: rt::Const<(rt::VTable<TaskQueueTestBasicTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TaskQueueTestBasicTestVtable {
            destroy: TaskQueueTestBasicTest::destroy,
            delete: |p0| unsafe {
                TaskQueueTestBasicTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TaskQueueTestBasicTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskQueueTestTerminateMultipleReadersTest {
    pub base: Test,
}

impl TaskQueueTestTerminateMultipleReadersTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(queue = TaskQueue::construct());
        rt::object!(thread1 = TaskQueueThread::construct(queue));
        rt::object!(thread2 = TaskQueueThread::construct(queue));
        check!(Thread::start(thread1 as *mut Thread), c"thread1.Start()");
        check!(Thread::start(thread2 as *mut Thread), c"thread2.Start()");
        TaskQueue::terminate(queue);
        Thread::join(thread1 as *mut Thread);
        Thread::join(thread2 as *mut Thread);
    }
}

pub static TASK_QUEUE_TEST_TERMINATE_MULTIPLE_READERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_task_queue_test_terminate_multiple_readers_test_test_info() {
    *TASK_QUEUE_TEST_TERMINATE_MULTIPLE_READERS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TaskQueueTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TerminateMultipleReaders".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/libplatform/task-queue-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 50)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/task-queue-unittest.cc".as_ptr(), 50), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/task-queue-unittest.cc".as_ptr(), 50), UniquePtrTaskQueueTestTerminateMultipleReadersTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TaskQueueTestTerminateMultipleReadersTest>, UniquePtrTaskQueueTestTerminateMultipleReadersTest>(TestFactoryImpl::<TaskQueueTestTerminateMultipleReadersTest>::new_task_queue_test_terminate_multiple_readers_test())).0) as *mut TestFactoryBase)
    };
}

impl TaskQueueTestTerminateMultipleReadersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TASK_QUEUE_TEST_TERMINATE_MULTIPLE_READERS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskQueueTestTerminateMultipleReadersTestVtable {
    pub destroy: unsafe fn(*mut TaskQueueTestTerminateMultipleReadersTest),
    pub delete: unsafe fn(*mut TaskQueueTestTerminateMultipleReadersTest),
    pub set_up: unsafe fn(*mut TaskQueueTestTerminateMultipleReadersTest),
    pub tear_down: unsafe fn(*mut TaskQueueTestTerminateMultipleReadersTest),
    pub test_body: unsafe fn(*mut TaskQueueTestTerminateMultipleReadersTest),
    pub setup: unsafe fn(*mut TaskQueueTestTerminateMultipleReadersTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TASK_QUEUE_TEST_TERMINATE_MULTIPLE_READERS_TEST_VTABLE: rt::Const<(
    rt::VTable<TaskQueueTestTerminateMultipleReadersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TaskQueueTestTerminateMultipleReadersTestVtable {
        destroy: TaskQueueTestTerminateMultipleReadersTest::destroy,
        delete: |p0| unsafe {
            TaskQueueTestTerminateMultipleReadersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TaskQueueTestTerminateMultipleReadersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
