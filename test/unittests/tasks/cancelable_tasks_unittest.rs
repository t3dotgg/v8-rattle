// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/tasks/cancelable-tasks-unittest.cc

use std::ptr;
use crate::include::v8_platform::Task;
use crate::lib::atomic::{AtomicBaseFalse, AtomicBool, MEMORY_ORDER_SEQ_CST, __atomic_base, __cxx_atomic_base_impl, atomic};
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
    UniquePtrCancelableTaskManagerTestThreadedMultipleTasksStartedTryAbortAllTest, allocator, default_delete,
    make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::src::base::logging::check;
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::tasks::cancelable_task::{Cancelable, CancelableTaskManager, CancelableVtable, TryAbortResult};
use crate::test_::unittests::copies::lib::memory::make_unique_test_task;
use crate::test_::unittests::copies::lib::tuple::TupleTryAbortResultEqMatcher;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_cancelable_task_manager_test;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{any_of, expect_that_2};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::eq;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestTask {
    pub base_task: Task,
    pub base_cancelable: Cancelable,
    pub result: Ptr<atomic<usize, __atomic_base<usize>>>,
    pub mode: TestTaskMode,
    pub test: Ptr<CancelableTaskManagerTest>,
}

rt::derives!(TestTask, base_task: Task);

impl TestTask {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TestTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.base_cancelable.destroy();
        Task::destroy(self);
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
        type_info: ptr::null(),
        slots: TestTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TestTask, base_cancelable) as isize),
        type_info: ptr::null(),
        slots: CancelableVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(TestTask, base_cancelable)).cast::<TestTask>().destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(TestTask, base_cancelable)).cast::<TestTask>().destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8).sub(offset_of!(TestTask, base_cancelable)).cast::<rt::c_void>(),
                );
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequentialRunner {
    pub task: unique_ptr<TestTask, default_delete<TestTask>>,
    pub task_id: usize,
}

impl SequentialRunner {
    #[inline]
    pub unsafe fn destroy(&self) { self.task.destroy::<(), (), (), ()>(); }

    #[inline]
    pub unsafe fn new(mut task: unique_ptr<TestTask, default_delete<TestTask>>) -> Self {
        let _task = rt::guard(task.p());
        let mut this = Self { task: unique_ptr::new_move(task.p()), task_id: 0 };
        this.task_id = this.task.base_cancelable.id();
        this
    }

    #[inline]
    pub unsafe fn run(&self) {
        self.task.run();
        self.task.reset::<(), (), (), ()>(Ptr::null());
    }

    #[inline]
    pub unsafe fn task_id(self) -> usize { self.task_id }
}

impl rt::Destroy for SequentialRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequentialRunner) { SequentialRunner::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedRunner {
    pub base: Thread,
    pub task: unique_ptr<TestTask, default_delete<TestTask>>,
    pub task_id: usize,
}

rt::derives!(ThreadedRunner, base: Thread);

impl ThreadedRunner {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.task.destroy::<(), (), (), ()>();
        Thread::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, mut task: unique_ptr<TestTask, default_delete<TestTask>>) {
        let _task = rt::guard(task.p());
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"runner thread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(THREADED_RUNNER_VTABLE));
        self.m().task = unique_ptr::new_move(task.p());
        self.m().task_id = self.task.base_cancelable.id();
    }

    #[inline]
    pub unsafe fn run(&self) {
        self.task.run();
        self.task.reset::<(), (), (), ()>(Ptr::null());
    }

    #[inline]
    pub unsafe fn task_id(&self) -> usize { self.task_id }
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
    unsafe fn destroy(this: *mut ThreadedRunner) { ThreadedRunner::destroy(&*this) }
}

pub static THREADED_RUNNER_VTABLE: rt::Const<(rt::VTable<ThreadedRunnerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ThreadedRunnerVtable {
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
pub struct CancelableTaskManagerTest {
    pub base: Test,
    pub manager: CancelableTaskManager,
    pub cancel_triggered: AtomicBool,
}

rt::derives!(CancelableTaskManagerTest, base: Test);

impl CancelableTaskManagerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CANCELABLE_TASK_MANAGER_TEST_VTABLE));
        self.manager.construct();
        self.m().cancel_triggered = AtomicBool::from_value(false);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CANCELABLE_TASK_MANAGER_TEST_VTABLE));
        self.manager.destroy();
        Test::destroy(self);
    }

    #[inline]
    pub unsafe fn manager(&self) -> Ptr<CancelableTaskManager> { self.manager.p() }

    #[inline]
    pub unsafe fn new_task(
        &self,
        result: Ptr<atomic<usize, __atomic_base<usize>>>,
        mode: TestTaskMode,
    ) -> unique_ptr<TestTask, default_delete<TestTask>> {
        make_unique_test_task(self.p(), result, mode)
    }

    #[inline]
    pub unsafe fn cancel_and_wait(&self) {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
            &self.cancel_triggered,
            true,
            MEMORY_ORDER_SEQ_CST,
        );
        self.manager.cancel_and_wait();
    }

    #[inline]
    pub unsafe fn try_abort_all(&self) -> TryAbortResult {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
            &self.cancel_triggered,
            true,
            MEMORY_ORDER_SEQ_CST,
        );
        self.manager.try_abort_all()
    }

    #[inline]
    pub unsafe fn cancel_triggered(&self) -> bool {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.cancel_triggered, MEMORY_ORDER_SEQ_CST)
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
        type_info: ptr::null(),
        slots: CancelableTaskManagerTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

