// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/tasks/cancelable-tasks-unittest.cc

use crate::include::v8_platform::Task;
use crate::lib::atomic::{AtomicBaseBool, AtomicBaseUsize, AtomicUsize, MEMORY_ORDER_SEQ_CST, atomic};
use crate::lib::memory::{
    UniquePtrCancelableTaskManagerTestEmptyCancelableTaskManagerTest,
    UniquePtrCancelableTaskManagerTestEmptyTryAbortAllTest,
    UniquePtrCancelableTaskManagerTestRemoveAfterCancelAndWaitTest,
    UniquePtrCancelableTaskManagerTestRemoveBeforeCancelAndWaitTest,
    UniquePtrCancelableTaskManagerTestRemoveUnmanagedIdTest,
    UniquePtrCancelableTaskManagerTestSequentialCancelAndWaitTest,
    UniquePtrCancelableTaskManagerTestSequentialMultipleTasksTest,
    UniquePtrCancelableTaskManagerTestThreadedMultipleTasksNotRunTest,
    UniquePtrCancelableTaskManagerTestThreadedMultipleTasksNotRunTryAbortAllTest,
    UniquePtrCancelableTaskManagerTestThreadedMultipleTasksStartedTest,
    UniquePtrCancelableTaskManagerTestThreadedMultipleTasksStartedTryAbortAllTest, UniquePtrTestTask, allocator,
    make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::check;
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::tasks::cancelable_task::{
    Cancelable, CancelableStatus, CancelableTaskManager, CancelableVtable, TryAbortResult,
};
use crate::test_::unittests::copies::lib::memory::make_unique_0_test_task;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_cancelable_task_manager_test;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcherVariadicMatcher, VariadicMatcher, any_of, make_predicate_formatter_from_matcher_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{EqMatcher, eq};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestTask {
    pub base_task: Task,
    pub base_cancelable: Cancelable,
    pub result: *mut AtomicUsize,
    pub mode: TestTaskMode,
    pub test: *mut CancelableTaskManagerTest,
}

impl TestTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Cancelable::destroy(&raw mut (*this).base_cancelable);
        Task::destroy(this as *mut Task);
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TestTaskMode {
    DoNothing,
    WaitTillCancelTriggered,
    CheckNotRun,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestTaskVtable {
    pub destroy: unsafe fn(*mut TestTask),
    pub delete: unsafe fn(*mut TestTask),
    pub run: unsafe fn(*mut TestTask),
}

pub static TEST_TASK_VTABLE: rt::Const<(rt::VTable<TestTaskVtable>, rt::VTable<CancelableVtable>)> = rt::Const::new((
    rt::VTable {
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
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TestTask, base_cancelable) as isize),
        type_info: std::ptr::null(),
        slots: CancelableVtable {
            destroy: |p0| unsafe {
                TestTask::destroy((p0 as *mut u8).sub(offset_of!(TestTask, base_cancelable)) as *mut TestTask)
            },
            delete: |p0| unsafe {
                TestTask::destroy((p0 as *mut u8).sub(offset_of!(TestTask, base_cancelable)) as *mut TestTask);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(TestTask, base_cancelable)) as *mut rt::c_void);
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequentialRunner {
    pub task: UniquePtrTestTask,
    pub task_id: usize,
}

impl SequentialRunner {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UniquePtrTestTask::destroy::<(), (), ()>(&raw mut (*this).task); }

    #[inline]
    pub unsafe fn new(mut task: UniquePtrTestTask) -> Self {
        let _task = rt::guard(&raw mut task);
        let mut this = Self { task: UniquePtrTestTask::new_move(&raw mut task), task_id: 0 };
        this.task_id = Cancelable::id(&raw mut (*this.task.arrow()).base_cancelable);
        this
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        TestTask::run((*this).task.arrow());
        UniquePtrTestTask::reset_test_task(&raw mut (*this).task, std::ptr::null_mut::<TestTask>());
    }

    #[inline]
    pub unsafe fn task_id(self) -> usize { self.task_id }
}

impl rt::Destroy for SequentialRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequentialRunner) { SequentialRunner::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedRunner {
    pub base: Thread,
    pub task: UniquePtrTestTask,
    pub task_id: usize,
}

impl ThreadedRunner {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrTestTask::destroy::<(), (), ()>(&raw mut (*this).task);
        Thread::destroy(this as *mut Thread);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut task: UniquePtrTestTask) {
        let _task = rt::guard(&raw mut task);
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"runner thread".as_ptr(), 0));
        (*this).base.vptr = &raw const THREADED_RUNNER_VTABLE.0.0.slots as *const rt::Table;
        (*this).task = UniquePtrTestTask::new_move(&raw mut task);
        (*this).task_id = Cancelable::id(&raw mut (*(*this).task.arrow()).base_cancelable);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        TestTask::run((*this).task.arrow());
        UniquePtrTestTask::reset_test_task(&raw mut (*this).task, std::ptr::null_mut::<TestTask>());
    }

    #[inline]
    pub unsafe fn task_id(this: *const Self) -> usize { (*this).task_id }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedRunnerVtable {
    pub destroy: unsafe fn(*mut ThreadedRunner),
    pub delete: unsafe fn(*mut ThreadedRunner),
    pub run: unsafe fn(*mut ThreadedRunner),
    pub notify_started_and_dispatch: unsafe fn(*mut ThreadedRunner),
    pub dispatch: unsafe fn(*mut ThreadedRunner),
}

impl rt::Destroy for ThreadedRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThreadedRunner) { ThreadedRunner::destroy(this) }
}

