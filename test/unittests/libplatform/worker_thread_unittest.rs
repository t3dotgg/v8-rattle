// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/libplatform/worker-thread-unittest.cc

use crate::include::v8_platform::Task;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Task_abff1, make_unique_T_712, unique_ptr_0534, unique_ptr_StrictMock_MockTask, unique_ptr_c88a,
};
use crate::lib::string::basic_string;
use crate::lib::tuple::__Cr_tuple_ae173;
use crate::src::libplatform::task_queue::TaskQueue;
use crate::src::libplatform::worker_thread::WorkerThread;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_nice_strict::StrictMock;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    FunctionMocker, InSequence, MockSpec, UntypedFunctionMockerBase,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::WithoutMatchers;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetTestTypeId, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTask {
    pub base: Task,
    pub gmock00_Run_22: FunctionMocker,
    pub gmock00_Die_23: FunctionMocker,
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
        FunctionMocker::internal_ctor_70130(&raw mut (*this).gmock00_Run_22);
        FunctionMocker::internal_ctor_70130(&raw mut (*this).gmock00_Die_23);
    }

    /// See issue v8:8185
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const MockTask_VTABLE.0.0.slots as *const rt::Table;
        Self::Die(this);
        FunctionMocker::internal_dtor_d488c(&raw mut (*this).gmock00_Die_23);
        FunctionMocker::internal_dtor_d488c(&raw mut (*this).gmock00_Run_22);
        Task::dtor(this as *mut Task);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock00_Run_22.base,
            this as *const rt::c_void,
            c"Run".as_ptr(),
        );
        FunctionMocker::internal_Invoke_cc88f(&raw mut (*this).gmock00_Run_22);
    }

    #[inline]
    pub unsafe fn gmock_Run(this: *mut Self) -> MockSpec<__Cr_tuple_ae173> {
        UntypedFunctionMockerBase::RegisterOwner(&raw mut (*this).gmock00_Run_22.base, this as *const rt::c_void);
        FunctionMocker::With(&raw mut (*this).gmock00_Run_22)
    }

    #[inline]
    pub unsafe fn Die(this: *mut Self) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock00_Die_23.base,
            this as *const rt::c_void,
            c"Die".as_ptr(),
        );
        FunctionMocker::internal_Invoke_cc88f(&raw mut (*this).gmock00_Die_23);
    }

    #[inline]
    pub unsafe fn gmock_Die(this: *mut Self) -> MockSpec<__Cr_tuple_ae173> {
        UntypedFunctionMockerBase::RegisterOwner(&raw mut (*this).gmock00_Die_23.base, this as *const rt::c_void);
        FunctionMocker::With(&raw mut (*this).gmock00_Die_23)
    }
}

/// Needs to be in v8::platform due to BlockUntilQueueEmptyForTesting
/// being private.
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
        rt::local!(queue, TaskQueue);
        TaskQueue::ctor(queue);
        let _queue = rt::guard(queue);
        rt::local!(thread1, WorkerThread);
        WorkerThread::ctor(thread1, queue);
        let _thread1 = rt::guard(thread1);
        rt::local!(thread2, WorkerThread);
        WorkerThread::ctor(thread2, queue);
        let _thread2 = rt::guard(thread2);
        rt::local!(s, InSequence);
        InSequence::ctor(s);
        let _s = rt::guard(s);
        let p_1 = rt::operator_new(size_of::<StrictMock<MockTask>>()) as *mut StrictMock<MockTask>;
        StrictMock::<MockTask>::testing_ctor_62251(p_1);
        let mut task = unique_ptr_StrictMock_MockTask::new_165(p_1);
        let _task = rt::guard(&raw mut task);
        MockSpec::<__Cr_tuple_ae173>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_38cab(
            MockSpec::<__Cr_tuple_ae173>::call(
                &mut MockTask::gmock_Run(task.get() as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/worker-thread-unittest.cc".as_ptr(),
            37,
            c"*task.get()".as_ptr(),
            c"Run()".as_ptr(),
        );
        MockSpec::<__Cr_tuple_ae173>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_38cab(
            MockSpec::<__Cr_tuple_ae173>::call(
                &mut MockTask::gmock_Die(task.get() as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/worker-thread-unittest.cc".as_ptr(),
            38,
            c"*task.get()".as_ptr(),
            c"Die()".as_ptr(),
        );
        TaskQueue::Append(
            queue,
            __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<StrictMock<MockTask>>(&raw mut task),
        );
        // The next call should not time out.
        TaskQueue::BlockUntilQueueEmptyForTesting(queue);
        TaskQueue::Terminate(queue);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const WorkerThreadTest_PostSingleTask_Test_VTABLE.0.0.slots as *const rt::Table;
        // Needs to be in v8::platform due to BlockUntilQueueEmptyForTesting
        // being private.
    }
}

pub static WorkerThreadTest_PostSingleTask_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WorkerThreadTest_PostSingleTask_Test_test_info_() {
    *WorkerThreadTest_PostSingleTask_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c88a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WorkerThreadTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PostSingleTask".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libplatform/worker-thread-unittest.cc".as_ptr(),
                30,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libplatform/worker-thread-unittest.cc".as_ptr(),
                30,
            ),
            unique_ptr_c88a::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<WorkerThreadTest_PostSingleTask_Test>>(TestFactoryImpl::<
                        WorkerThreadTest_PostSingleTask_Test,
                    >::internal_new_71f76(
                    ));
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
        rt::local!(queue, TaskQueue);
        TaskQueue::ctor(queue);
        let _queue = rt::guard(queue);
        for _ in 0..WorkerThreadTest_Basic_Test_TestBody_kNumTasks {
            rt::local!(s, InSequence);
            InSequence::ctor(s);
            let _s = rt::guard(s);
            let p_1 = rt::operator_new(size_of::<StrictMock<MockTask>>()) as *mut StrictMock<MockTask>;
            StrictMock::<MockTask>::testing_ctor_62251(p_1);
            let mut task = unique_ptr_StrictMock_MockTask::new_165(p_1);
            let _task = rt::guard(&raw mut task);
            MockSpec::<__Cr_tuple_ae173>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_38cab(
                MockSpec::<__Cr_tuple_ae173>::call(
                    &mut MockTask::gmock_Run(task.get() as *mut MockTask),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/libplatform/worker-thread-unittest.cc".as_ptr(),
                55,
                c"*task.get()".as_ptr(),
                c"Run()".as_ptr(),
            );
            MockSpec::<__Cr_tuple_ae173>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_38cab(
                MockSpec::<__Cr_tuple_ae173>::call(
                    &mut MockTask::gmock_Die(task.get() as *mut MockTask),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/libplatform/worker-thread-unittest.cc".as_ptr(),
                56,
                c"*task.get()".as_ptr(),
                c"Die()".as_ptr(),
            );
            TaskQueue::Append(
                queue,
                __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<StrictMock<MockTask>>(&raw mut task),
            );
        }
        rt::local!(thread1, WorkerThread);
        WorkerThread::ctor(thread1, queue);
        let _thread1 = rt::guard(thread1);
        rt::local!(thread2, WorkerThread);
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0534);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WorkerThreadTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/libplatform/worker-thread-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    48,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libplatform/worker-thread-unittest.cc".as_ptr(),
                48,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libplatform/worker-thread-unittest.cc".as_ptr(),
                48,
            ),
            unique_ptr_0534::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WorkerThreadTest_Basic_Test>>(TestFactoryImpl::<
                    WorkerThreadTest_Basic_Test,
                >::internal_new_34c62(
                ));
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