impl TestTask {
    pub unsafe fn construct(
        &self,
        test: Ptr<CancelableTaskManagerTest>,
        result: Ptr<atomic<usize, __atomic_base<usize>>>,
        mode: TestTaskMode,
    ) {
        *self.p().cast::<Task>().m() = Task::new();
        self.base_cancelable.construct(test.manager());
        self.m().vptr = Ptr::new(rt::table!(TEST_TASK_VTABLE));
        self.m().base_cancelable.vptr = Ptr::new(rt::table!(TEST_TASK_VTABLE, 1));
        self.m().result = result;
        self.m().mode = mode;
        self.m().test = test;
    }

    /// Task override.
    pub unsafe fn run(&self) {
        if !self.base_cancelable.try_run(Ptr::null()) {
            return;
        }
        self.result.store(self.base_cancelable.id(), MEMORY_ORDER_SEQ_CST);
        match self.mode {
            TestTaskMode::WaitTillCancelTriggered => {
                // Simple busy wait until the main thread tried to cancel.
                while !self.test.cancel_triggered() {}
            }
            TestTaskMode::CheckNotRun => {
                // Check that we never execute {run_internal}.
                expect_true_2!(false, c"../../test/unittests/tasks/cancelable-tasks-unittest.cc", c"false", 114);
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

rt::derives!(CancelableTaskManagerTestEmptyCancelableTaskManagerTest, base: CancelableTaskManagerTest);

impl CancelableTaskManagerTestEmptyCancelableTaskManagerTest {
    pub unsafe fn test_body(&self) { self.cancel_and_wait(); }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CancelableTaskManagerTest".p(), rt::zeroed!(allocator<i8>))).0), c"EmptyCancelableTaskManager".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 123)).0), get_type_id_cancelable_task_manager_test(), SuiteApiResolver::<CancelableTaskManagerTest>::get_set_up_case_or_suite(c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".p(), 123), SuiteApiResolver::<CancelableTaskManagerTest>::get_tear_down_case_or_suite(c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".p(), 123), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCancelableTaskManagerTestEmptyCancelableTaskManagerTest>(TestFactoryImpl::<CancelableTaskManagerTestEmptyCancelableTaskManagerTest>::new_cancelable_task_manager_test_empty_cancelable_task_manager_test())).0).release().cast())
    };
}

impl CancelableTaskManagerTestEmptyCancelableTaskManagerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CancelableTaskManagerTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CANCELABLE_TASK_MANAGER_TEST_EMPTY_CANCELABLE_TASK_MANAGER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CancelableTaskManagerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CancelableTaskManagerTestEmptyCancelableTaskManagerTestVtable {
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
pub struct CancelableTaskManagerTestSequentialCancelAndWaitTest {
    pub base: CancelableTaskManagerTest,
}

rt::derives!(CancelableTaskManagerTestSequentialCancelAndWaitTest, base: CancelableTaskManagerTest);

impl CancelableTaskManagerTestSequentialCancelAndWaitTest {
    pub unsafe fn test_body(&self) {
        let mut result1 = atomic::<usize, __atomic_base<usize>>::from_value(0);
        rt::scoped!(
            SequentialRunner,
            runner1 = SequentialRunner::new(self.new_task(result1.p(), TestTaskMode::CheckNotRun))
        );
        expect_eq!(Ptr::to(&mut 0), result1.p(), u32, atomic<usize, __atomic_base<usize>>, c"0u", c"result1", c"../../test/unittests/tasks/cancelable-tasks-unittest.cc", 130);
        self.cancel_and_wait();
        expect_eq!(Ptr::to(&mut 0), result1.p(), u32, atomic<usize, __atomic_base<usize>>, c"0u", c"result1", c"../../test/unittests/tasks/cancelable-tasks-unittest.cc", 132);
        runner1.run();
        expect_eq_2!(Ptr::to(&mut 0), result1.p(), u32, atomic<usize, __atomic_base<usize>>, c"0u", c"result1", c"../../test/unittests/tasks/cancelable-tasks-unittest.cc", 134);
    }
}

pub static CANCELABLE_TASK_MANAGER_TEST_SEQUENTIAL_CANCEL_AND_WAIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_cancelable_task_manager_test_sequential_cancel_and_wait_test_test_info() {
    *CANCELABLE_TASK_MANAGER_TEST_SEQUENTIAL_CANCEL_AND_WAIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CancelableTaskManagerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SequentialCancelAndWait".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 127)).0), get_type_id_cancelable_task_manager_test(), SuiteApiResolver::<CancelableTaskManagerTest>::get_set_up_case_or_suite(c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".p(), 127), SuiteApiResolver::<CancelableTaskManagerTest>::get_tear_down_case_or_suite(c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".p(), 127), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCancelableTaskManagerTestSequentialCancelAndWaitTest>(TestFactoryImpl::<CancelableTaskManagerTestSequentialCancelAndWaitTest>::new_cancelable_task_manager_test_sequential_cancel_and_wait_test())).0).release().cast())
    };
}

impl CancelableTaskManagerTestSequentialCancelAndWaitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CancelableTaskManagerTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CANCELABLE_TASK_MANAGER_TEST_SEQUENTIAL_CANCEL_AND_WAIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CancelableTaskManagerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CancelableTaskManagerTestSequentialCancelAndWaitTestVtable {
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
pub struct CancelableTaskManagerTestSequentialMultipleTasksTest {
    pub base: CancelableTaskManagerTest,
}

rt::derives!(CancelableTaskManagerTestSequentialMultipleTasksTest, base: CancelableTaskManagerTest);

impl CancelableTaskManagerTestSequentialMultipleTasksTest {
    pub unsafe fn test_body(&self) {
        let mut result1 = atomic::<usize, __atomic_base<usize>>::from_value(0);
        let mut result2 = atomic::<usize, __atomic_base<usize>>::from_value(0);
        rt::scoped!(
            SequentialRunner,
            runner1 = SequentialRunner::new(self.new_task(result1.p(), TestTaskMode::DoNothing))
        );
        rt::scoped!(
            SequentialRunner,
            runner2 = SequentialRunner::new(self.new_task(result2.p(), TestTaskMode::DoNothing))
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut runner1.task_id()),
            u32,
            usize,
            c"1u",
            c"runner1.task_id()",
            c"../../test/unittests/tasks/cancelable-tasks-unittest.cc",
            142
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut runner2.task_id()),
            u32,
            usize,
            c"2u",
            c"runner2.task_id()",
            c"../../test/unittests/tasks/cancelable-tasks-unittest.cc",
            143
        );
        expect_eq!(Ptr::to(&mut 0), result1.p(), u32, atomic<usize, __atomic_base<usize>>, c"0u", c"result1", c"../../test/unittests/tasks/cancelable-tasks-unittest.cc", 145);
        runner1.run();
        expect_eq!(Ptr::to(&mut 1), result1.p(), u32, atomic<usize, __atomic_base<usize>>, c"1u", c"result1", c"../../test/unittests/tasks/cancelable-tasks-unittest.cc", 147);
        expect_eq!(Ptr::to(&mut 0), result2.p(), u32, atomic<usize, __atomic_base<usize>>, c"0u", c"result2", c"../../test/unittests/tasks/cancelable-tasks-unittest.cc", 149);
        runner2.run();
        expect_eq!(Ptr::to(&mut 2), result2.p(), u32, atomic<usize, __atomic_base<usize>>, c"2u", c"result2", c"../../test/unittests/tasks/cancelable-tasks-unittest.cc", 151);
        self.cancel_and_wait();
        expect_eq!(
            Ptr::to(&mut TryAbortResult::TaskRemoved),
            Ptr::to(&mut self.manager().try_abort(1)),
            TryAbortResult,
            TryAbortResult,
            c"TryAbortResult::kTaskRemoved",
            c"manager()->TryAbort(1)",
            c"../../test/unittests/tasks/cancelable-tasks-unittest.cc",
            154
        );
        expect_eq_2!(
            Ptr::to(&mut TryAbortResult::TaskRemoved),
            Ptr::to(&mut self.manager().try_abort(2)),
            TryAbortResult,
            TryAbortResult,
            c"TryAbortResult::kTaskRemoved",
            c"manager()->TryAbort(2)",
            c"../../test/unittests/tasks/cancelable-tasks-unittest.cc",
            155
        );
    }
}

pub static CANCELABLE_TASK_MANAGER_TEST_SEQUENTIAL_MULTIPLE_TASKS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_cancelable_task_manager_test_sequential_multiple_tasks_test_test_info() {
    *CANCELABLE_TASK_MANAGER_TEST_SEQUENTIAL_MULTIPLE_TASKS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CancelableTaskManagerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SequentialMultipleTasks".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 137)).0), get_type_id_cancelable_task_manager_test(), SuiteApiResolver::<CancelableTaskManagerTest>::get_set_up_case_or_suite(c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".p(), 137), SuiteApiResolver::<CancelableTaskManagerTest>::get_tear_down_case_or_suite(c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".p(), 137), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCancelableTaskManagerTestSequentialMultipleTasksTest>(TestFactoryImpl::<CancelableTaskManagerTestSequentialMultipleTasksTest>::new_cancelable_task_manager_test_sequential_multiple_tasks_test())).0).release().cast())
    };
}

impl CancelableTaskManagerTestSequentialMultipleTasksTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CancelableTaskManagerTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CANCELABLE_TASK_MANAGER_TEST_SEQUENTIAL_MULTIPLE_TASKS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CancelableTaskManagerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CancelableTaskManagerTestSequentialMultipleTasksTestVtable {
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
pub struct CancelableTaskManagerTestThreadedMultipleTasksStartedTest {
    pub base: CancelableTaskManagerTest,
}

rt::derives!(CancelableTaskManagerTestThreadedMultipleTasksStartedTest, base: CancelableTaskManagerTest);

impl CancelableTaskManagerTestThreadedMultipleTasksStartedTest {
    pub unsafe fn test_body(&self) {
        let mut result1 = atomic::<usize, __atomic_base<usize>>::from_value(0);
        let mut result2 = atomic::<usize, __atomic_base<usize>>::from_value(0);
        rt::object!(
            runner1 = ThreadedRunner::construct(self.new_task(result1.p(), TestTaskMode::WaitTillCancelTriggered))
        );
        rt::object!(
            runner2 = ThreadedRunner::construct(self.new_task(result2.p(), TestTaskMode::WaitTillCancelTriggered))
        );
        check!(runner1.start(), c"runner1.Start()");
        check!(runner2.start(), c"runner2.Start()");
        // Busy wait on result to make sure both tasks are done.
        while result1.load(MEMORY_ORDER_SEQ_CST) == 0 || result2.load(MEMORY_ORDER_SEQ_CST) == 0 {}
        self.cancel_and_wait();
        runner1.join();
        runner2.join();
        expect_eq!(Ptr::to(&mut 1), result1.p(), u32, atomic<usize, __atomic_base<usize>>, c"1u", c"result1", c"../../test/unittests/tasks/cancelable-tasks-unittest.cc", 171);
        expect_eq_2!(Ptr::to(&mut 2), result2.p(), u32, atomic<usize, __atomic_base<usize>>, c"2u", c"result2", c"../../test/unittests/tasks/cancelable-tasks-unittest.cc", 172);
    }
}

pub static CANCELABLE_TASK_MANAGER_TEST_THREADED_MULTIPLE_TASKS_STARTED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_cancelable_task_manager_test_threaded_multiple_tasks_started_test_test_info() {
    *CANCELABLE_TASK_MANAGER_TEST_THREADED_MULTIPLE_TASKS_STARTED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CancelableTaskManagerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ThreadedMultipleTasksStarted".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 158)).0), get_type_id_cancelable_task_manager_test(), SuiteApiResolver::<CancelableTaskManagerTest>::get_set_up_case_or_suite(c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".p(), 158), SuiteApiResolver::<CancelableTaskManagerTest>::get_tear_down_case_or_suite(c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".p(), 158), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCancelableTaskManagerTestThreadedMultipleTasksStartedTest>(TestFactoryImpl::<CancelableTaskManagerTestThreadedMultipleTasksStartedTest>::new_cancelable_task_manager_test_threaded_multiple_tasks_started_test())).0).release().cast())
    };
}

impl CancelableTaskManagerTestThreadedMultipleTasksStartedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CancelableTaskManagerTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CANCELABLE_TASK_MANAGER_TEST_THREADED_MULTIPLE_TASKS_STARTED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CancelableTaskManagerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CancelableTaskManagerTestThreadedMultipleTasksStartedTestVtable {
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
pub struct CancelableTaskManagerTestThreadedMultipleTasksNotRunTest {
    pub base: CancelableTaskManagerTest,
}

rt::derives!(CancelableTaskManagerTestThreadedMultipleTasksNotRunTest, base: CancelableTaskManagerTest);

impl CancelableTaskManagerTestThreadedMultipleTasksNotRunTest {
    pub unsafe fn test_body(&self) {
        let mut result1 = atomic::<usize, __atomic_base<usize>>::from_value(0);
        let mut result2 = atomic::<usize, __atomic_base<usize>>::from_value(0);
        rt::object!(runner1 = ThreadedRunner::construct(self.new_task(result1.p(), TestTaskMode::CheckNotRun)));
        rt::object!(runner2 = ThreadedRunner::construct(self.new_task(result2.p(), TestTaskMode::CheckNotRun)));
        self.cancel_and_wait();
        // Tasks are canceled, hence the runner will bail out and not update result.
        check!(runner1.start(), c"runner1.Start()");
        check!(runner2.start(), c"runner2.Start()");
        runner1.join();
        runner2.join();
        expect_eq!(Ptr::to(&mut 0), result1.p(), u32, atomic<usize, __atomic_base<usize>>, c"0u", c"result1", c"../../test/unittests/tasks/cancelable-tasks-unittest.cc", 186);
        expect_eq_2!(Ptr::to(&mut 0), result2.p(), u32, atomic<usize, __atomic_base<usize>>, c"0u", c"result2", c"../../test/unittests/tasks/cancelable-tasks-unittest.cc", 187);
    }
}

pub static CANCELABLE_TASK_MANAGER_TEST_THREADED_MULTIPLE_TASKS_NOT_RUN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_cancelable_task_manager_test_threaded_multiple_tasks_not_run_test_test_info() {
    *CANCELABLE_TASK_MANAGER_TEST_THREADED_MULTIPLE_TASKS_NOT_RUN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CancelableTaskManagerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ThreadedMultipleTasksNotRun".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 175)).0), get_type_id_cancelable_task_manager_test(), SuiteApiResolver::<CancelableTaskManagerTest>::get_set_up_case_or_suite(c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".p(), 175), SuiteApiResolver::<CancelableTaskManagerTest>::get_tear_down_case_or_suite(c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".p(), 175), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCancelableTaskManagerTestThreadedMultipleTasksNotRunTest>(TestFactoryImpl::<CancelableTaskManagerTestThreadedMultipleTasksNotRunTest>::new_cancelable_task_manager_test_threaded_multiple_tasks_not_run_test())).0).release().cast())
    };
}

impl CancelableTaskManagerTestThreadedMultipleTasksNotRunTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CancelableTaskManagerTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CANCELABLE_TASK_MANAGER_TEST_THREADED_MULTIPLE_TASKS_NOT_RUN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CancelableTaskManagerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CancelableTaskManagerTestThreadedMultipleTasksNotRunTestVtable {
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
pub struct CancelableTaskManagerTestRemoveBeforeCancelAndWaitTest {
    pub base: CancelableTaskManagerTest,
}

rt::derives!(CancelableTaskManagerTestRemoveBeforeCancelAndWaitTest, base: CancelableTaskManagerTest);

impl CancelableTaskManagerTestRemoveBeforeCancelAndWaitTest {
    pub unsafe fn test_body(&self) {
        let mut result1 = atomic::<usize, __atomic_base<usize>>::from_value(0);
        rt::object!(runner1 = ThreadedRunner::construct(self.new_task(result1.p(), TestTaskMode::CheckNotRun)));
        let id = runner1.task_id();
        expect_eq!(
            Ptr::to(&mut 1),
            id.p(),
            u32,
            usize,
            c"1u",
            c"id",
            c"../../test/unittests/tasks/cancelable-tasks-unittest.cc",
            194
        );
        expect_eq!(
            Ptr::to(&mut TryAbortResult::TaskAborted),
            Ptr::to(&mut self.manager().try_abort(id)),
            TryAbortResult,
            TryAbortResult,
            c"TryAbortResult::kTaskAborted",
            c"manager()->TryAbort(id)",
            c"../../test/unittests/tasks/cancelable-tasks-unittest.cc",
            195
        );
        check!(runner1.start(), c"runner1.Start()");
        runner1.join();
        self.cancel_and_wait();
        expect_eq_2!(Ptr::to(&mut 0), result1.p(), u32, atomic<usize, __atomic_base<usize>>, c"0u", c"result1", c"../../test/unittests/tasks/cancelable-tasks-unittest.cc", 199);
    }
}

pub static CANCELABLE_TASK_MANAGER_TEST_REMOVE_BEFORE_CANCEL_AND_WAIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_cancelable_task_manager_test_remove_before_cancel_and_wait_test_test_info() {
    *CANCELABLE_TASK_MANAGER_TEST_REMOVE_BEFORE_CANCEL_AND_WAIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CancelableTaskManagerTest".p(), rt::zeroed!(allocator<i8>))).0), c"RemoveBeforeCancelAndWait".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 190)).0), get_type_id_cancelable_task_manager_test(), SuiteApiResolver::<CancelableTaskManagerTest>::get_set_up_case_or_suite(c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".p(), 190), SuiteApiResolver::<CancelableTaskManagerTest>::get_tear_down_case_or_suite(c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".p(), 190), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCancelableTaskManagerTestRemoveBeforeCancelAndWaitTest>(TestFactoryImpl::<CancelableTaskManagerTestRemoveBeforeCancelAndWaitTest>::new_cancelable_task_manager_test_remove_before_cancel_and_wait_test())).0).release().cast())
    };
}

impl CancelableTaskManagerTestRemoveBeforeCancelAndWaitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CancelableTaskManagerTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CANCELABLE_TASK_MANAGER_TEST_REMOVE_BEFORE_CANCEL_AND_WAIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CancelableTaskManagerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CancelableTaskManagerTestRemoveBeforeCancelAndWaitTestVtable {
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
pub struct CancelableTaskManagerTestRemoveAfterCancelAndWaitTest {
    pub base: CancelableTaskManagerTest,
}

rt::derives!(CancelableTaskManagerTestRemoveAfterCancelAndWaitTest, base: CancelableTaskManagerTest);

impl CancelableTaskManagerTestRemoveAfterCancelAndWaitTest {
    pub unsafe fn test_body(&self) {
        let mut result1 = atomic::<usize, __atomic_base<usize>>::from_value(0);
        rt::object!(runner1 = ThreadedRunner::construct(self.new_task(result1.p(), TestTaskMode::DoNothing)));
        let id = runner1.task_id();
        expect_eq!(
            Ptr::to(&mut 1),
            id.p(),
            u32,
            usize,
            c"1u",
            c"id",
            c"../../test/unittests/tasks/cancelable-tasks-unittest.cc",
            206
        );
        check!(runner1.start(), c"runner1.Start()");
        runner1.join();
        self.cancel_and_wait();
        expect_eq!(
            Ptr::to(&mut TryAbortResult::TaskRemoved),
            Ptr::to(&mut self.manager().try_abort(id)),
            TryAbortResult,
            TryAbortResult,
            c"TryAbortResult::kTaskRemoved",
            c"manager()->TryAbort(id)",
            c"../../test/unittests/tasks/cancelable-tasks-unittest.cc",
            210
        );
        expect_eq_2!(Ptr::to(&mut 1), result1.p(), u32, atomic<usize, __atomic_base<usize>>, c"1u", c"result1", c"../../test/unittests/tasks/cancelable-tasks-unittest.cc", 211);
    }
}

pub static CANCELABLE_TASK_MANAGER_TEST_REMOVE_AFTER_CANCEL_AND_WAIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_cancelable_task_manager_test_remove_after_cancel_and_wait_test_test_info() {
    *CANCELABLE_TASK_MANAGER_TEST_REMOVE_AFTER_CANCEL_AND_WAIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CancelableTaskManagerTest".p(), rt::zeroed!(allocator<i8>))).0), c"RemoveAfterCancelAndWait".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 202)).0), get_type_id_cancelable_task_manager_test(), SuiteApiResolver::<CancelableTaskManagerTest>::get_set_up_case_or_suite(c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".p(), 202), SuiteApiResolver::<CancelableTaskManagerTest>::get_tear_down_case_or_suite(c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".p(), 202), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCancelableTaskManagerTestRemoveAfterCancelAndWaitTest>(TestFactoryImpl::<CancelableTaskManagerTestRemoveAfterCancelAndWaitTest>::new_cancelable_task_manager_test_remove_after_cancel_and_wait_test())).0).release().cast())
    };
}

impl CancelableTaskManagerTestRemoveAfterCancelAndWaitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CancelableTaskManagerTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CANCELABLE_TASK_MANAGER_TEST_REMOVE_AFTER_CANCEL_AND_WAIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CancelableTaskManagerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CancelableTaskManagerTestRemoveAfterCancelAndWaitTestVtable {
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
pub struct CancelableTaskManagerTestRemoveUnmanagedIdTest {
    pub base: CancelableTaskManagerTest,
}

rt::derives!(CancelableTaskManagerTestRemoveUnmanagedIdTest, base: CancelableTaskManagerTest);

impl CancelableTaskManagerTestRemoveUnmanagedIdTest {
    pub unsafe fn test_body(&self) {
        expect_eq!(
            Ptr::to(&mut TryAbortResult::TaskRemoved),
            Ptr::to(&mut self.manager().try_abort(1)),
            TryAbortResult,
            TryAbortResult,
            c"TryAbortResult::kTaskRemoved",
            c"manager()->TryAbort(1)",
            c"../../test/unittests/tasks/cancelable-tasks-unittest.cc",
            215
        );
        expect_eq!(
            Ptr::to(&mut TryAbortResult::TaskRemoved),
            Ptr::to(&mut self.manager().try_abort(2)),
            TryAbortResult,
            TryAbortResult,
            c"TryAbortResult::kTaskRemoved",
            c"manager()->TryAbort(2)",
            c"../../test/unittests/tasks/cancelable-tasks-unittest.cc",
            216
        );
        self.cancel_and_wait();
        expect_eq!(
            Ptr::to(&mut TryAbortResult::TaskRemoved),
            Ptr::to(&mut self.manager().try_abort(1)),
            TryAbortResult,
            TryAbortResult,
            c"TryAbortResult::kTaskRemoved",
            c"manager()->TryAbort(1)",
            c"../../test/unittests/tasks/cancelable-tasks-unittest.cc",
            218
        );
        expect_eq_2!(
            Ptr::to(&mut TryAbortResult::TaskRemoved),
            Ptr::to(&mut self.manager().try_abort(3)),
            TryAbortResult,
            TryAbortResult,
            c"TryAbortResult::kTaskRemoved",
            c"manager()->TryAbort(3)",
            c"../../test/unittests/tasks/cancelable-tasks-unittest.cc",
            219
        );
    }
}

pub static CANCELABLE_TASK_MANAGER_TEST_REMOVE_UNMANAGED_ID_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_cancelable_task_manager_test_remove_unmanaged_id_test_test_info() {
    *CANCELABLE_TASK_MANAGER_TEST_REMOVE_UNMANAGED_ID_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CancelableTaskManagerTest".p(), rt::zeroed!(allocator<i8>))).0), c"RemoveUnmanagedId".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 214)).0), get_type_id_cancelable_task_manager_test(), SuiteApiResolver::<CancelableTaskManagerTest>::get_set_up_case_or_suite(c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".p(), 214), SuiteApiResolver::<CancelableTaskManagerTest>::get_tear_down_case_or_suite(c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".p(), 214), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCancelableTaskManagerTestRemoveUnmanagedIdTest>(TestFactoryImpl::<CancelableTaskManagerTestRemoveUnmanagedIdTest>::new_cancelable_task_manager_test_remove_unmanaged_id_test())).0).release().cast())
    };
}

impl CancelableTaskManagerTestRemoveUnmanagedIdTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CancelableTaskManagerTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CANCELABLE_TASK_MANAGER_TEST_REMOVE_UNMANAGED_ID_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CancelableTaskManagerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CancelableTaskManagerTestRemoveUnmanagedIdTestVtable {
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
pub struct CancelableTaskManagerTestEmptyTryAbortAllTest {
    pub base: CancelableTaskManagerTest,
}

rt::derives!(CancelableTaskManagerTestEmptyTryAbortAllTest, base: CancelableTaskManagerTest);

impl CancelableTaskManagerTestEmptyTryAbortAllTest {
    pub unsafe fn test_body(&self) {
        expect_eq!(
            Ptr::to(&mut TryAbortResult::TaskRemoved),
            Ptr::to(&mut self.try_abort_all()),
            TryAbortResult,
            TryAbortResult,
            c"TryAbortResult::kTaskRemoved",
            c"TryAbortAll()",
            c"../../test/unittests/tasks/cancelable-tasks-unittest.cc",
            223
        );
        self.cancel_and_wait();
    }
}

pub static CANCELABLE_TASK_MANAGER_TEST_EMPTY_TRY_ABORT_ALL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_cancelable_task_manager_test_empty_try_abort_all_test_test_info() {
    *CANCELABLE_TASK_MANAGER_TEST_EMPTY_TRY_ABORT_ALL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CancelableTaskManagerTest".p(), rt::zeroed!(allocator<i8>))).0), c"EmptyTryAbortAll".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 222)).0), get_type_id_cancelable_task_manager_test(), SuiteApiResolver::<CancelableTaskManagerTest>::get_set_up_case_or_suite(c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".p(), 222), SuiteApiResolver::<CancelableTaskManagerTest>::get_tear_down_case_or_suite(c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".p(), 222), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCancelableTaskManagerTestEmptyTryAbortAllTest>(TestFactoryImpl::<CancelableTaskManagerTestEmptyTryAbortAllTest>::new_cancelable_task_manager_test_empty_try_abort_all_test())).0).release().cast())
    };
}

impl CancelableTaskManagerTestEmptyTryAbortAllTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CancelableTaskManagerTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CANCELABLE_TASK_MANAGER_TEST_EMPTY_TRY_ABORT_ALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CancelableTaskManagerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CancelableTaskManagerTestEmptyTryAbortAllTestVtable {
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
pub struct CancelableTaskManagerTestThreadedMultipleTasksNotRunTryAbortAllTest {
    pub base: CancelableTaskManagerTest,
}

rt::derives!(CancelableTaskManagerTestThreadedMultipleTasksNotRunTryAbortAllTest, base: CancelableTaskManagerTest);

impl CancelableTaskManagerTestThreadedMultipleTasksNotRunTryAbortAllTest {
    pub unsafe fn test_body(&self) {
        let mut result1 = atomic::<usize, __atomic_base<usize>>::from_value(0);
        let mut result2 = atomic::<usize, __atomic_base<usize>>::from_value(0);
        rt::object!(runner1 = ThreadedRunner::construct(self.new_task(result1.p(), TestTaskMode::CheckNotRun)));
        rt::object!(runner2 = ThreadedRunner::construct(self.new_task(result2.p(), TestTaskMode::CheckNotRun)));
        expect_eq!(
            Ptr::to(&mut TryAbortResult::TaskAborted),
            Ptr::to(&mut self.try_abort_all()),
            TryAbortResult,
            TryAbortResult,
            c"TryAbortResult::kTaskAborted",
            c"TryAbortAll()",
            c"../../test/unittests/tasks/cancelable-tasks-unittest.cc",
            232
        );
        // Tasks are canceled, hence the runner will bail out and not update result.
        check!(runner1.start(), c"runner1.Start()");
        check!(runner2.start(), c"runner2.Start()");
        runner1.join();
        runner2.join();
        expect_eq!(Ptr::to(&mut 0), result1.p(), u32, atomic<usize, __atomic_base<usize>>, c"0u", c"result1", c"../../test/unittests/tasks/cancelable-tasks-unittest.cc", 238);
        expect_eq!(Ptr::to(&mut 0), result2.p(), u32, atomic<usize, __atomic_base<usize>>, c"0u", c"result2", c"../../test/unittests/tasks/cancelable-tasks-unittest.cc", 239);
        self.cancel_and_wait();
    }
}

pub static CANCELABLE_TASK_MANAGER_TEST_THREADED_MULTIPLE_TASKS_NOT_RUN_TRY_ABORT_ALL_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_cancelable_task_manager_test_threaded_multiple_tasks_not_run_try_abort_all_test_test_info() {
    *CANCELABLE_TASK_MANAGER_TEST_THREADED_MULTIPLE_TASKS_NOT_RUN_TRY_ABORT_ALL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CancelableTaskManagerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ThreadedMultipleTasksNotRunTryAbortAll".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 227)).0), get_type_id_cancelable_task_manager_test(), SuiteApiResolver::<CancelableTaskManagerTest>::get_set_up_case_or_suite(c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".p(), 227), SuiteApiResolver::<CancelableTaskManagerTest>::get_tear_down_case_or_suite(c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".p(), 227), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCancelableTaskManagerTestThreadedMultipleTasksNotRunTryAbortAllTest>(TestFactoryImpl::<CancelableTaskManagerTestThreadedMultipleTasksNotRunTryAbortAllTest>::new_cancelable_task_manager_test_threaded_multiple_tasks_not_run_try_abort_all_test())).0).release().cast())
    };
}

impl CancelableTaskManagerTestThreadedMultipleTasksNotRunTryAbortAllTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CancelableTaskManagerTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(
            CANCELABLE_TASK_MANAGER_TEST_THREADED_MULTIPLE_TASKS_NOT_RUN_TRY_ABORT_ALL_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CancelableTaskManagerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CancelableTaskManagerTestThreadedMultipleTasksNotRunTryAbortAllTestVtable {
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
pub struct CancelableTaskManagerTestThreadedMultipleTasksStartedTryAbortAllTest {
    pub base: CancelableTaskManagerTest,
}

rt::derives!(CancelableTaskManagerTestThreadedMultipleTasksStartedTryAbortAllTest, base: CancelableTaskManagerTest);

impl CancelableTaskManagerTestThreadedMultipleTasksStartedTryAbortAllTest {
    pub unsafe fn test_body(&self) {
        let mut result1 = atomic::<usize, __atomic_base<usize>>::from_value(0);
        let mut result2 = atomic::<usize, __atomic_base<usize>>::from_value(0);
        rt::object!(
            runner1 = ThreadedRunner::construct(self.new_task(result1.p(), TestTaskMode::WaitTillCancelTriggered))
        );
        rt::object!(
            runner2 = ThreadedRunner::construct(self.new_task(result2.p(), TestTaskMode::WaitTillCancelTriggered))
        );
        check!(runner1.start(), c"runner1.Start()");
        // Busy wait on result to make sure task1 is done.
        while result1.load(MEMORY_ORDER_SEQ_CST) == 0 {}
        // If the task saw that we triggered the cancel and finished *before* the
        // actual cancel happened, we get {TaskAborted}. Otherwise, we get
        // {TaskRunning}.
        expect_that_2!(
            Ptr::to(&mut self.try_abort_all()),
            any_of::<_, TupleTryAbortResultEqMatcher>(eq(TryAbortResult::TaskAborted), eq(TryAbortResult::TaskRunning)),
            TryAbortResult,
            c"TryAbortAll()",
            c"../../test/unittests/tasks/cancelable-tasks-unittest.cc",
            257
        );
        check!(runner2.start(), c"runner2.Start()");
        runner1.join();
        runner2.join();
        expect_eq!(Ptr::to(&mut 1), result1.p(), u32, atomic<usize, __atomic_base<usize>>, c"1u", c"result1", c"../../test/unittests/tasks/cancelable-tasks-unittest.cc", 261);
        expect_eq!(Ptr::to(&mut 0), result2.p(), u32, atomic<usize, __atomic_base<usize>>, c"0u", c"result2", c"../../test/unittests/tasks/cancelable-tasks-unittest.cc", 262);
        self.cancel_and_wait();
    }
}

pub static CANCELABLE_TASK_MANAGER_TEST_THREADED_MULTIPLE_TASKS_STARTED_TRY_ABORT_ALL_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_cancelable_task_manager_test_threaded_multiple_tasks_started_try_abort_all_test_test_info() {
    *CANCELABLE_TASK_MANAGER_TEST_THREADED_MULTIPLE_TASKS_STARTED_TRY_ABORT_ALL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CancelableTaskManagerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ThreadedMultipleTasksStartedTryAbortAll".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 243)).0), get_type_id_cancelable_task_manager_test(), SuiteApiResolver::<CancelableTaskManagerTest>::get_set_up_case_or_suite(c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".p(), 243), SuiteApiResolver::<CancelableTaskManagerTest>::get_tear_down_case_or_suite(c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".p(), 243), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCancelableTaskManagerTestThreadedMultipleTasksStartedTryAbortAllTest>(TestFactoryImpl::<CancelableTaskManagerTestThreadedMultipleTasksStartedTryAbortAllTest>::new_cancelable_task_manager_test_threaded_multiple_tasks_started_try_abort_all_test())).0).release().cast())
    };
}

impl CancelableTaskManagerTestThreadedMultipleTasksStartedTryAbortAllTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CancelableTaskManagerTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(
            CANCELABLE_TASK_MANAGER_TEST_THREADED_MULTIPLE_TASKS_STARTED_TRY_ABORT_ALL_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CancelableTaskManagerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CancelableTaskManagerTestThreadedMultipleTasksStartedTryAbortAllTestVtable {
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
