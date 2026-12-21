// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/platform/condition-variable-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrConditionVariableLoopIncrementTest,
    UniquePtrConditionVariableMultipleThreadsWithSeparateConditionVariablesTest,
    UniquePtrConditionVariableMultipleThreadsWithSharedSeparateConditionVariablesTest,
    UniquePtrConditionVariableWaitForAfterNofityOnSameThreadTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::logging::check;
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::platform::time::TimeDelta;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_false, expect_false_2, expect_lt_2,
    expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionVariableWaitForAfterNofityOnSameThreadTest {
    pub base: Test,
}

rt::derives!(ConditionVariableWaitForAfterNofityOnSameThreadTest, base: Test);

impl ConditionVariableWaitForAfterNofityOnSameThreadTest {
    pub unsafe fn test_body(&self) {
        for n in 0..10i32 {
            rt::object!(mutex = Mutex::construct());
            rt::object!(cv = ConditionVariable::construct());
            let _lock_guard = rt::scoped(MutexGuard::new(mutex));
            cv.notify_one();
            expect_false!(
                cv.wait_for(mutex, Ptr::to(&mut TimeDelta::from_microseconds(n as isize))),
                c"../../test/unittests/base/platform/condition-variable-unittest.cc",
                c"cv.WaitFor(&mutex, TimeDelta::FromMicroseconds(n))",
                22
            );
            cv.notify_all();
            expect_false_2!(
                cv.wait_for(mutex, Ptr::to(&mut TimeDelta::from_microseconds(n as isize))),
                c"../../test/unittests/base/platform/condition-variable-unittest.cc",
                c"cv.WaitFor(&mutex, TimeDelta::FromMicroseconds(n))",
                25
            );
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConditionVariable".p(), rt::zeroed!(allocator<i8>))).0), c"WaitForAfterNofityOnSameThread".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/platform/condition-variable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 14)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/platform/condition-variable-unittest.cc".p(), 14), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/platform/condition-variable-unittest.cc".p(), 14), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConditionVariableWaitForAfterNofityOnSameThreadTest>(TestFactoryImpl::<ConditionVariableWaitForAfterNofityOnSameThreadTest>::new_condition_variable_wait_for_after_nofity_on_same_thread_test())).0).release().cast())
    };
}

