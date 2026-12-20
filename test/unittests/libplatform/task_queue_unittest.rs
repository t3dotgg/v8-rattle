// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/libplatform/task-queue-unittest.cc

use crate::include::v8_platform::Task;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_Task_abff1, make_unique_T_712, unique_ptr_20ac, unique_ptr_a534};
use crate::lib::string::basic_string;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::src::libplatform::task_queue::TaskQueue;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    IsNull, IsNullMatcher, PredicateFormatterFromMatcher, internal_MakePredicateFormatterFromMatcher_T_1737_827cb,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    FunctionMocker, UntypedFunctionMockerBase,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetTestTypeId, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTask {
    pub base: Task,
    pub gmock00_Run_21: FunctionMocker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTask_vtable {
    pub destroy: unsafe fn(*mut MockTask),
    pub delete: unsafe fn(*mut MockTask),
    pub Run: unsafe fn(*mut MockTask),
}

pub static MockTask_VTABLE: rt::Const<(rt::VTable<MockTask_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MockTask_vtable {
        destroy: MockTask::dtor,
        delete: |p0| unsafe {
            MockTask::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: MockTask::Run,
    },
},));

impl MockTask {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut Task) = Task::new();
        (*this).base.vptr = &raw const MockTask_VTABLE.0.0.slots as *const rt::Table;
        FunctionMocker::internal_ctor_70130(&raw mut (*this).gmock00_Run_21);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const MockTask_VTABLE.0.0.slots as *const rt::Table;
        FunctionMocker::internal_dtor_d488c(&raw mut (*this).gmock00_Run_21);
        Task::dtor(this as *mut Task);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock00_Run_21.base,
            this as *const rt::c_void,
            c"Run".as_ptr(),
        );
        FunctionMocker::internal_Invoke_cc88f(&raw mut (*this).gmock00_Run_21);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskQueueThread {
    pub base: Thread,
    pub queue_: *mut TaskQueue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskQueueThread_vtable {
    pub destroy: unsafe fn(*mut TaskQueueThread),
    pub delete: unsafe fn(*mut TaskQueueThread),
    pub Run: unsafe fn(*mut TaskQueueThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut TaskQueueThread),
    pub Dispatch: unsafe fn(*mut TaskQueueThread),
}

impl rt::Destroy for TaskQueueThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut TaskQueueThread) { TaskQueueThread::dtor(this) }
}

