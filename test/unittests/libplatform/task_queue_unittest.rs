// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/libplatform/task-queue-unittest.cc

use std::ptr;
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
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{expect_that_5, is_null};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::FunctionMocker;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTask {
    pub base: Task,
    pub gmock00_run_21: FunctionMocker,
}

rt::derives!(MockTask, base: Task);

impl MockTask {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<Task>().m() = Task::new();
        self.m().vptr = Ptr::new(rt::table!(MOCK_TASK_VTABLE));
        self.gmock00_run_21.construct_12();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MOCK_TASK_VTABLE));
        self.gmock00_run_21.destroy::<tuple_0, tuple_0, function_6>();
        Task::destroy(self);
    }

    #[inline]
    pub unsafe fn run(&self) {
        self.gmock00_run_21.set_owner_and_name(self.p().cast(), c"Run".p());
        self.gmock00_run_21.invoke_fn();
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskQueueThread {
    pub base: Thread,
    pub queue: Ptr<TaskQueue>,
}

rt::derives!(TaskQueueThread, base: Thread);

impl TaskQueueThread {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, queue: Ptr<TaskQueue>) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"libplatform TaskQueueThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(TASK_QUEUE_THREAD_VTABLE));
        self.m().queue = queue;
    }

    #[inline]
    pub unsafe fn run(&self) {
        expect_that_5!(Ptr::to(&mut rt::scoped(self.queue.get_next()).0), is_null(), unique_ptr<Task, default_delete<Task>>, c"queue_->GetNext()", c"../../test/unittests/libplatform/task-queue-unittest.cc", 30);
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
    unsafe fn destroy(this: *mut TaskQueueThread) { TaskQueueThread::destroy(&*this) }
}

pub static TASK_QUEUE_THREAD_VTABLE: rt::Const<(rt::VTable<TaskQueueThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TaskQueueThreadVtable {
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
pub struct TaskQueueTestBasicTest {
    pub base: Test,
}

rt::derives!(TaskQueueTestBasicTest, base: Test);

impl TaskQueueTestBasicTest {
    pub unsafe fn test_body(&self) {
        rt::object!(queue = TaskQueue::construct());
        let p = rt::operator_new(size_of::<MockTask>()).cast::<MockTask>();
        *p.m() = rt::zeroed!(MockTask);
        p.construct();
        rt::scoped!(unique_ptr<Task, default_delete<Task>>, task = unique_ptr::<Task, default_delete<Task>>::with_ptr(p.cast()));
        let ptr = task.get();
        queue.append(unique_ptr::new_move(task.p()));
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Task>, Ptr<Task>, ()>(c"ptr".p(), c"queue.GetNext().get()".p(), ptr.p(), Ptr::to(&mut rt::scoped(queue.get_next()).0.get())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/libplatform/task-queue-unittest.cc".p(),
                        44,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        queue.terminate();
        expect_that_5!(Ptr::to(&mut rt::scoped(queue.get_next()).0), is_null(), unique_ptr<Task, default_delete<Task>>, c"queue.GetNext()", c"../../test/unittests/libplatform/task-queue-unittest.cc", 46);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TaskQueueTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Basic".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/libplatform/task-queue-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    39,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/libplatform/task-queue-unittest.cc".p(),
                39,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/libplatform/task-queue-unittest.cc".p(),
                39,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTaskQueueTestBasicTest>(TestFactoryImpl::<
                    TaskQueueTestBasicTest,
                >::new_task_queue_test_basic_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TaskQueueTestBasicTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TASK_QUEUE_TEST_BASIC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: TaskQueueTestBasicTestVtable {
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
pub struct TaskQueueTestTerminateMultipleReadersTest {
    pub base: Test,
}

rt::derives!(TaskQueueTestTerminateMultipleReadersTest, base: Test);

impl TaskQueueTestTerminateMultipleReadersTest {
    pub unsafe fn test_body(&self) {
        rt::object!(queue = TaskQueue::construct());
        rt::object!(thread1 = TaskQueueThread::construct(queue));
        rt::object!(thread2 = TaskQueueThread::construct(queue));
        check!(thread1.start(), c"thread1.Start()");
        check!(thread2.start(), c"thread2.Start()");
        queue.terminate();
        thread1.join();
        thread2.join();
    }
}

pub static TASK_QUEUE_TEST_TERMINATE_MULTIPLE_READERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_task_queue_test_terminate_multiple_readers_test_test_info() {
    *TASK_QUEUE_TEST_TERMINATE_MULTIPLE_READERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TaskQueueTest".p(), rt::zeroed!(allocator<i8>))).0), c"TerminateMultipleReaders".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libplatform/task-queue-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 50)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/task-queue-unittest.cc".p(), 50), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/task-queue-unittest.cc".p(), 50), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTaskQueueTestTerminateMultipleReadersTest>(TestFactoryImpl::<TaskQueueTestTerminateMultipleReadersTest>::new_task_queue_test_terminate_multiple_readers_test())).0).release().cast())
    };
}

impl TaskQueueTestTerminateMultipleReadersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TASK_QUEUE_TEST_TERMINATE_MULTIPLE_READERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TaskQueueTestTerminateMultipleReadersTestVtable {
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
