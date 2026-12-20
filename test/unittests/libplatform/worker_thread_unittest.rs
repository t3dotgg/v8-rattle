// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/libplatform/worker-thread-unittest.cc

use crate::include::v8_platform::Task;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::copies::lib::__memory::unique_ptr::__Cr_unique_ptr_Task_abff1;
use crate::src::libplatform::task_queue::TaskQueue;
use crate::src::libplatform::worker_thread::WorkerThread;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    make_unique_84e9, make_unique_91ee, unique_ptr_0534, unique_ptr_StrictMock_MockTask, unique_ptr_c88a,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    internal_FunctionMocker_fn_0e7dd, internal_MockSpec_fn_eaeeb,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_nice_strict::testing_StrictMock_MockTask_19452;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    InSequence, UntypedFunctionMockerBase,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::WithoutMatchers;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_Test, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetTestTypeId, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTask {
    pub base: Task,
    pub gmock00_Run_22: internal_FunctionMocker_fn_0e7dd,
    pub gmock00_Die_23: internal_FunctionMocker_fn_0e7dd,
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
        internal_FunctionMocker_fn_0e7dd::ctor(&raw mut (*this).gmock00_Run_22);
        internal_FunctionMocker_fn_0e7dd::ctor(&raw mut (*this).gmock00_Die_23);
    }

    // See issue v8:8185
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const MockTask_VTABLE.0.0.slots as *const rt::Table;
        Self::Die(this);
        internal_FunctionMocker_fn_0e7dd::dtor(&raw mut (*this).gmock00_Die_23);
        internal_FunctionMocker_fn_0e7dd::dtor(&raw mut (*this).gmock00_Run_22);
        Task::dtor(this as *mut Task);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock00_Run_22.base,
            this as *const rt::c_void,
            c"Run".as_ptr(),
        );
        internal_FunctionMocker_fn_0e7dd::Invoke(&raw mut (*this).gmock00_Run_22);
    }

    #[inline]
    pub unsafe fn gmock_Run(this: *mut Self) -> internal_MockSpec_fn_eaeeb {
        UntypedFunctionMockerBase::RegisterOwner(&raw mut (*this).gmock00_Run_22.base, this as *const rt::c_void);
        internal_FunctionMocker_fn_0e7dd::With(&raw mut (*this).gmock00_Run_22)
    }

    #[inline]
    pub unsafe fn Die(this: *mut Self) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock00_Die_23.base,
            this as *const rt::c_void,
            c"Die".as_ptr(),
        );
        internal_FunctionMocker_fn_0e7dd::Invoke(&raw mut (*this).gmock00_Die_23);
    }

    #[inline]
    pub unsafe fn gmock_Die(this: *mut Self) -> internal_MockSpec_fn_eaeeb {
        UntypedFunctionMockerBase::RegisterOwner(&raw mut (*this).gmock00_Die_23.base, this as *const rt::c_void);
        internal_FunctionMocker_fn_0e7dd::With(&raw mut (*this).gmock00_Die_23)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkerThreadTest_PostSingleTask_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkerThreadTest_PostSingleTask_Test_vtable {
    pub destroy: unsafe fn(*mut WorkerThreadTest_PostSingleTask_Test),
    pub delete: unsafe fn(*mut WorkerThreadTest_PostSingleTask_Test),
    pub SetUp: unsafe fn(*mut WorkerThreadTest_PostSingleTask_Test),
    pub TearDown: unsafe fn(*mut WorkerThreadTest_PostSingleTask_Test),
    pub TestBody: unsafe fn(*mut WorkerThreadTest_PostSingleTask_Test),
    pub Setup: unsafe fn(*mut WorkerThreadTest_PostSingleTask_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WorkerThreadTest_PostSingleTask_Test_VTABLE: rt::Const<(
    rt::VTable<WorkerThreadTest_PostSingleTask_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WorkerThreadTest_PostSingleTask_Test_vtable {
        destroy: WorkerThreadTest_PostSingleTask_Test::dtor,
        delete: |p0| unsafe {
            WorkerThreadTest_PostSingleTask_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WorkerThreadTest_PostSingleTask_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WorkerThreadTest_PostSingleTask_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(queue, TaskQueue);
        TaskQueue::ctor(queue);
        let _queue = rt::guard(queue);
        rt::large!(thread1, WorkerThread);
        WorkerThread::ctor(thread1, queue);
        let _thread1 = rt::guard(thread1);
        rt::large!(thread2, WorkerThread);
        WorkerThread::ctor(thread2, queue);
        let _thread2 = rt::guard(thread2);
        let mut s = rt::room!(InSequence);
        InSequence::ctor(&raw mut s);
        let _s = rt::guard(&raw mut s);
        let p_1 =
            rt::operator_new(size_of::<testing_StrictMock_MockTask_19452>()) as *mut testing_StrictMock_MockTask_19452;
        testing_StrictMock_MockTask_19452::ctor(p_1);
        let mut task = unique_ptr_StrictMock_MockTask::new_c83f(p_1);
        let _task = rt::guard(&raw mut task);
        internal_MockSpec_fn_eaeeb::InternalExpectedAt(
            internal_MockSpec_fn_eaeeb::call(
                &mut MockTask::gmock_Run(task.get() as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/worker-thread-unittest.cc".as_ptr(),
            37,
            c"*task.get()".as_ptr(),
            c"Run()".as_ptr(),
        );
        internal_MockSpec_fn_eaeeb::InternalExpectedAt(
            internal_MockSpec_fn_eaeeb::call(
                &mut MockTask::gmock_Die(task.get() as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/worker-thread-unittest.cc".as_ptr(),
            38,
            c"*task.get()".as_ptr(),
            c"Die()".as_ptr(),
        );
        TaskQueue::Append(queue, __Cr_unique_ptr_Task_abff1::new_6136(&raw mut task));
        // The next call should not time out.
        TaskQueue::BlockUntilQueueEmptyForTesting(queue);
        TaskQueue::Terminate(queue);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const WorkerThreadTest_PostSingleTask_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WorkerThreadTest_PostSingleTask_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WorkerThreadTest_PostSingleTask_Test_test_info_() {
    *WorkerThreadTest_PostSingleTask_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c88a);
        string::ctor_0(t_1.p(), c"WorkerThreadTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PostSingleTask".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libplatform/worker-thread-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    30,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../test/unittests/libplatform/worker-thread-unittest.cc".as_ptr(),
                30,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/libplatform/worker-thread-unittest.cc".as_ptr(),
                30,
            ),
            unique_ptr_c88a::release({
                *t_4.p() = make_unique_84e9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WorkerThreadTest_PostSingleTask_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkerThreadTest_Basic_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkerThreadTest_Basic_Test_vtable {
    pub destroy: unsafe fn(*mut WorkerThreadTest_Basic_Test),
    pub delete: unsafe fn(*mut WorkerThreadTest_Basic_Test),
    pub SetUp: unsafe fn(*mut WorkerThreadTest_Basic_Test),
    pub TearDown: unsafe fn(*mut WorkerThreadTest_Basic_Test),
    pub TestBody: unsafe fn(*mut WorkerThreadTest_Basic_Test),
    pub Setup: unsafe fn(*mut WorkerThreadTest_Basic_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WorkerThreadTest_Basic_Test_VTABLE: rt::Const<(rt::VTable<WorkerThreadTest_Basic_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WorkerThreadTest_Basic_Test_vtable {
            destroy: WorkerThreadTest_Basic_Test::dtor,
            delete: |p0| unsafe {
                WorkerThreadTest_Basic_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WorkerThreadTest_Basic_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WorkerThreadTest_Basic_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(queue, TaskQueue);
        TaskQueue::ctor(queue);
        let _queue = rt::guard(queue);
        for _ in 0..WorkerThreadTest_Basic_Test_TestBody_kNumTasks {
            let mut s = rt::room!(InSequence);
            InSequence::ctor(&raw mut s);
            let _s = rt::guard(&raw mut s);
            let p_1 = rt::operator_new(size_of::<testing_StrictMock_MockTask_19452>())
                as *mut testing_StrictMock_MockTask_19452;
            testing_StrictMock_MockTask_19452::ctor(p_1);
            let mut task = unique_ptr_StrictMock_MockTask::new_c83f(p_1);
            let _task = rt::guard(&raw mut task);
            internal_MockSpec_fn_eaeeb::InternalExpectedAt(
                internal_MockSpec_fn_eaeeb::call(
                    &mut MockTask::gmock_Run(task.get() as *mut MockTask),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/libplatform/worker-thread-unittest.cc".as_ptr(),
                55,
                c"*task.get()".as_ptr(),
                c"Run()".as_ptr(),
            );
            internal_MockSpec_fn_eaeeb::InternalExpectedAt(
                internal_MockSpec_fn_eaeeb::call(
                    &mut MockTask::gmock_Die(task.get() as *mut MockTask),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/libplatform/worker-thread-unittest.cc".as_ptr(),
                56,
                c"*task.get()".as_ptr(),
                c"Die()".as_ptr(),
            );
            TaskQueue::Append(queue, __Cr_unique_ptr_Task_abff1::new_6136(&raw mut task));
        }
        rt::large!(thread1, WorkerThread);
        WorkerThread::ctor(thread1, queue);
        let _thread1 = rt::guard(thread1);
        rt::large!(thread2, WorkerThread);
        WorkerThread::ctor(thread2, queue);
        let _thread2 = rt::guard(thread2);
        // TaskQueue DCHECKS that it's empty in its destructor.
        TaskQueue::Terminate(queue);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const WorkerThreadTest_Basic_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WorkerThreadTest_Basic_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WorkerThreadTest_Basic_Test_test_info_() {
    *WorkerThreadTest_Basic_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0534);
        string::ctor_0(t_1.p(), c"WorkerThreadTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Basic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libplatform/worker-thread-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    48,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../test/unittests/libplatform/worker-thread-unittest.cc".as_ptr(),
                48,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/libplatform/worker-thread-unittest.cc".as_ptr(),
                48,
            ),
            unique_ptr_0534::release({
                *t_4.p() = make_unique_91ee();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WorkerThreadTest_Basic_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub const WorkerThreadTest_Basic_Test_TestBody_kNumTasks: usize = 10;