impl ConditionVariableWaitForAfterNofityOnSameThreadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CONDITION_VARIABLE_WAIT_FOR_AFTER_NOFITY_ON_SAME_THREAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionVariableWaitForAfterNofityOnSameThreadTestVtable {
    pub destroy: unsafe fn(*mut ConditionVariableWaitForAfterNofityOnSameThreadTest),
    pub delete: unsafe fn(*mut ConditionVariableWaitForAfterNofityOnSameThreadTest),
    pub set_up: unsafe fn(*mut ConditionVariableWaitForAfterNofityOnSameThreadTest),
    pub tear_down: unsafe fn(*mut ConditionVariableWaitForAfterNofityOnSameThreadTest),
    pub test_body: unsafe fn(*mut ConditionVariableWaitForAfterNofityOnSameThreadTest),
    pub setup:
        unsafe fn(*mut ConditionVariableWaitForAfterNofityOnSameThreadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONDITION_VARIABLE_WAIT_FOR_AFTER_NOFITY_ON_SAME_THREAD_TEST_VTABLE: rt::Const<(
    rt::VTable<ConditionVariableWaitForAfterNofityOnSameThreadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ConditionVariableWaitForAfterNofityOnSameThreadTestVtable {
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
pub struct ThreadWithMutexAndConditionVariable {
    pub base: Thread,
    pub running: bool,
    pub finished: bool,
    pub cv: ConditionVariable,
    pub mutex: Mutex,
}

rt::derives!(ThreadWithMutexAndConditionVariable, base: Thread);

impl ThreadWithMutexAndConditionVariable {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.mutex.destroy();
        self.cv.destroy();
        Thread::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"ThreadWithMutexAndConditionVariable".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(THREAD_WITH_MUTEX_AND_CONDITION_VARIABLE_VTABLE));
        self.m().running = false;
        self.m().finished = false;
        self.cv.construct();
        self.mutex.construct();
    }

    #[inline]
    pub unsafe fn run(&self) {
        let _lock_guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.m().running = true;
        self.cv.notify_one();
        while self.running {
            self.cv.wait(self.mutex.p());
        }
        self.m().finished = true;
        self.cv.notify_all();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadWithMutexAndConditionVariableVtable {
    pub destroy: unsafe fn(*mut ThreadWithMutexAndConditionVariable),
    pub delete: unsafe fn(*mut ThreadWithMutexAndConditionVariable),
    pub run: unsafe fn(*mut ThreadWithMutexAndConditionVariable),
    pub notify_started_and_dispatch: unsafe fn(*mut ThreadWithMutexAndConditionVariable),
    pub dispatch: unsafe fn(*mut ThreadWithMutexAndConditionVariable),
}

impl rt::Destroy for ThreadWithMutexAndConditionVariable {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThreadWithMutexAndConditionVariable) {
        ThreadWithMutexAndConditionVariable::destroy(&*this)
    }
}

pub static THREAD_WITH_MUTEX_AND_CONDITION_VARIABLE_VTABLE: rt::Const<(
    rt::VTable<ThreadWithMutexAndConditionVariableVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ThreadWithMutexAndConditionVariableVtable {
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
pub struct ConditionVariableMultipleThreadsWithSeparateConditionVariablesTest {
    pub base: Test,
}

rt::derives!(ConditionVariableMultipleThreadsWithSeparateConditionVariablesTest, base: Test);

impl ConditionVariableMultipleThreadsWithSeparateConditionVariablesTest {
    pub unsafe fn test_body(&self) {
        rt::local!(threads, [ThreadWithMutexAndConditionVariable; THREAD_COUNT as usize]);
        rt::construct_array(threads.cast::<ThreadWithMutexAndConditionVariable>(), rt::len(threads), |e_1| {
            e_1.construct()
        });
        let _threads = rt::guard(threads);
        for n in 0..THREAD_COUNT {
            let _lock_guard = rt::scoped(MutexGuard::new(
                threads.cast::<ThreadWithMutexAndConditionVariable>().offset(n as isize).mutex.p(),
            ));
            expect_false!(
                threads.cast::<ThreadWithMutexAndConditionVariable>().offset(n as isize).running,
                c"../../test/unittests/base/platform/condition-variable-unittest.cc",
                c"threads[n].running_",
                65
            );
            expect_false!(
                threads.cast::<ThreadWithMutexAndConditionVariable>().offset(n as isize).finished,
                c"../../test/unittests/base/platform/condition-variable-unittest.cc",
                c"threads[n].finished_",
                66
            );
            check!(
                threads.cast::<ThreadWithMutexAndConditionVariable>().offset(n as isize).start(),
                c"threads[n].Start()"
            );
            // Wait for nth thread to start.
            while !threads.cast::<ThreadWithMutexAndConditionVariable>().offset(n as isize).running {
                threads
                    .cast::<ThreadWithMutexAndConditionVariable>()
                    .offset(n as isize)
                    .cv
                    .wait(threads.cast::<ThreadWithMutexAndConditionVariable>().offset(n as isize).mutex.p());
            }
        }
        let mut n = THREAD_COUNT - 1;
        while n >= 0 {
            {
                let _lock_guard = rt::scoped(MutexGuard::new(
                    threads.cast::<ThreadWithMutexAndConditionVariable>().offset(n as isize).mutex.p(),
                ));
                expect_true!(
                    threads.cast::<ThreadWithMutexAndConditionVariable>().offset(n as isize).running,
                    c"../../test/unittests/base/platform/condition-variable-unittest.cc",
                    c"threads[n].running_",
                    76
                );
                expect_false_2!(
                    threads.cast::<ThreadWithMutexAndConditionVariable>().offset(n as isize).finished,
                    c"../../test/unittests/base/platform/condition-variable-unittest.cc",
                    c"threads[n].finished_",
                    77
                );
            }
            n -= 1;
        }
        for n in 0..THREAD_COUNT {
            let _lock_guard = rt::scoped(MutexGuard::new(
                threads.cast::<ThreadWithMutexAndConditionVariable>().offset(n as isize).mutex.p(),
            ));
            expect_true!(
                threads.cast::<ThreadWithMutexAndConditionVariable>().offset(n as isize).running,
                c"../../test/unittests/base/platform/condition-variable-unittest.cc",
                c"threads[n].running_",
                82
            );
            expect_false!(
                threads.cast::<ThreadWithMutexAndConditionVariable>().offset(n as isize).finished,
                c"../../test/unittests/base/platform/condition-variable-unittest.cc",
                c"threads[n].finished_",
                83
            );
            // Tell the nth thread to quit.
            threads.cast::<ThreadWithMutexAndConditionVariable>().offset(n as isize).m().running = false;
            threads.cast::<ThreadWithMutexAndConditionVariable>().offset(n as isize).cv.notify_one();
        }
        let mut n = THREAD_COUNT - 1;
        while n >= 0 {
            {
                // Wait for nth thread to quit.
                let _lock_guard = rt::scoped(MutexGuard::new(
                    threads.cast::<ThreadWithMutexAndConditionVariable>().offset(n as isize).mutex.p(),
                ));
                while !threads.cast::<ThreadWithMutexAndConditionVariable>().offset(n as isize).finished {
                    threads
                        .cast::<ThreadWithMutexAndConditionVariable>()
                        .offset(n as isize)
                        .cv
                        .wait(threads.cast::<ThreadWithMutexAndConditionVariable>().offset(n as isize).mutex.p());
                }
                expect_false!(
                    threads.cast::<ThreadWithMutexAndConditionVariable>().offset(n as isize).running,
                    c"../../test/unittests/base/platform/condition-variable-unittest.cc",
                    c"threads[n].running_",
                    95
                );
                expect_true_2!(
                    threads.cast::<ThreadWithMutexAndConditionVariable>().offset(n as isize).finished,
                    c"../../test/unittests/base/platform/condition-variable-unittest.cc",
                    c"threads[n].finished_",
                    96
                );
            }
            n -= 1;
        }
        for n in 0..THREAD_COUNT {
            threads.cast::<ThreadWithMutexAndConditionVariable>().offset(n as isize).join();
            let _lock_guard = rt::scoped(MutexGuard::new(
                threads.cast::<ThreadWithMutexAndConditionVariable>().offset(n as isize).mutex.p(),
            ));
            expect_false!(
                threads.cast::<ThreadWithMutexAndConditionVariable>().offset(n as isize).running,
                c"../../test/unittests/base/platform/condition-variable-unittest.cc",
                c"threads[n].running_",
                102
            );
            expect_true_2!(
                threads.cast::<ThreadWithMutexAndConditionVariable>().offset(n as isize).finished,
                c"../../test/unittests/base/platform/condition-variable-unittest.cc",
                c"threads[n].finished_",
                103
            );
        }
    }
}

pub static CONDITION_VARIABLE_MULTIPLE_THREADS_WITH_SEPARATE_CONDITION_VARIABLES_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_condition_variable_multiple_threads_with_separate_condition_variables_test_test_info() {
    *CONDITION_VARIABLE_MULTIPLE_THREADS_WITH_SEPARATE_CONDITION_VARIABLES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConditionVariable".p(), rt::zeroed!(allocator<i8>))).0), c"MultipleThreadsWithSeparateConditionVariables".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/platform/condition-variable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 59)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/platform/condition-variable-unittest.cc".p(), 59), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/platform/condition-variable-unittest.cc".p(), 59), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConditionVariableMultipleThreadsWithSeparateConditionVariablesTest>(TestFactoryImpl::<ConditionVariableMultipleThreadsWithSeparateConditionVariablesTest>::new_condition_variable_multiple_threads_with_separate_condition_variables_test())).0).release().cast())
    };
}

pub const THREAD_COUNT: i32 = 128;

impl ConditionVariableMultipleThreadsWithSeparateConditionVariablesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(CONDITION_VARIABLE_MULTIPLE_THREADS_WITH_SEPARATE_CONDITION_VARIABLES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionVariableMultipleThreadsWithSeparateConditionVariablesTestVtable {
    pub destroy: unsafe fn(*mut ConditionVariableMultipleThreadsWithSeparateConditionVariablesTest),
    pub delete: unsafe fn(*mut ConditionVariableMultipleThreadsWithSeparateConditionVariablesTest),
    pub set_up: unsafe fn(*mut ConditionVariableMultipleThreadsWithSeparateConditionVariablesTest),
    pub tear_down: unsafe fn(*mut ConditionVariableMultipleThreadsWithSeparateConditionVariablesTest),
    pub test_body: unsafe fn(*mut ConditionVariableMultipleThreadsWithSeparateConditionVariablesTest),
    pub setup: unsafe fn(
        *mut ConditionVariableMultipleThreadsWithSeparateConditionVariablesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONDITION_VARIABLE_MULTIPLE_THREADS_WITH_SEPARATE_CONDITION_VARIABLES_TEST_VTABLE: rt::Const<(
    rt::VTable<ConditionVariableMultipleThreadsWithSeparateConditionVariablesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ConditionVariableMultipleThreadsWithSeparateConditionVariablesTestVtable {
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
pub struct ThreadWithSharedMutexAndConditionVariable {
    pub base: Thread,
    pub running: bool,
    pub finished: bool,
    pub cv: Ptr<ConditionVariable>,
    pub mutex: Ptr<Mutex>,
}

rt::derives!(ThreadWithSharedMutexAndConditionVariable, base: Thread);

impl ThreadWithSharedMutexAndConditionVariable {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        Thread::construct(
            self,
            Ptr::to(&mut ThreadOptions::with_name(c"ThreadWithSharedMutexAndConditionVariable".p(), 0)),
        );
        self.m().vptr = Ptr::new(rt::table!(THREAD_WITH_SHARED_MUTEX_AND_CONDITION_VARIABLE_VTABLE));
        self.m().running = false;
        self.m().finished = false;
        self.m().cv = Ptr::null();
        self.m().mutex = Ptr::null();
    }

    #[inline]
    pub unsafe fn run(&self) {
        let _lock_guard = rt::scoped(MutexGuard::new(self.mutex));
        self.m().running = true;
        self.cv.notify_all();
        while self.running {
            self.cv.wait(self.mutex);
        }
        self.m().finished = true;
        self.cv.notify_all();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadWithSharedMutexAndConditionVariableVtable {
    pub destroy: unsafe fn(*mut ThreadWithSharedMutexAndConditionVariable),
    pub delete: unsafe fn(*mut ThreadWithSharedMutexAndConditionVariable),
    pub run: unsafe fn(*mut ThreadWithSharedMutexAndConditionVariable),
    pub notify_started_and_dispatch: unsafe fn(*mut ThreadWithSharedMutexAndConditionVariable),
    pub dispatch: unsafe fn(*mut ThreadWithSharedMutexAndConditionVariable),
}

impl rt::Destroy for ThreadWithSharedMutexAndConditionVariable {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThreadWithSharedMutexAndConditionVariable) {
        ThreadWithSharedMutexAndConditionVariable::destroy(&*this)
    }
}

pub static THREAD_WITH_SHARED_MUTEX_AND_CONDITION_VARIABLE_VTABLE: rt::Const<(
    rt::VTable<ThreadWithSharedMutexAndConditionVariableVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ThreadWithSharedMutexAndConditionVariableVtable {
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
pub struct ConditionVariableMultipleThreadsWithSharedSeparateConditionVariablesTest {
    pub base: Test,
}

rt::derives!(ConditionVariableMultipleThreadsWithSharedSeparateConditionVariablesTest, base: Test);

impl ConditionVariableMultipleThreadsWithSharedSeparateConditionVariablesTest {
    pub unsafe fn test_body(&self) {
        rt::local!(threads, [ThreadWithSharedMutexAndConditionVariable; TEST_BODY_THREAD_COUNT as usize]);
        rt::construct_array(threads.cast::<ThreadWithSharedMutexAndConditionVariable>(), rt::len(threads), |e_1| {
            e_1.construct()
        });
        let _threads = rt::guard(threads);
        rt::object!(cv = ConditionVariable::construct());
        rt::object!(mutex = Mutex::construct());
        for n in 0..TEST_BODY_THREAD_COUNT {
            threads.cast::<ThreadWithSharedMutexAndConditionVariable>().offset(n as isize).m().mutex = mutex;
            threads.cast::<ThreadWithSharedMutexAndConditionVariable>().offset(n as isize).m().cv = cv;
        }
        // Start all threads.
        {
            let _lock_guard = rt::scoped(MutexGuard::new(mutex));
            for n in 0..TEST_BODY_THREAD_COUNT {
                expect_false!(
                    threads.cast::<ThreadWithSharedMutexAndConditionVariable>().offset(n as isize).running,
                    c"../../test/unittests/base/platform/condition-variable-unittest.cc",
                    c"threads[n].running_",
                    154
                );
                expect_false!(
                    threads.cast::<ThreadWithSharedMutexAndConditionVariable>().offset(n as isize).finished,
                    c"../../test/unittests/base/platform/condition-variable-unittest.cc",
                    c"threads[n].finished_",
                    155
                );
                check!(
                    threads.cast::<ThreadWithSharedMutexAndConditionVariable>().offset(n as isize).start(),
                    c"threads[n].Start()"
                );
            }
        }
        // Wait for all threads to start.
        {
            let _lock_guard = rt::scoped(MutexGuard::new(mutex));
            let mut n = TEST_BODY_THREAD_COUNT - 1;
            while n >= 0 {
                while !threads.cast::<ThreadWithSharedMutexAndConditionVariable>().offset(n as isize).running {
                    cv.wait(mutex);
                }
                n -= 1;
            }
        }
        // Make sure that all threads are running.
        {
            let _lock_guard = rt::scoped(MutexGuard::new(mutex));
            for n in 0..TEST_BODY_THREAD_COUNT {
                expect_true!(
                    threads.cast::<ThreadWithSharedMutexAndConditionVariable>().offset(n as isize).running,
                    c"../../test/unittests/base/platform/condition-variable-unittest.cc",
                    c"threads[n].running_",
                    174
                );
                expect_false_2!(
                    threads.cast::<ThreadWithSharedMutexAndConditionVariable>().offset(n as isize).finished,
                    c"../../test/unittests/base/platform/condition-variable-unittest.cc",
                    c"threads[n].finished_",
                    175
                );
            }
        }
        // Tell all threads to quit.
        {
            let _lock_guard = rt::scoped(MutexGuard::new(mutex));
            let mut n = TEST_BODY_THREAD_COUNT - 1;
            while n >= 0 {
                expect_true!(
                    threads.cast::<ThreadWithSharedMutexAndConditionVariable>().offset(n as isize).running,
                    c"../../test/unittests/base/platform/condition-variable-unittest.cc",
                    c"threads[n].running_",
                    183
                );
                expect_false!(
                    threads.cast::<ThreadWithSharedMutexAndConditionVariable>().offset(n as isize).finished,
                    c"../../test/unittests/base/platform/condition-variable-unittest.cc",
                    c"threads[n].finished_",
                    184
                );
                // Tell the nth thread to quit.
                threads.cast::<ThreadWithSharedMutexAndConditionVariable>().offset(n as isize).m().running = false;
                n -= 1;
            }
            cv.notify_all();
        }
        // Wait for all threads to quit.
        {
            let _lock_guard = rt::scoped(MutexGuard::new(mutex));
            for n in 0..TEST_BODY_THREAD_COUNT {
                while !threads.cast::<ThreadWithSharedMutexAndConditionVariable>().offset(n as isize).finished {
                    cv.wait(mutex);
                }
            }
        }
        // Make sure all threads are finished.
        {
            let _lock_guard = rt::scoped(MutexGuard::new(mutex));
            let mut n = TEST_BODY_THREAD_COUNT - 1;
            while n >= 0 {
                {
                    expect_false!(
                        threads.cast::<ThreadWithSharedMutexAndConditionVariable>().offset(n as isize).running,
                        c"../../test/unittests/base/platform/condition-variable-unittest.cc",
                        c"threads[n].running_",
                        205
                    );
                    expect_true_2!(
                        threads.cast::<ThreadWithSharedMutexAndConditionVariable>().offset(n as isize).finished,
                        c"../../test/unittests/base/platform/condition-variable-unittest.cc",
                        c"threads[n].finished_",
                        206
                    );
                }
                n -= 1;
            }
        }
        // Join all threads.
        for n in 0..TEST_BODY_THREAD_COUNT {
            threads.cast::<ThreadWithSharedMutexAndConditionVariable>().offset(n as isize).join();
        }
    }
}

pub static CONDITION_VARIABLE_MULTIPLE_THREADS_WITH_SHARED_SEPARATE_CONDITION_VARIABLES_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_condition_variable_multiple_threads_with_shared_separate_condition_variables_test_test_info() {
    *CONDITION_VARIABLE_MULTIPLE_THREADS_WITH_SHARED_SEPARATE_CONDITION_VARIABLES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConditionVariable".p(), rt::zeroed!(allocator<i8>))).0), c"MultipleThreadsWithSharedSeparateConditionVariables".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/platform/condition-variable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 139)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/platform/condition-variable-unittest.cc".p(), 139), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/platform/condition-variable-unittest.cc".p(), 139), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConditionVariableMultipleThreadsWithSharedSeparateConditionVariablesTest>(TestFactoryImpl::<ConditionVariableMultipleThreadsWithSharedSeparateConditionVariablesTest>::new_condition_variable_multiple_threads_with_shared_separate_condition_variables_test())).0).release().cast())
    };
}

pub const TEST_BODY_THREAD_COUNT: i32 = 128;

impl ConditionVariableMultipleThreadsWithSharedSeparateConditionVariablesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(
            CONDITION_VARIABLE_MULTIPLE_THREADS_WITH_SHARED_SEPARATE_CONDITION_VARIABLES_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionVariableMultipleThreadsWithSharedSeparateConditionVariablesTestVtable {
    pub destroy: unsafe fn(*mut ConditionVariableMultipleThreadsWithSharedSeparateConditionVariablesTest),
    pub delete: unsafe fn(*mut ConditionVariableMultipleThreadsWithSharedSeparateConditionVariablesTest),
    pub set_up: unsafe fn(*mut ConditionVariableMultipleThreadsWithSharedSeparateConditionVariablesTest),
    pub tear_down: unsafe fn(*mut ConditionVariableMultipleThreadsWithSharedSeparateConditionVariablesTest),
    pub test_body: unsafe fn(*mut ConditionVariableMultipleThreadsWithSharedSeparateConditionVariablesTest),
    pub setup: unsafe fn(
        *mut ConditionVariableMultipleThreadsWithSharedSeparateConditionVariablesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONDITION_VARIABLE_MULTIPLE_THREADS_WITH_SHARED_SEPARATE_CONDITION_VARIABLES_TEST_VTABLE: rt::Const<(
    rt::VTable<ConditionVariableMultipleThreadsWithSharedSeparateConditionVariablesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ConditionVariableMultipleThreadsWithSharedSeparateConditionVariablesTestVtable {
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
pub struct LoopIncrementThread {
    pub base: Thread,
    pub rem: i32,
    pub counter: Ptr<i32>,
    pub limit: i32,
    pub thread_count: i32,
    pub cv: Ptr<ConditionVariable>,
    pub mutex: Ptr<Mutex>,
}

rt::derives!(LoopIncrementThread, base: Thread);

impl LoopIncrementThread {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        rem: i32,
        counter: Ptr<i32>,
        limit: i32,
        thread_count: i32,
        cv: Ptr<ConditionVariable>,
        mutex: Ptr<Mutex>,
    ) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"LoopIncrementThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(LOOP_INCREMENT_THREAD_VTABLE));
        self.m().rem = rem;
        self.m().counter = counter;
        self.m().limit = limit;
        self.m().thread_count = thread_count;
        self.m().cv = cv;
        self.m().mutex = mutex;
        expect_lt_2!(
            rem.p(),
            thread_count.p(),
            c"rem",
            c"thread_count",
            c"../../test/unittests/base/platform/condition-variable-unittest.cc",
            230
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut rt::rem(limit, thread_count)),
            i32,
            i32,
            c"0",
            c"limit % thread_count",
            c"../../test/unittests/base/platform/condition-variable-unittest.cc",
            231
        );
    }

    #[inline]
    pub unsafe fn run(&self) {
        let mut last_count: i32 = -1;
        loop {
            let _lock_guard = rt::scoped(MutexGuard::new(self.mutex));
            let mut count = *self.counter;
            while rt::rem(count, self.thread_count) != self.rem && count < self.limit {
                self.cv.wait(self.mutex);
                count = *self.counter;
            }
            if count >= self.limit {
                break;
            }
            expect_eq!(
                self.counter,
                count.p(),
                i32,
                i32,
                c"*counter_",
                c"count",
                c"../../test/unittests/base/platform/condition-variable-unittest.cc",
                244
            );
            if last_count != -1 {
                expect_eq_2!(
                    Ptr::to(&mut last_count.wrapping_add(self.thread_count.wrapping_sub(1))),
                    count.p(),
                    i32,
                    i32,
                    c"last_count + (thread_count_ - 1)",
                    c"count",
                    c"../../test/unittests/base/platform/condition-variable-unittest.cc",
                    246
                );
            }
            count = count.wrapping_add(1);
            *self.counter.m() = count;
            last_count = count;
            self.cv.notify_all();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopIncrementThreadVtable {
    pub destroy: unsafe fn(*mut LoopIncrementThread),
    pub delete: unsafe fn(*mut LoopIncrementThread),
    pub run: unsafe fn(*mut LoopIncrementThread),
    pub notify_started_and_dispatch: unsafe fn(*mut LoopIncrementThread),
    pub dispatch: unsafe fn(*mut LoopIncrementThread),
}

pub static LOOP_INCREMENT_THREAD_VTABLE: rt::Const<(rt::VTable<LoopIncrementThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LoopIncrementThreadVtable {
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
pub struct ConditionVariableLoopIncrementTest {
    pub base: Test,
}

rt::derives!(ConditionVariableLoopIncrementTest, base: Test);

impl ConditionVariableLoopIncrementTest {
    pub unsafe fn test_body(&self) {
        rt::object!(mutex = Mutex::construct());
        rt::object!(cv = ConditionVariable::construct());
        for thread_count in 1..MAX_THREAD_COUNT {
            let limit = thread_count * 10;
            let mut counter: i32 = 0;
            // Setup the threads.
            let threads =
                rt::operator_new_array(rt::array_size::<Ptr<Thread>>(thread_count as usize, 0)).cast::<Ptr<Thread>>();
            for n in 0..thread_count {
                let p = rt::operator_new(size_of::<LoopIncrementThread>()).cast::<LoopIncrementThread>();
                p.construct(n, counter.p(), limit, thread_count, cv, mutex);
                *threads.offset(n as isize).m() = p.cast();
            }
            // Start all threads.
            let mut n = thread_count - 1;
            while n >= 0 {
                check!((*threads.offset(n as isize)).start(), c"threads[n]->Start()");
                n -= 1;
            }
            // Join and cleanup all threads.
            for n in 0..thread_count {
                (*threads.offset(n as isize)).join();
                let p = *threads.offset(n as isize);
                if !p.is_null() {
                    p.delete();
                }
            }
            if !threads.is_null() {
                rt::operator_delete_array(threads.cast::<rt::c_void>());
            }
            expect_eq_2!(
                limit.p(),
                counter.p(),
                i32,
                i32,
                c"limit",
                c"counter",
                c"../../test/unittests/base/platform/condition-variable-unittest.cc",
                294
            );
        }
    }
}

pub static CONDITION_VARIABLE_LOOP_INCREMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_condition_variable_loop_increment_test_test_info() {
    *CONDITION_VARIABLE_LOOP_INCREMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ConditionVariable".p(), rt::zeroed!(allocator<i8>))).0),
            c"LoopIncrement".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/platform/condition-variable-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    267,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/condition-variable-unittest.cc".p(),
                267,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/condition-variable-unittest.cc".p(),
                267,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrConditionVariableLoopIncrementTest>(
                    TestFactoryImpl::<ConditionVariableLoopIncrementTest>::new_condition_variable_loop_increment_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub const MAX_THREAD_COUNT: i32 = 16;

impl ConditionVariableLoopIncrementTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CONDITION_VARIABLE_LOOP_INCREMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionVariableLoopIncrementTestVtable {
    pub destroy: unsafe fn(*mut ConditionVariableLoopIncrementTest),
    pub delete: unsafe fn(*mut ConditionVariableLoopIncrementTest),
    pub set_up: unsafe fn(*mut ConditionVariableLoopIncrementTest),
    pub tear_down: unsafe fn(*mut ConditionVariableLoopIncrementTest),
    pub test_body: unsafe fn(*mut ConditionVariableLoopIncrementTest),
    pub setup: unsafe fn(*mut ConditionVariableLoopIncrementTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONDITION_VARIABLE_LOOP_INCREMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<ConditionVariableLoopIncrementTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ConditionVariableLoopIncrementTestVtable {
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