pub static THREADED_RUNNER_VTABLE: rt::Const<(rt::VTable<ThreadedRunnerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadedRunnerVtable {
        destroy: ThreadedRunner::destroy,
        delete: |p0| unsafe {
            ThreadedRunner::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: ThreadedRunner::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTest {
    pub base: Test,
    pub manager: CancelableTaskManager,
    pub cancel_triggered: atomic<bool, AtomicBaseBool>,
}

impl CancelableTaskManagerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const CANCELABLE_TASK_MANAGER_TEST_VTABLE.0.0.slots as *const rt::Table;
        CancelableTaskManager::construct(&raw mut (*this).manager);
        (*this).cancel_triggered = atomic::<bool, AtomicBaseBool>::from_d(false);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const CANCELABLE_TASK_MANAGER_TEST_VTABLE.0.0.slots as *const rt::Table;
        CancelableTaskManager::destroy(&raw mut (*this).manager);
        Test::destroy(this as *mut Test);
    }

    #[inline]
    pub unsafe fn manager(this: *mut Self) -> *mut CancelableTaskManager { &raw mut (*this).manager }

    #[inline]
    pub unsafe fn new_task(this: *mut Self, result: *mut AtomicUsize, mode: TestTaskMode) -> UniquePtrTestTask {
        make_unique_0_test_task(this, result, mode)
    }

    #[inline]
    pub unsafe fn cancel_and_wait(this: *mut Self) {
        AtomicBaseBool::store(&raw mut (*this).cancel_triggered.base, true, MEMORY_ORDER_SEQ_CST);
        CancelableTaskManager::cancel_and_wait(&raw mut (*this).manager);
    }

    #[inline]
    pub unsafe fn try_abort_all(this: *mut Self) -> TryAbortResult {
        AtomicBaseBool::store(&raw mut (*this).cancel_triggered.base, true, MEMORY_ORDER_SEQ_CST);
        CancelableTaskManager::try_abort_all(&raw mut (*this).manager)
    }

    #[inline]
    pub unsafe fn cancel_triggered(this: *const Self) -> bool {
        AtomicBaseBool::load(&raw const (*this).cancel_triggered.base, MEMORY_ORDER_SEQ_CST)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTestVtable {
    pub destroy: unsafe fn(*mut CancelableTaskManagerTest),
    pub delete: unsafe fn(*mut CancelableTaskManagerTest),
    pub set_up: unsafe fn(*mut CancelableTaskManagerTest),
    pub tear_down: unsafe fn(*mut CancelableTaskManagerTest),
    pub test_body: unsafe fn(*mut CancelableTaskManagerTest),
    pub setup: unsafe fn(*mut CancelableTaskManagerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CANCELABLE_TASK_MANAGER_TEST_VTABLE: rt::Const<(rt::VTable<CancelableTaskManagerTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CancelableTaskManagerTestVtable {
            destroy: CancelableTaskManagerTest::destroy,
            delete: |p0| unsafe {
                CancelableTaskManagerTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

impl TestTask {
    pub unsafe fn construct(
        this: *mut Self,
        test: *mut CancelableTaskManagerTest,
        result: *mut AtomicUsize,
        mode: TestTaskMode,
    ) {
        *(this as *mut Task) = Task::new();
        Cancelable::construct(&raw mut (*this).base_cancelable, CancelableTaskManagerTest::manager(test));
        (*this).base_task.vptr = &raw const TEST_TASK_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_cancelable.vptr = &raw const TEST_TASK_VTABLE.0.1.slots as *const rt::Table;
        (*this).result = result;
        (*this).mode = mode;
        (*this).test = test;
    }

    /// Task override.
    pub unsafe fn run(this: *mut Self) {
        if !Cancelable::try_run(&raw mut (*this).base_cancelable, std::ptr::null_mut::<CancelableStatus>()) {
            return;
        }
        AtomicBaseUsize::store(
            &raw mut (*(*this).result).base.base,
            Cancelable::id(&raw mut (*this).base_cancelable),
            MEMORY_ORDER_SEQ_CST,
        );
        match (*this).mode {
            TestTaskMode::WaitTillCancelTriggered => {
                // Simple busy wait until the main thread tried to cancel.
                while !CancelableTaskManagerTest::cancel_triggered((*this).test) {}
            }
            TestTaskMode::CheckNotRun => {
                // Check that we never execute {run_internal}.
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(false),
                            expected_result: true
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
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                                    __size: 55,
                                    _of: std::marker::PhantomData,
                                },
                                114,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"false".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTestEmptyCancelableTaskManagerTest {
    pub base: CancelableTaskManagerTest,
}

impl CancelableTaskManagerTestEmptyCancelableTaskManagerTest {
    pub unsafe fn test_body(this: *mut Self) {
        CancelableTaskManagerTest::cancel_and_wait(this as *mut CancelableTaskManagerTest);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCancelableTaskManagerTestEmptyCancelableTaskManagerTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CancelableTaskManagerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EmptyCancelableTaskManager".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    123,
                );
                t_2.live()
            },
            get_type_id_cancelable_task_manager_test(),
            SuiteApiResolver::<CancelableTaskManagerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                123,
            ),
            SuiteApiResolver::<CancelableTaskManagerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                123,
            ),
            UniquePtrCancelableTaskManagerTestEmptyCancelableTaskManagerTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CancelableTaskManagerTestEmptyCancelableTaskManagerTest>>(TestFactoryImplVtable::<CancelableTaskManagerTestEmptyCancelableTaskManagerTest>::new_cancelable_task_manager_test_empty_cancelable_task_manager_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CancelableTaskManagerTestEmptyCancelableTaskManagerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CancelableTaskManagerTest::construct(this as *mut CancelableTaskManagerTest);
        (*this).base.base.vptr =
            &raw const CANCELABLE_TASK_MANAGER_TEST_EMPTY_CANCELABLE_TASK_MANAGER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CancelableTaskManagerTest::destroy(this as *mut CancelableTaskManagerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTestEmptyCancelableTaskManagerTestVtable {
    pub destroy: unsafe fn(*mut CancelableTaskManagerTestEmptyCancelableTaskManagerTest),
    pub delete: unsafe fn(*mut CancelableTaskManagerTestEmptyCancelableTaskManagerTest),
    pub set_up: unsafe fn(*mut CancelableTaskManagerTestEmptyCancelableTaskManagerTest),
    pub tear_down: unsafe fn(*mut CancelableTaskManagerTestEmptyCancelableTaskManagerTest),
    pub test_body: unsafe fn(*mut CancelableTaskManagerTestEmptyCancelableTaskManagerTest),
    pub setup:
        unsafe fn(*mut CancelableTaskManagerTestEmptyCancelableTaskManagerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CANCELABLE_TASK_MANAGER_TEST_EMPTY_CANCELABLE_TASK_MANAGER_TEST_VTABLE: rt::Const<(
    rt::VTable<CancelableTaskManagerTestEmptyCancelableTaskManagerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CancelableTaskManagerTestEmptyCancelableTaskManagerTestVtable {
        destroy: CancelableTaskManagerTestEmptyCancelableTaskManagerTest::destroy,
        delete: |p0| unsafe {
            CancelableTaskManagerTestEmptyCancelableTaskManagerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CancelableTaskManagerTestEmptyCancelableTaskManagerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTestSequentialCancelAndWaitTest {
    pub base: CancelableTaskManagerTest,
}

impl CancelableTaskManagerTestSequentialCancelAndWaitTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut result1 = AtomicUsize::from_d(0);
        rt::scoped!(
            SequentialRunner,
            runner1 = SequentialRunner::new(CancelableTaskManagerTest::new_task(
                this as *mut CancelableTaskManagerTest,
                &raw mut result1,
                TestTaskMode::CheckNotRun
            ))
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, AtomicUsize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"result1".as_ptr(),
                &0,
                &raw const result1,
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
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        130,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        CancelableTaskManagerTest::cancel_and_wait(this as *mut CancelableTaskManagerTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, AtomicUsize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"result1".as_ptr(),
                &0,
                &raw const result1,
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
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SequentialRunner::run(&raw mut runner1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, AtomicUsize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"result1".as_ptr(),
                &0,
                &raw const result1,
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
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CANCELABLE_TASK_MANAGER_TEST_SEQUENTIAL_CANCEL_AND_WAIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_cancelable_task_manager_test_sequential_cancel_and_wait_test_test_info() {
    *CANCELABLE_TASK_MANAGER_TEST_SEQUENTIAL_CANCEL_AND_WAIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCancelableTaskManagerTestSequentialCancelAndWaitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CancelableTaskManagerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SequentialCancelAndWait".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    127,
                );
                t_2.live()
            },
            get_type_id_cancelable_task_manager_test(),
            SuiteApiResolver::<CancelableTaskManagerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                127,
            ),
            SuiteApiResolver::<CancelableTaskManagerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                127,
            ),
            UniquePtrCancelableTaskManagerTestSequentialCancelAndWaitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CancelableTaskManagerTestSequentialCancelAndWaitTest>>(TestFactoryImplVtable::<CancelableTaskManagerTestSequentialCancelAndWaitTest>::new_cancelable_task_manager_test_sequential_cancel_and_wait_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CancelableTaskManagerTestSequentialCancelAndWaitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CancelableTaskManagerTest::construct(this as *mut CancelableTaskManagerTest);
        (*this).base.base.vptr =
            &raw const CANCELABLE_TASK_MANAGER_TEST_SEQUENTIAL_CANCEL_AND_WAIT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CancelableTaskManagerTest::destroy(this as *mut CancelableTaskManagerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTestSequentialCancelAndWaitTestVtable {
    pub destroy: unsafe fn(*mut CancelableTaskManagerTestSequentialCancelAndWaitTest),
    pub delete: unsafe fn(*mut CancelableTaskManagerTestSequentialCancelAndWaitTest),
    pub set_up: unsafe fn(*mut CancelableTaskManagerTestSequentialCancelAndWaitTest),
    pub tear_down: unsafe fn(*mut CancelableTaskManagerTestSequentialCancelAndWaitTest),
    pub test_body: unsafe fn(*mut CancelableTaskManagerTestSequentialCancelAndWaitTest),
    pub setup:
        unsafe fn(*mut CancelableTaskManagerTestSequentialCancelAndWaitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CANCELABLE_TASK_MANAGER_TEST_SEQUENTIAL_CANCEL_AND_WAIT_TEST_VTABLE: rt::Const<(
    rt::VTable<CancelableTaskManagerTestSequentialCancelAndWaitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CancelableTaskManagerTestSequentialCancelAndWaitTestVtable {
        destroy: CancelableTaskManagerTestSequentialCancelAndWaitTest::destroy,
        delete: |p0| unsafe {
            CancelableTaskManagerTestSequentialCancelAndWaitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CancelableTaskManagerTestSequentialCancelAndWaitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTestSequentialMultipleTasksTest {
    pub base: CancelableTaskManagerTest,
}

impl CancelableTaskManagerTestSequentialMultipleTasksTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut result1 = AtomicUsize::from_d(0);
        let mut result2 = AtomicUsize::from_d(0);
        rt::scoped!(
            SequentialRunner,
            runner1 = SequentialRunner::new(CancelableTaskManagerTest::new_task(
                this as *mut CancelableTaskManagerTest,
                &raw mut result1,
                TestTaskMode::DoNothing
            ))
        );
        rt::scoped!(
            SequentialRunner,
            runner2 = SequentialRunner::new(CancelableTaskManagerTest::new_task(
                this as *mut CancelableTaskManagerTest,
                &raw mut result2,
                TestTaskMode::DoNothing
            ))
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"runner1.task_id()".as_ptr(),
                &1,
                &runner1.task_id(),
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
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        142,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"runner2.task_id()".as_ptr(),
                &2,
                &runner2.task_id(),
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
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        143,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, AtomicUsize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"result1".as_ptr(),
                &0,
                &raw const result1,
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
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SequentialRunner::run(&raw mut runner1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, AtomicUsize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"result1".as_ptr(),
                &1,
                &raw const result1,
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
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, AtomicUsize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"result2".as_ptr(),
                &0,
                &raw const result2,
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
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        149,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SequentialRunner::run(&raw mut runner2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, AtomicUsize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"result2".as_ptr(),
                &2,
                &raw const result2,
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
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        151,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        CancelableTaskManagerTest::cancel_and_wait(this as *mut CancelableTaskManagerTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TryAbortResult, TryAbortResult>(
                &raw mut gtest_ar,
                c"TryAbortResult::kTaskRemoved".as_ptr(),
                c"manager()->TryAbort(1)".as_ptr(),
                &TryAbortResult::TaskRemoved,
                &CancelableTaskManager::try_abort(
                    CancelableTaskManagerTest::manager(this as *mut CancelableTaskManagerTest),
                    1,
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TryAbortResult, TryAbortResult>(
                &raw mut gtest_ar,
                c"TryAbortResult::kTaskRemoved".as_ptr(),
                c"manager()->TryAbort(2)".as_ptr(),
                &TryAbortResult::TaskRemoved,
                &CancelableTaskManager::try_abort(
                    CancelableTaskManagerTest::manager(this as *mut CancelableTaskManagerTest),
                    2,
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        155,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CANCELABLE_TASK_MANAGER_TEST_SEQUENTIAL_MULTIPLE_TASKS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_cancelable_task_manager_test_sequential_multiple_tasks_test_test_info() {
    *CANCELABLE_TASK_MANAGER_TEST_SEQUENTIAL_MULTIPLE_TASKS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCancelableTaskManagerTestSequentialMultipleTasksTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CancelableTaskManagerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SequentialMultipleTasks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    137,
                );
                t_2.live()
            },
            get_type_id_cancelable_task_manager_test(),
            SuiteApiResolver::<CancelableTaskManagerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                137,
            ),
            SuiteApiResolver::<CancelableTaskManagerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                137,
            ),
            UniquePtrCancelableTaskManagerTestSequentialMultipleTasksTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CancelableTaskManagerTestSequentialMultipleTasksTest>>(TestFactoryImplVtable::<CancelableTaskManagerTestSequentialMultipleTasksTest>::new_cancelable_task_manager_test_sequential_multiple_tasks_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CancelableTaskManagerTestSequentialMultipleTasksTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CancelableTaskManagerTest::construct(this as *mut CancelableTaskManagerTest);
        (*this).base.base.vptr =
            &raw const CANCELABLE_TASK_MANAGER_TEST_SEQUENTIAL_MULTIPLE_TASKS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CancelableTaskManagerTest::destroy(this as *mut CancelableTaskManagerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTestSequentialMultipleTasksTestVtable {
    pub destroy: unsafe fn(*mut CancelableTaskManagerTestSequentialMultipleTasksTest),
    pub delete: unsafe fn(*mut CancelableTaskManagerTestSequentialMultipleTasksTest),
    pub set_up: unsafe fn(*mut CancelableTaskManagerTestSequentialMultipleTasksTest),
    pub tear_down: unsafe fn(*mut CancelableTaskManagerTestSequentialMultipleTasksTest),
    pub test_body: unsafe fn(*mut CancelableTaskManagerTestSequentialMultipleTasksTest),
    pub setup:
        unsafe fn(*mut CancelableTaskManagerTestSequentialMultipleTasksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CANCELABLE_TASK_MANAGER_TEST_SEQUENTIAL_MULTIPLE_TASKS_TEST_VTABLE: rt::Const<(
    rt::VTable<CancelableTaskManagerTestSequentialMultipleTasksTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CancelableTaskManagerTestSequentialMultipleTasksTestVtable {
        destroy: CancelableTaskManagerTestSequentialMultipleTasksTest::destroy,
        delete: |p0| unsafe {
            CancelableTaskManagerTestSequentialMultipleTasksTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CancelableTaskManagerTestSequentialMultipleTasksTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTestThreadedMultipleTasksStartedTest {
    pub base: CancelableTaskManagerTest,
}

impl CancelableTaskManagerTestThreadedMultipleTasksStartedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut result1 = AtomicUsize::from_d(0);
        let mut result2 = AtomicUsize::from_d(0);
        rt::object!(
            runner1 = ThreadedRunner::construct(CancelableTaskManagerTest::new_task(
                this as *mut CancelableTaskManagerTest,
                &raw mut result1,
                TestTaskMode::WaitTillCancelTriggered
            ))
        );
        rt::object!(
            runner2 = ThreadedRunner::construct(CancelableTaskManagerTest::new_task(
                this as *mut CancelableTaskManagerTest,
                &raw mut result2,
                TestTaskMode::WaitTillCancelTriggered
            ))
        );
        check!(Thread::start(runner1 as *mut Thread), c"runner1.Start()");
        check!(Thread::start(runner2 as *mut Thread), c"runner2.Start()");
        // Busy wait on result to make sure both tasks are done.
        while AtomicBaseUsize::load(&raw const result1.base.base, MEMORY_ORDER_SEQ_CST) == 0
            || AtomicBaseUsize::load(&raw const result2.base.base, MEMORY_ORDER_SEQ_CST) == 0
        {}
        CancelableTaskManagerTest::cancel_and_wait(this as *mut CancelableTaskManagerTest);
        Thread::join(runner1 as *mut Thread);
        Thread::join(runner2 as *mut Thread);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, AtomicUsize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"result1".as_ptr(),
                &1,
                &raw const result1,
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
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        171,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, AtomicUsize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"result2".as_ptr(),
                &2,
                &raw const result2,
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
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        172,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CANCELABLE_TASK_MANAGER_TEST_THREADED_MULTIPLE_TASKS_STARTED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_cancelable_task_manager_test_threaded_multiple_tasks_started_test_test_info() {
    *CANCELABLE_TASK_MANAGER_TEST_THREADED_MULTIPLE_TASKS_STARTED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCancelableTaskManagerTestThreadedMultipleTasksStartedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CancelableTaskManagerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ThreadedMultipleTasksStarted".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            get_type_id_cancelable_task_manager_test(),
            SuiteApiResolver::<CancelableTaskManagerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<CancelableTaskManagerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                158,
            ),
            UniquePtrCancelableTaskManagerTestThreadedMultipleTasksStartedTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<CancelableTaskManagerTestThreadedMultipleTasksStartedTest>,
                >(TestFactoryImplVtable::<
                    CancelableTaskManagerTestThreadedMultipleTasksStartedTest,
                >::new_cancelable_task_manager_test_threaded_multiple_tasks_started_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CancelableTaskManagerTestThreadedMultipleTasksStartedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CancelableTaskManagerTest::construct(this as *mut CancelableTaskManagerTest);
        (*this).base.base.vptr =
            &raw const CANCELABLE_TASK_MANAGER_TEST_THREADED_MULTIPLE_TASKS_STARTED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CancelableTaskManagerTest::destroy(this as *mut CancelableTaskManagerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTestThreadedMultipleTasksStartedTestVtable {
    pub destroy: unsafe fn(*mut CancelableTaskManagerTestThreadedMultipleTasksStartedTest),
    pub delete: unsafe fn(*mut CancelableTaskManagerTestThreadedMultipleTasksStartedTest),
    pub set_up: unsafe fn(*mut CancelableTaskManagerTestThreadedMultipleTasksStartedTest),
    pub tear_down: unsafe fn(*mut CancelableTaskManagerTestThreadedMultipleTasksStartedTest),
    pub test_body: unsafe fn(*mut CancelableTaskManagerTestThreadedMultipleTasksStartedTest),
    pub setup:
        unsafe fn(*mut CancelableTaskManagerTestThreadedMultipleTasksStartedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CANCELABLE_TASK_MANAGER_TEST_THREADED_MULTIPLE_TASKS_STARTED_TEST_VTABLE: rt::Const<(
    rt::VTable<CancelableTaskManagerTestThreadedMultipleTasksStartedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CancelableTaskManagerTestThreadedMultipleTasksStartedTestVtable {
        destroy: CancelableTaskManagerTestThreadedMultipleTasksStartedTest::destroy,
        delete: |p0| unsafe {
            CancelableTaskManagerTestThreadedMultipleTasksStartedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CancelableTaskManagerTestThreadedMultipleTasksStartedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTestThreadedMultipleTasksNotRunTest {
    pub base: CancelableTaskManagerTest,
}

impl CancelableTaskManagerTestThreadedMultipleTasksNotRunTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut result1 = AtomicUsize::from_d(0);
        let mut result2 = AtomicUsize::from_d(0);
        rt::object!(
            runner1 = ThreadedRunner::construct(CancelableTaskManagerTest::new_task(
                this as *mut CancelableTaskManagerTest,
                &raw mut result1,
                TestTaskMode::CheckNotRun
            ))
        );
        rt::object!(
            runner2 = ThreadedRunner::construct(CancelableTaskManagerTest::new_task(
                this as *mut CancelableTaskManagerTest,
                &raw mut result2,
                TestTaskMode::CheckNotRun
            ))
        );
        CancelableTaskManagerTest::cancel_and_wait(this as *mut CancelableTaskManagerTest);
        // Tasks are canceled, hence the runner will bail out and not update result.
        check!(Thread::start(runner1 as *mut Thread), c"runner1.Start()");
        check!(Thread::start(runner2 as *mut Thread), c"runner2.Start()");
        Thread::join(runner1 as *mut Thread);
        Thread::join(runner2 as *mut Thread);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, AtomicUsize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"result1".as_ptr(),
                &0,
                &raw const result1,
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
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        186,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, AtomicUsize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"result2".as_ptr(),
                &0,
                &raw const result2,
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
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        187,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CANCELABLE_TASK_MANAGER_TEST_THREADED_MULTIPLE_TASKS_NOT_RUN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_cancelable_task_manager_test_threaded_multiple_tasks_not_run_test_test_info() {
    *CANCELABLE_TASK_MANAGER_TEST_THREADED_MULTIPLE_TASKS_NOT_RUN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCancelableTaskManagerTestThreadedMultipleTasksNotRunTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CancelableTaskManagerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ThreadedMultipleTasksNotRun".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    175,
                );
                t_2.live()
            },
            get_type_id_cancelable_task_manager_test(),
            SuiteApiResolver::<CancelableTaskManagerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                175,
            ),
            SuiteApiResolver::<CancelableTaskManagerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                175,
            ),
            UniquePtrCancelableTaskManagerTestThreadedMultipleTasksNotRunTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CancelableTaskManagerTestThreadedMultipleTasksNotRunTest>>(TestFactoryImplVtable::<CancelableTaskManagerTestThreadedMultipleTasksNotRunTest>::new_cancelable_task_manager_test_threaded_multiple_tasks_not_run_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CancelableTaskManagerTestThreadedMultipleTasksNotRunTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CancelableTaskManagerTest::construct(this as *mut CancelableTaskManagerTest);
        (*this).base.base.vptr =
            &raw const CANCELABLE_TASK_MANAGER_TEST_THREADED_MULTIPLE_TASKS_NOT_RUN_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CancelableTaskManagerTest::destroy(this as *mut CancelableTaskManagerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTestThreadedMultipleTasksNotRunTestVtable {
    pub destroy: unsafe fn(*mut CancelableTaskManagerTestThreadedMultipleTasksNotRunTest),
    pub delete: unsafe fn(*mut CancelableTaskManagerTestThreadedMultipleTasksNotRunTest),
    pub set_up: unsafe fn(*mut CancelableTaskManagerTestThreadedMultipleTasksNotRunTest),
    pub tear_down: unsafe fn(*mut CancelableTaskManagerTestThreadedMultipleTasksNotRunTest),
    pub test_body: unsafe fn(*mut CancelableTaskManagerTestThreadedMultipleTasksNotRunTest),
    pub setup:
        unsafe fn(*mut CancelableTaskManagerTestThreadedMultipleTasksNotRunTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CANCELABLE_TASK_MANAGER_TEST_THREADED_MULTIPLE_TASKS_NOT_RUN_TEST_VTABLE: rt::Const<(
    rt::VTable<CancelableTaskManagerTestThreadedMultipleTasksNotRunTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CancelableTaskManagerTestThreadedMultipleTasksNotRunTestVtable {
        destroy: CancelableTaskManagerTestThreadedMultipleTasksNotRunTest::destroy,
        delete: |p0| unsafe {
            CancelableTaskManagerTestThreadedMultipleTasksNotRunTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CancelableTaskManagerTestThreadedMultipleTasksNotRunTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTestRemoveBeforeCancelAndWaitTest {
    pub base: CancelableTaskManagerTest,
}

impl CancelableTaskManagerTestRemoveBeforeCancelAndWaitTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut result1 = AtomicUsize::from_d(0);
        rt::object!(
            runner1 = ThreadedRunner::construct(CancelableTaskManagerTest::new_task(
                this as *mut CancelableTaskManagerTest,
                &raw mut result1,
                TestTaskMode::CheckNotRun
            ))
        );
        let id = ThreadedRunner::task_id(runner1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(&raw mut gtest_ar, c"1u".as_ptr(), c"id".as_ptr(), &1, &raw const id);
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
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        194,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TryAbortResult, TryAbortResult>(
                &raw mut gtest_ar,
                c"TryAbortResult::kTaskAborted".as_ptr(),
                c"manager()->TryAbort(id)".as_ptr(),
                &TryAbortResult::TaskAborted,
                &CancelableTaskManager::try_abort(
                    CancelableTaskManagerTest::manager(this as *mut CancelableTaskManagerTest),
                    id,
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        195,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        check!(Thread::start(runner1 as *mut Thread), c"runner1.Start()");
        Thread::join(runner1 as *mut Thread);
        CancelableTaskManagerTest::cancel_and_wait(this as *mut CancelableTaskManagerTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, AtomicUsize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"result1".as_ptr(),
                &0,
                &raw const result1,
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
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        199,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CANCELABLE_TASK_MANAGER_TEST_REMOVE_BEFORE_CANCEL_AND_WAIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_cancelable_task_manager_test_remove_before_cancel_and_wait_test_test_info() {
    *CANCELABLE_TASK_MANAGER_TEST_REMOVE_BEFORE_CANCEL_AND_WAIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCancelableTaskManagerTestRemoveBeforeCancelAndWaitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CancelableTaskManagerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RemoveBeforeCancelAndWait".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    190,
                );
                t_2.live()
            },
            get_type_id_cancelable_task_manager_test(),
            SuiteApiResolver::<CancelableTaskManagerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                190,
            ),
            SuiteApiResolver::<CancelableTaskManagerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                190,
            ),
            UniquePtrCancelableTaskManagerTestRemoveBeforeCancelAndWaitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CancelableTaskManagerTestRemoveBeforeCancelAndWaitTest>>(TestFactoryImplVtable::<CancelableTaskManagerTestRemoveBeforeCancelAndWaitTest>::new_cancelable_task_manager_test_remove_before_cancel_and_wait_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CancelableTaskManagerTestRemoveBeforeCancelAndWaitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CancelableTaskManagerTest::construct(this as *mut CancelableTaskManagerTest);
        (*this).base.base.vptr =
            &raw const CANCELABLE_TASK_MANAGER_TEST_REMOVE_BEFORE_CANCEL_AND_WAIT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CancelableTaskManagerTest::destroy(this as *mut CancelableTaskManagerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTestRemoveBeforeCancelAndWaitTestVtable {
    pub destroy: unsafe fn(*mut CancelableTaskManagerTestRemoveBeforeCancelAndWaitTest),
    pub delete: unsafe fn(*mut CancelableTaskManagerTestRemoveBeforeCancelAndWaitTest),
    pub set_up: unsafe fn(*mut CancelableTaskManagerTestRemoveBeforeCancelAndWaitTest),
    pub tear_down: unsafe fn(*mut CancelableTaskManagerTestRemoveBeforeCancelAndWaitTest),
    pub test_body: unsafe fn(*mut CancelableTaskManagerTestRemoveBeforeCancelAndWaitTest),
    pub setup:
        unsafe fn(*mut CancelableTaskManagerTestRemoveBeforeCancelAndWaitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CANCELABLE_TASK_MANAGER_TEST_REMOVE_BEFORE_CANCEL_AND_WAIT_TEST_VTABLE: rt::Const<(
    rt::VTable<CancelableTaskManagerTestRemoveBeforeCancelAndWaitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CancelableTaskManagerTestRemoveBeforeCancelAndWaitTestVtable {
        destroy: CancelableTaskManagerTestRemoveBeforeCancelAndWaitTest::destroy,
        delete: |p0| unsafe {
            CancelableTaskManagerTestRemoveBeforeCancelAndWaitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CancelableTaskManagerTestRemoveBeforeCancelAndWaitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTestRemoveAfterCancelAndWaitTest {
    pub base: CancelableTaskManagerTest,
}

impl CancelableTaskManagerTestRemoveAfterCancelAndWaitTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut result1 = AtomicUsize::from_d(0);
        rt::object!(
            runner1 = ThreadedRunner::construct(CancelableTaskManagerTest::new_task(
                this as *mut CancelableTaskManagerTest,
                &raw mut result1,
                TestTaskMode::DoNothing
            ))
        );
        let id = ThreadedRunner::task_id(runner1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(&raw mut gtest_ar, c"1u".as_ptr(), c"id".as_ptr(), &1, &raw const id);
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
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        206,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        check!(Thread::start(runner1 as *mut Thread), c"runner1.Start()");
        Thread::join(runner1 as *mut Thread);
        CancelableTaskManagerTest::cancel_and_wait(this as *mut CancelableTaskManagerTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TryAbortResult, TryAbortResult>(
                &raw mut gtest_ar,
                c"TryAbortResult::kTaskRemoved".as_ptr(),
                c"manager()->TryAbort(id)".as_ptr(),
                &TryAbortResult::TaskRemoved,
                &CancelableTaskManager::try_abort(
                    CancelableTaskManagerTest::manager(this as *mut CancelableTaskManagerTest),
                    id,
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        210,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, AtomicUsize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"result1".as_ptr(),
                &1,
                &raw const result1,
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
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        211,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CANCELABLE_TASK_MANAGER_TEST_REMOVE_AFTER_CANCEL_AND_WAIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_cancelable_task_manager_test_remove_after_cancel_and_wait_test_test_info() {
    *CANCELABLE_TASK_MANAGER_TEST_REMOVE_AFTER_CANCEL_AND_WAIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCancelableTaskManagerTestRemoveAfterCancelAndWaitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CancelableTaskManagerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RemoveAfterCancelAndWait".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    202,
                );
                t_2.live()
            },
            get_type_id_cancelable_task_manager_test(),
            SuiteApiResolver::<CancelableTaskManagerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                202,
            ),
            SuiteApiResolver::<CancelableTaskManagerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                202,
            ),
            UniquePtrCancelableTaskManagerTestRemoveAfterCancelAndWaitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CancelableTaskManagerTestRemoveAfterCancelAndWaitTest>>(TestFactoryImplVtable::<CancelableTaskManagerTestRemoveAfterCancelAndWaitTest>::new_cancelable_task_manager_test_remove_after_cancel_and_wait_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CancelableTaskManagerTestRemoveAfterCancelAndWaitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CancelableTaskManagerTest::construct(this as *mut CancelableTaskManagerTest);
        (*this).base.base.vptr =
            &raw const CANCELABLE_TASK_MANAGER_TEST_REMOVE_AFTER_CANCEL_AND_WAIT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CancelableTaskManagerTest::destroy(this as *mut CancelableTaskManagerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTestRemoveAfterCancelAndWaitTestVtable {
    pub destroy: unsafe fn(*mut CancelableTaskManagerTestRemoveAfterCancelAndWaitTest),
    pub delete: unsafe fn(*mut CancelableTaskManagerTestRemoveAfterCancelAndWaitTest),
    pub set_up: unsafe fn(*mut CancelableTaskManagerTestRemoveAfterCancelAndWaitTest),
    pub tear_down: unsafe fn(*mut CancelableTaskManagerTestRemoveAfterCancelAndWaitTest),
    pub test_body: unsafe fn(*mut CancelableTaskManagerTestRemoveAfterCancelAndWaitTest),
    pub setup:
        unsafe fn(*mut CancelableTaskManagerTestRemoveAfterCancelAndWaitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CANCELABLE_TASK_MANAGER_TEST_REMOVE_AFTER_CANCEL_AND_WAIT_TEST_VTABLE: rt::Const<(
    rt::VTable<CancelableTaskManagerTestRemoveAfterCancelAndWaitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CancelableTaskManagerTestRemoveAfterCancelAndWaitTestVtable {
        destroy: CancelableTaskManagerTestRemoveAfterCancelAndWaitTest::destroy,
        delete: |p0| unsafe {
            CancelableTaskManagerTestRemoveAfterCancelAndWaitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CancelableTaskManagerTestRemoveAfterCancelAndWaitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTestRemoveUnmanagedIdTest {
    pub base: CancelableTaskManagerTest,
}

impl CancelableTaskManagerTestRemoveUnmanagedIdTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TryAbortResult, TryAbortResult>(
                &raw mut gtest_ar,
                c"TryAbortResult::kTaskRemoved".as_ptr(),
                c"manager()->TryAbort(1)".as_ptr(),
                &TryAbortResult::TaskRemoved,
                &CancelableTaskManager::try_abort(
                    CancelableTaskManagerTest::manager(this as *mut CancelableTaskManagerTest),
                    1,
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        215,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TryAbortResult, TryAbortResult>(
                &raw mut gtest_ar,
                c"TryAbortResult::kTaskRemoved".as_ptr(),
                c"manager()->TryAbort(2)".as_ptr(),
                &TryAbortResult::TaskRemoved,
                &CancelableTaskManager::try_abort(
                    CancelableTaskManagerTest::manager(this as *mut CancelableTaskManagerTest),
                    2,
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        216,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        CancelableTaskManagerTest::cancel_and_wait(this as *mut CancelableTaskManagerTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TryAbortResult, TryAbortResult>(
                &raw mut gtest_ar,
                c"TryAbortResult::kTaskRemoved".as_ptr(),
                c"manager()->TryAbort(1)".as_ptr(),
                &TryAbortResult::TaskRemoved,
                &CancelableTaskManager::try_abort(
                    CancelableTaskManagerTest::manager(this as *mut CancelableTaskManagerTest),
                    1,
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        218,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TryAbortResult, TryAbortResult>(
                &raw mut gtest_ar,
                c"TryAbortResult::kTaskRemoved".as_ptr(),
                c"manager()->TryAbort(3)".as_ptr(),
                &TryAbortResult::TaskRemoved,
                &CancelableTaskManager::try_abort(
                    CancelableTaskManagerTest::manager(this as *mut CancelableTaskManagerTest),
                    3,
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        219,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CANCELABLE_TASK_MANAGER_TEST_REMOVE_UNMANAGED_ID_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_cancelable_task_manager_test_remove_unmanaged_id_test_test_info() {
    *CANCELABLE_TASK_MANAGER_TEST_REMOVE_UNMANAGED_ID_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCancelableTaskManagerTestRemoveUnmanagedIdTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CancelableTaskManagerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RemoveUnmanagedId".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    214,
                );
                t_2.live()
            },
            get_type_id_cancelable_task_manager_test(),
            SuiteApiResolver::<CancelableTaskManagerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                214,
            ),
            SuiteApiResolver::<CancelableTaskManagerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                214,
            ),
            UniquePtrCancelableTaskManagerTestRemoveUnmanagedIdTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CancelableTaskManagerTestRemoveUnmanagedIdTest>>(TestFactoryImplVtable::<CancelableTaskManagerTestRemoveUnmanagedIdTest>::new_cancelable_task_manager_test_remove_unmanaged_id_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CancelableTaskManagerTestRemoveUnmanagedIdTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CancelableTaskManagerTest::construct(this as *mut CancelableTaskManagerTest);
        (*this).base.base.vptr =
            &raw const CANCELABLE_TASK_MANAGER_TEST_REMOVE_UNMANAGED_ID_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CancelableTaskManagerTest::destroy(this as *mut CancelableTaskManagerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTestRemoveUnmanagedIdTestVtable {
    pub destroy: unsafe fn(*mut CancelableTaskManagerTestRemoveUnmanagedIdTest),
    pub delete: unsafe fn(*mut CancelableTaskManagerTestRemoveUnmanagedIdTest),
    pub set_up: unsafe fn(*mut CancelableTaskManagerTestRemoveUnmanagedIdTest),
    pub tear_down: unsafe fn(*mut CancelableTaskManagerTestRemoveUnmanagedIdTest),
    pub test_body: unsafe fn(*mut CancelableTaskManagerTestRemoveUnmanagedIdTest),
    pub setup: unsafe fn(*mut CancelableTaskManagerTestRemoveUnmanagedIdTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CANCELABLE_TASK_MANAGER_TEST_REMOVE_UNMANAGED_ID_TEST_VTABLE: rt::Const<(
    rt::VTable<CancelableTaskManagerTestRemoveUnmanagedIdTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CancelableTaskManagerTestRemoveUnmanagedIdTestVtable {
        destroy: CancelableTaskManagerTestRemoveUnmanagedIdTest::destroy,
        delete: |p0| unsafe {
            CancelableTaskManagerTestRemoveUnmanagedIdTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CancelableTaskManagerTestRemoveUnmanagedIdTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTestEmptyTryAbortAllTest {
    pub base: CancelableTaskManagerTest,
}

impl CancelableTaskManagerTestEmptyTryAbortAllTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TryAbortResult, TryAbortResult>(
                &raw mut gtest_ar,
                c"TryAbortResult::kTaskRemoved".as_ptr(),
                c"TryAbortAll()".as_ptr(),
                &TryAbortResult::TaskRemoved,
                &CancelableTaskManagerTest::try_abort_all(this as *mut CancelableTaskManagerTest),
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
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        223,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        CancelableTaskManagerTest::cancel_and_wait(this as *mut CancelableTaskManagerTest);
    }
}

pub static CANCELABLE_TASK_MANAGER_TEST_EMPTY_TRY_ABORT_ALL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_cancelable_task_manager_test_empty_try_abort_all_test_test_info() {
    *CANCELABLE_TASK_MANAGER_TEST_EMPTY_TRY_ABORT_ALL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCancelableTaskManagerTestEmptyTryAbortAllTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CancelableTaskManagerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EmptyTryAbortAll".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    222,
                );
                t_2.live()
            },
            get_type_id_cancelable_task_manager_test(),
            SuiteApiResolver::<CancelableTaskManagerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                222,
            ),
            SuiteApiResolver::<CancelableTaskManagerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                222,
            ),
            UniquePtrCancelableTaskManagerTestEmptyTryAbortAllTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CancelableTaskManagerTestEmptyTryAbortAllTest>>(TestFactoryImplVtable::<CancelableTaskManagerTestEmptyTryAbortAllTest>::new_cancelable_task_manager_test_empty_try_abort_all_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CancelableTaskManagerTestEmptyTryAbortAllTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CancelableTaskManagerTest::construct(this as *mut CancelableTaskManagerTest);
        (*this).base.base.vptr =
            &raw const CANCELABLE_TASK_MANAGER_TEST_EMPTY_TRY_ABORT_ALL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CancelableTaskManagerTest::destroy(this as *mut CancelableTaskManagerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTestEmptyTryAbortAllTestVtable {
    pub destroy: unsafe fn(*mut CancelableTaskManagerTestEmptyTryAbortAllTest),
    pub delete: unsafe fn(*mut CancelableTaskManagerTestEmptyTryAbortAllTest),
    pub set_up: unsafe fn(*mut CancelableTaskManagerTestEmptyTryAbortAllTest),
    pub tear_down: unsafe fn(*mut CancelableTaskManagerTestEmptyTryAbortAllTest),
    pub test_body: unsafe fn(*mut CancelableTaskManagerTestEmptyTryAbortAllTest),
    pub setup: unsafe fn(*mut CancelableTaskManagerTestEmptyTryAbortAllTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CANCELABLE_TASK_MANAGER_TEST_EMPTY_TRY_ABORT_ALL_TEST_VTABLE: rt::Const<(
    rt::VTable<CancelableTaskManagerTestEmptyTryAbortAllTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CancelableTaskManagerTestEmptyTryAbortAllTestVtable {
        destroy: CancelableTaskManagerTestEmptyTryAbortAllTest::destroy,
        delete: |p0| unsafe {
            CancelableTaskManagerTestEmptyTryAbortAllTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CancelableTaskManagerTestEmptyTryAbortAllTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTestThreadedMultipleTasksNotRunTryAbortAllTest {
    pub base: CancelableTaskManagerTest,
}

impl CancelableTaskManagerTestThreadedMultipleTasksNotRunTryAbortAllTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut result1 = AtomicUsize::from_d(0);
        let mut result2 = AtomicUsize::from_d(0);
        rt::object!(
            runner1 = ThreadedRunner::construct(CancelableTaskManagerTest::new_task(
                this as *mut CancelableTaskManagerTest,
                &raw mut result1,
                TestTaskMode::CheckNotRun
            ))
        );
        rt::object!(
            runner2 = ThreadedRunner::construct(CancelableTaskManagerTest::new_task(
                this as *mut CancelableTaskManagerTest,
                &raw mut result2,
                TestTaskMode::CheckNotRun
            ))
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TryAbortResult, TryAbortResult>(
                &raw mut gtest_ar,
                c"TryAbortResult::kTaskAborted".as_ptr(),
                c"TryAbortAll()".as_ptr(),
                &TryAbortResult::TaskAborted,
                &CancelableTaskManagerTest::try_abort_all(this as *mut CancelableTaskManagerTest),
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
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        232,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Tasks are canceled, hence the runner will bail out and not update result.
        check!(Thread::start(runner1 as *mut Thread), c"runner1.Start()");
        check!(Thread::start(runner2 as *mut Thread), c"runner2.Start()");
        Thread::join(runner1 as *mut Thread);
        Thread::join(runner2 as *mut Thread);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, AtomicUsize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"result1".as_ptr(),
                &0,
                &raw const result1,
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
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        238,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, AtomicUsize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"result2".as_ptr(),
                &0,
                &raw const result2,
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
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        239,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        CancelableTaskManagerTest::cancel_and_wait(this as *mut CancelableTaskManagerTest);
    }
}

pub static CANCELABLE_TASK_MANAGER_TEST_THREADED_MULTIPLE_TASKS_NOT_RUN_TRY_ABORT_ALL_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_cancelable_task_manager_test_threaded_multiple_tasks_not_run_try_abort_all_test_test_info() {
    *CANCELABLE_TASK_MANAGER_TEST_THREADED_MULTIPLE_TASKS_NOT_RUN_TRY_ABORT_ALL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCancelableTaskManagerTestThreadedMultipleTasksNotRunTryAbortAllTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CancelableTaskManagerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ThreadedMultipleTasksNotRunTryAbortAll".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    227,
                );
                t_2.live()
            },
            get_type_id_cancelable_task_manager_test(),
            SuiteApiResolver::<CancelableTaskManagerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                227,
            ),
            SuiteApiResolver::<CancelableTaskManagerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                227,
            ),
            UniquePtrCancelableTaskManagerTestThreadedMultipleTasksNotRunTryAbortAllTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CancelableTaskManagerTestThreadedMultipleTasksNotRunTryAbortAllTest>>(TestFactoryImplVtable::<CancelableTaskManagerTestThreadedMultipleTasksNotRunTryAbortAllTest>::new_cancelable_task_manager_test_threaded_multiple_tasks_not_run_try_abort_all_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CancelableTaskManagerTestThreadedMultipleTasksNotRunTryAbortAllTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CancelableTaskManagerTest::construct(this as *mut CancelableTaskManagerTest);
        (*this).base.base.vptr =
            &raw const CANCELABLE_TASK_MANAGER_TEST_THREADED_MULTIPLE_TASKS_NOT_RUN_TRY_ABORT_ALL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CancelableTaskManagerTest::destroy(this as *mut CancelableTaskManagerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTestThreadedMultipleTasksNotRunTryAbortAllTestVtable {
    pub destroy: unsafe fn(*mut CancelableTaskManagerTestThreadedMultipleTasksNotRunTryAbortAllTest),
    pub delete: unsafe fn(*mut CancelableTaskManagerTestThreadedMultipleTasksNotRunTryAbortAllTest),
    pub set_up: unsafe fn(*mut CancelableTaskManagerTestThreadedMultipleTasksNotRunTryAbortAllTest),
    pub tear_down: unsafe fn(*mut CancelableTaskManagerTestThreadedMultipleTasksNotRunTryAbortAllTest),
    pub test_body: unsafe fn(*mut CancelableTaskManagerTestThreadedMultipleTasksNotRunTryAbortAllTest),
    pub setup: unsafe fn(
        *mut CancelableTaskManagerTestThreadedMultipleTasksNotRunTryAbortAllTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CANCELABLE_TASK_MANAGER_TEST_THREADED_MULTIPLE_TASKS_NOT_RUN_TRY_ABORT_ALL_TEST_VTABLE: rt::Const<(
    rt::VTable<CancelableTaskManagerTestThreadedMultipleTasksNotRunTryAbortAllTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CancelableTaskManagerTestThreadedMultipleTasksNotRunTryAbortAllTestVtable {
        destroy: CancelableTaskManagerTestThreadedMultipleTasksNotRunTryAbortAllTest::destroy,
        delete: |p0| unsafe {
            CancelableTaskManagerTestThreadedMultipleTasksNotRunTryAbortAllTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CancelableTaskManagerTestThreadedMultipleTasksNotRunTryAbortAllTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTestThreadedMultipleTasksStartedTryAbortAllTest {
    pub base: CancelableTaskManagerTest,
}

impl CancelableTaskManagerTestThreadedMultipleTasksStartedTryAbortAllTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut result1 = AtomicUsize::from_d(0);
        let mut result2 = AtomicUsize::from_d(0);
        rt::object!(
            runner1 = ThreadedRunner::construct(CancelableTaskManagerTest::new_task(
                this as *mut CancelableTaskManagerTest,
                &raw mut result1,
                TestTaskMode::WaitTillCancelTriggered
            ))
        );
        rt::object!(
            runner2 = ThreadedRunner::construct(CancelableTaskManagerTest::new_task(
                this as *mut CancelableTaskManagerTest,
                &raw mut result2,
                TestTaskMode::WaitTillCancelTriggered
            ))
        );
        check!(Thread::start(runner1 as *mut Thread), c"runner1.Start()");
        // Busy wait on result to make sure task1 is done.
        while AtomicBaseUsize::load(&raw const result1.base.base, MEMORY_ORDER_SEQ_CST) == 0 {}
        // If the task saw that we triggered the cancel and finished *before* the
        // actual cancel happened, we get {TaskAborted}. Otherwise, we get
        // {TaskRunning}.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcherVariadicMatcher::call::<
                TryAbortResult,
                VariadicMatcher<EqMatcher<TryAbortResult>>,
                0,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<VariadicMatcher<EqMatcher<TryAbortResult>>>(any_of::<
                    EqMatcher<TryAbortResult>,
                >(
                    eq::<TryAbortResult>(TryAbortResult::TaskAborted),
                    eq::<TryAbortResult>(TryAbortResult::TaskRunning),
                )),
                c"TryAbortAll()".as_ptr(),
                &CancelableTaskManagerTest::try_abort_all(this as *mut CancelableTaskManagerTest),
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
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        257,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        check!(Thread::start(runner2 as *mut Thread), c"runner2.Start()");
        Thread::join(runner1 as *mut Thread);
        Thread::join(runner2 as *mut Thread);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, AtomicUsize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"result1".as_ptr(),
                &1,
                &raw const result1,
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
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        261,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, AtomicUsize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"result2".as_ptr(),
                &0,
                &raw const result2,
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
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        262,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        CancelableTaskManagerTest::cancel_and_wait(this as *mut CancelableTaskManagerTest);
    }
}

pub static CANCELABLE_TASK_MANAGER_TEST_THREADED_MULTIPLE_TASKS_STARTED_TRY_ABORT_ALL_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_cancelable_task_manager_test_threaded_multiple_tasks_started_try_abort_all_test_test_info() {
    *CANCELABLE_TASK_MANAGER_TEST_THREADED_MULTIPLE_TASKS_STARTED_TRY_ABORT_ALL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCancelableTaskManagerTestThreadedMultipleTasksStartedTryAbortAllTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CancelableTaskManagerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ThreadedMultipleTasksStartedTryAbortAll".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    243,
                );
                t_2.live()
            },
            get_type_id_cancelable_task_manager_test(),
            SuiteApiResolver::<CancelableTaskManagerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                243,
            ),
            SuiteApiResolver::<CancelableTaskManagerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                243,
            ),
            UniquePtrCancelableTaskManagerTestThreadedMultipleTasksStartedTryAbortAllTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CancelableTaskManagerTestThreadedMultipleTasksStartedTryAbortAllTest>>(TestFactoryImplVtable::<CancelableTaskManagerTestThreadedMultipleTasksStartedTryAbortAllTest>::new_cancelable_task_manager_test_threaded_multiple_tasks_started_try_abort_all_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CancelableTaskManagerTestThreadedMultipleTasksStartedTryAbortAllTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CancelableTaskManagerTest::construct(this as *mut CancelableTaskManagerTest);
        (*this).base.base.vptr =
            &raw const CANCELABLE_TASK_MANAGER_TEST_THREADED_MULTIPLE_TASKS_STARTED_TRY_ABORT_ALL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CancelableTaskManagerTest::destroy(this as *mut CancelableTaskManagerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTestThreadedMultipleTasksStartedTryAbortAllTestVtable {
    pub destroy: unsafe fn(*mut CancelableTaskManagerTestThreadedMultipleTasksStartedTryAbortAllTest),
    pub delete: unsafe fn(*mut CancelableTaskManagerTestThreadedMultipleTasksStartedTryAbortAllTest),
    pub set_up: unsafe fn(*mut CancelableTaskManagerTestThreadedMultipleTasksStartedTryAbortAllTest),
    pub tear_down: unsafe fn(*mut CancelableTaskManagerTestThreadedMultipleTasksStartedTryAbortAllTest),
    pub test_body: unsafe fn(*mut CancelableTaskManagerTestThreadedMultipleTasksStartedTryAbortAllTest),
    pub setup: unsafe fn(
        *mut CancelableTaskManagerTestThreadedMultipleTasksStartedTryAbortAllTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CANCELABLE_TASK_MANAGER_TEST_THREADED_MULTIPLE_TASKS_STARTED_TRY_ABORT_ALL_TEST_VTABLE: rt::Const<(
    rt::VTable<CancelableTaskManagerTestThreadedMultipleTasksStartedTryAbortAllTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CancelableTaskManagerTestThreadedMultipleTasksStartedTryAbortAllTestVtable {
        destroy: CancelableTaskManagerTestThreadedMultipleTasksStartedTryAbortAllTest::destroy,
        delete: |p0| unsafe {
            CancelableTaskManagerTestThreadedMultipleTasksStartedTryAbortAllTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CancelableTaskManagerTestThreadedMultipleTasksStartedTryAbortAllTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