pub static TaskQueueThread_VTABLE: rt::Const<(rt::VTable<TaskQueueThread_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TaskQueueThread_vtable {
        destroy: TaskQueueThread::dtor,
        delete: |p0| unsafe {
            TaskQueueThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: TaskQueueThread::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl TaskQueueThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, queue: *mut TaskQueue) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"libplatform TaskQueueThread".as_ptr(), 0));
        (*this).base.vptr = &raw const TaskQueueThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).queue_ = queue;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<PolymorphicMatcher<IsNullMatcher>>::call_unique_ptr_Task(
                &raw mut gtest_ar,
                &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<PolymorphicMatcher<IsNullMatcher>>(IsNull()),
                c"queue_->GetNext()".as_ptr(),
                &rt::scoped(TaskQueue::GetNext((*this).queue_)).0,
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
                        c"../../test/unittests/libplatform/task-queue-unittest.cc".as_ptr(),
                        30,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskQueueTest_Basic_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskQueueTest_Basic_Test_vtable {
    pub destroy: unsafe fn(*mut TaskQueueTest_Basic_Test),
    pub delete: unsafe fn(*mut TaskQueueTest_Basic_Test),
    pub SetUp: unsafe fn(*mut TaskQueueTest_Basic_Test),
    pub TearDown: unsafe fn(*mut TaskQueueTest_Basic_Test),
    pub TestBody: unsafe fn(*mut TaskQueueTest_Basic_Test),
    pub Setup: unsafe fn(*mut TaskQueueTest_Basic_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TaskQueueTest_Basic_Test_VTABLE: rt::Const<(rt::VTable<TaskQueueTest_Basic_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TaskQueueTest_Basic_Test_vtable {
            destroy: TaskQueueTest_Basic_Test::dtor,
            delete: |p0| unsafe {
                TaskQueueTest_Basic_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TaskQueueTest_Basic_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TaskQueueTest_Basic_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TaskQueueTest_Basic_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(queue, TaskQueue);
        TaskQueue::ctor(queue);
        let _queue = rt::guard(queue);
        let p_1 = rt::operator_new(size_of::<MockTask>()) as *mut MockTask;
        *p_1 = rt::zeroed!(MockTask);
        MockTask::ctor(p_1);
        let mut task = __Cr_unique_ptr_Task_abff1::new_165(p_1 as *mut Task);
        let _task = rt::guard(&raw mut task);
        let ptr = task.get();
        TaskQueue::Append(queue, __Cr_unique_ptr_Task_abff1::new(&raw mut task));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Task>(
                &raw mut gtest_ar,
                c"ptr".as_ptr(),
                c"queue.GetNext().get()".as_ptr(),
                &raw const ptr,
                &rt::scoped(TaskQueue::GetNext(queue)).0.get(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/libplatform/task-queue-unittest.cc".as_ptr(),
                        44,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        TaskQueue::Terminate(queue);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<PolymorphicMatcher<IsNullMatcher>>::call_unique_ptr_Task(
                &raw mut gtest_ar,
                &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<PolymorphicMatcher<IsNullMatcher>>(IsNull()),
                c"queue.GetNext()".as_ptr(),
                &rt::scoped(TaskQueue::GetNext(queue)).0,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/libplatform/task-queue-unittest.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static TaskQueueTest_Basic_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TaskQueueTest_Basic_Test_test_info_() {
    *TaskQueueTest_Basic_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_20ac);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TaskQueueTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Basic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libplatform/task-queue-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    39,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libplatform/task-queue-unittest.cc".as_ptr(),
                39,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libplatform/task-queue-unittest.cc".as_ptr(),
                39,
            ),
            unique_ptr_20ac::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TaskQueueTest_Basic_Test>>(TestFactoryImpl::<
                    TaskQueueTest_Basic_Test,
                >::internal_new_6fcba(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TaskQueueTest_Basic_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskQueueTest_TerminateMultipleReaders_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskQueueTest_TerminateMultipleReaders_Test_vtable {
    pub destroy: unsafe fn(*mut TaskQueueTest_TerminateMultipleReaders_Test),
    pub delete: unsafe fn(*mut TaskQueueTest_TerminateMultipleReaders_Test),
    pub SetUp: unsafe fn(*mut TaskQueueTest_TerminateMultipleReaders_Test),
    pub TearDown: unsafe fn(*mut TaskQueueTest_TerminateMultipleReaders_Test),
    pub TestBody: unsafe fn(*mut TaskQueueTest_TerminateMultipleReaders_Test),
    pub Setup: unsafe fn(*mut TaskQueueTest_TerminateMultipleReaders_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TaskQueueTest_TerminateMultipleReaders_Test_VTABLE: rt::Const<(
    rt::VTable<TaskQueueTest_TerminateMultipleReaders_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TaskQueueTest_TerminateMultipleReaders_Test_vtable {
        destroy: TaskQueueTest_TerminateMultipleReaders_Test::dtor,
        delete: |p0| unsafe {
            TaskQueueTest_TerminateMultipleReaders_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TaskQueueTest_TerminateMultipleReaders_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TaskQueueTest_TerminateMultipleReaders_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TaskQueueTest_TerminateMultipleReaders_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(queue, TaskQueue);
        TaskQueue::ctor(queue);
        let _queue = rt::guard(queue);
        rt::local!(thread1, TaskQueueThread);
        TaskQueueThread::ctor(thread1, queue);
        let _thread1 = rt::guard(thread1);
        rt::local!(thread2, TaskQueueThread);
        TaskQueueThread::ctor(thread2, queue);
        let _thread2 = rt::guard(thread2);
        rt::check!(Thread::Start(thread1 as *mut Thread), V8_Fatal, c"thread1.Start()");
        rt::check!(Thread::Start(thread2 as *mut Thread), V8_Fatal, c"thread2.Start()");
        TaskQueue::Terminate(queue);
        Thread::Join(thread1 as *mut Thread);
        Thread::Join(thread2 as *mut Thread);
    }
}

pub static TaskQueueTest_TerminateMultipleReaders_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TaskQueueTest_TerminateMultipleReaders_Test_test_info_() {
    *TaskQueueTest_TerminateMultipleReaders_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a534);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TaskQueueTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TerminateMultipleReaders".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libplatform/task-queue-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    50,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libplatform/task-queue-unittest.cc".as_ptr(),
                50,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libplatform/task-queue-unittest.cc".as_ptr(),
                50,
            ),
            unique_ptr_a534::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TaskQueueTest_TerminateMultipleReaders_Test>>(
                    TestFactoryImpl::<TaskQueueTest_TerminateMultipleReaders_Test>::internal_new_2501d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TaskQueueTest_TerminateMultipleReaders_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
