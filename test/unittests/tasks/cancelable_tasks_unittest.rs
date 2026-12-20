// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/tasks/cancelable-tasks-unittest.cc

use crate::include::v8_platform::Task;
use crate::lib::__atomic::atomic::{
    __Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_bool_0, __atomic_base_usize_0,
};
use crate::lib::__atomic::memory_order::memory_order_seq_cst;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_1082_51082, __Cr_unique_ptr_6efe_06efe, __Cr_unique_ptr_85da_d85da, __Cr_unique_ptr_TestTask_5140e,
    __Cr_unique_ptr_a975_4a975, __Cr_unique_ptr_ad4d_2ad4d, make_unique_T_712, unique_ptr_2191, unique_ptr_2323,
    unique_ptr_5e78, unique_ptr_6310, unique_ptr_cea8, unique_ptr_fcbc,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::src::tasks::cancelable_task::{
    Cancelable, CancelableTaskManager, Cancelable_Status, Cancelable_vtable, TryAbortResult, try_abort_result,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::make_unique_TestTask_0;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::AnyOf_04bc;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_CancelableTaskManagerTest;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher, VariadicMatcher_AnyOfMatcherImpl_3442,
    internal_MakePredicateFormatterFromMatcher_T_1737_827cb,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Eq;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestTask {
    pub base_Task: Task,
    pub base_Cancelable: Cancelable,
    pub result_: *mut __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub mode_: TestTask_Mode,
    pub test_: *mut CancelableTaskManagerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestTask_vtable {
    pub destroy: unsafe fn(*mut TestTask),
    pub delete: unsafe fn(*mut TestTask),
    pub Run: unsafe fn(*mut TestTask),
}

pub static TestTask_VTABLE: rt::Const<(rt::VTable<TestTask_vtable>, rt::VTable<Cancelable_vtable>)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestTask_vtable {
            destroy: TestTask::dtor,
            delete: |p0| unsafe {
                TestTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: TestTask::Run,
        },
    },
    rt::VTable {
        offset_to_top: -8,
        type_info: std::ptr::null(),
        slots: Cancelable_vtable {
            destroy: |p0| unsafe { TestTask::dtor((p0 as *mut u8).sub(8) as *mut TestTask) },
            delete: |p0| unsafe {
                TestTask::dtor((p0 as *mut u8).sub(8) as *mut TestTask);
                rt::operator_delete((p0 as *mut u8).sub(8) as *mut rt::c_void);
            },
        },
    },
));

impl TestTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Cancelable::dtor(&raw mut (*this).base_Cancelable);
        Task::dtor(this as *mut Task);
    }
}

pub type TestTask_Mode = u32;
impl TestTask {
    pub const kDoNothing: TestTask_Mode = 0;
    pub const kWaitTillCancelTriggered: TestTask_Mode = 1;
    pub const kCheckNotRun: TestTask_Mode = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequentialRunner {
    pub task_: __Cr_unique_ptr_TestTask_5140e,
    pub task_id_: usize,
}

impl rt::Destroy for SequentialRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequentialRunner) { SequentialRunner::dtor(this) }
}

impl SequentialRunner {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_unique_ptr_TestTask_5140e::__Cr_dtor_58a62(&raw mut (*this).task_); }

    #[inline]
    pub unsafe fn new(mut task: __Cr_unique_ptr_TestTask_5140e) -> Self {
        let _task = rt::guard(&raw mut task);
        let mut this = Self { task_: __Cr_unique_ptr_TestTask_5140e::new(&raw mut task), task_id_: 0 };
        this.task_id_ = Cancelable::id(&raw mut (*this.task_.op_arrow()).base_Cancelable);
        this
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        TestTask::Run((*this).task_.op_arrow());
        __Cr_unique_ptr_TestTask_5140e::__Cr_reset_TestTask_ptr_273d9(
            &raw mut (*this).task_,
            std::ptr::null_mut::<TestTask>(),
        );
    }

    #[inline]
    pub unsafe fn task_id(self) -> usize { self.task_id_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedRunner {
    pub base: Thread,
    pub task_: __Cr_unique_ptr_TestTask_5140e,
    pub task_id_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedRunner_vtable {
    pub destroy: unsafe fn(*mut ThreadedRunner),
    pub delete: unsafe fn(*mut ThreadedRunner),
    pub Run: unsafe fn(*mut ThreadedRunner),
    pub NotifyStartedAndDispatch: unsafe fn(*mut ThreadedRunner),
    pub Dispatch: unsafe fn(*mut ThreadedRunner),
}

impl rt::Destroy for ThreadedRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThreadedRunner) { ThreadedRunner::dtor(this) }
}

pub static ThreadedRunner_VTABLE: rt::Const<(rt::VTable<ThreadedRunner_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadedRunner_vtable {
        destroy: ThreadedRunner::dtor,
        delete: |p0| unsafe {
            ThreadedRunner::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: ThreadedRunner::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl ThreadedRunner {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_unique_ptr_TestTask_5140e::__Cr_dtor_58a62(&raw mut (*this).task_);
        Thread::dtor(this as *mut Thread);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut task: __Cr_unique_ptr_TestTask_5140e) {
        let _task = rt::guard(&raw mut task);
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"runner thread".as_ptr(), 0));
        (*this).base.vptr = &raw const ThreadedRunner_VTABLE.0.0.slots as *const rt::Table;
        (*this).task_ = __Cr_unique_ptr_TestTask_5140e::new(&raw mut task);
        (*this).task_id_ = Cancelable::id(&raw mut (*(*this).task_.op_arrow()).base_Cancelable);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        TestTask::Run((*this).task_.op_arrow());
        __Cr_unique_ptr_TestTask_5140e::__Cr_reset_TestTask_ptr_273d9(
            &raw mut (*this).task_,
            std::ptr::null_mut::<TestTask>(),
        );
    }

    #[inline]
    pub unsafe fn task_id(this: *const Self) -> usize { (*this).task_id_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTest {
    pub base: Test,
    pub manager_: CancelableTaskManager,
    pub cancel_triggered_: __Cr_atomic_d82f7<bool, __atomic_base_bool_0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTest_vtable {
    pub destroy: unsafe fn(*mut CancelableTaskManagerTest),
    pub delete: unsafe fn(*mut CancelableTaskManagerTest),
    pub SetUp: unsafe fn(*mut CancelableTaskManagerTest),
    pub TearDown: unsafe fn(*mut CancelableTaskManagerTest),
    pub TestBody: unsafe fn(*mut CancelableTaskManagerTest),
    pub Setup: unsafe fn(*mut CancelableTaskManagerTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CancelableTaskManagerTest_VTABLE: rt::Const<(rt::VTable<CancelableTaskManagerTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CancelableTaskManagerTest_vtable {
            destroy: CancelableTaskManagerTest::dtor,
            delete: |p0| unsafe {
                CancelableTaskManagerTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CancelableTaskManagerTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const CancelableTaskManagerTest_VTABLE.0.0.slots as *const rt::Table;
        CancelableTaskManager::ctor(&raw mut (*this).manager_);
        (*this).cancel_triggered_ = __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_T_e4ee5(false);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const CancelableTaskManagerTest_VTABLE.0.0.slots as *const rt::Table;
        CancelableTaskManager::dtor(&raw mut (*this).manager_);
        Test::dtor(this as *mut Test);
    }

    #[inline]
    pub unsafe fn manager(this: *mut Self) -> *mut CancelableTaskManager { &raw mut (*this).manager_ }

    #[inline]
    pub unsafe fn NewTask(
        this: *mut Self,
        result: *mut __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
        mode: TestTask_Mode,
    ) -> __Cr_unique_ptr_TestTask_5140e {
        make_unique_TestTask_0(this, result, mode)
    }

    #[inline]
    pub unsafe fn CancelAndWait(this: *mut Self) {
        __atomic_base_bool_0::store(&raw mut (*this).cancel_triggered_.base, true, memory_order_seq_cst);
        CancelableTaskManager::CancelAndWait(&raw mut (*this).manager_);
    }

    #[inline]
    pub unsafe fn TryAbortAll(this: *mut Self) -> TryAbortResult {
        __atomic_base_bool_0::store(&raw mut (*this).cancel_triggered_.base, true, memory_order_seq_cst);
        CancelableTaskManager::TryAbortAll(&raw mut (*this).manager_)
    }

    #[inline]
    pub unsafe fn cancel_triggered(this: *const Self) -> bool {
        __atomic_base_bool_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).cancel_triggered_.base,
            memory_order_seq_cst,
        )
    }
}

impl TestTask {
    pub unsafe fn ctor(
        this: *mut Self,
        test: *mut CancelableTaskManagerTest,
        result: *mut __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
        mode: TestTask_Mode,
    ) {
        *(this as *mut Task) = Task::new();
        Cancelable::ctor(&raw mut (*this).base_Cancelable, CancelableTaskManagerTest::manager(test));
        (*this).base_Task.vptr = &raw const TestTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_Cancelable.vptr = &raw const TestTask_VTABLE.0.1.slots as *const rt::Table;
        (*this).result_ = result;
        (*this).mode_ = mode;
        (*this).test_ = test;
    }

    /// Task override.
    pub unsafe fn Run(this: *mut Self) {
        if !Cancelable::TryRun(&raw mut (*this).base_Cancelable, std::ptr::null_mut::<Cancelable_Status>()) {
            return;
        }
        __atomic_base_usize_0::store(
            &raw mut (*(*this).result_).base.base,
            Cancelable::id(&raw mut (*this).base_Cancelable),
            memory_order_seq_cst,
        );
        match (*this).mode_ {
            Self::kWaitTillCancelTriggered => {
                // Simple busy wait until the main thread tried to cancel.
                while !CancelableTaskManagerTest::cancel_triggered((*this).test_) {}
            }
            Self::kCheckNotRun => {
                // Check that we never execute {RunInternal}.
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(false),
                        expected_result: true,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_3.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                                    __size_: 55,
                                    _of: std::marker::PhantomData,
                                },
                                114,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"false".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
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
pub struct CancelableTaskManagerTest_EmptyCancelableTaskManager_Test {
    pub base: CancelableTaskManagerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTest_EmptyCancelableTaskManager_Test_vtable {
    pub destroy: unsafe fn(*mut CancelableTaskManagerTest_EmptyCancelableTaskManager_Test),
    pub delete: unsafe fn(*mut CancelableTaskManagerTest_EmptyCancelableTaskManager_Test),
    pub SetUp: unsafe fn(*mut CancelableTaskManagerTest_EmptyCancelableTaskManager_Test),
    pub TearDown: unsafe fn(*mut CancelableTaskManagerTest_EmptyCancelableTaskManager_Test),
    pub TestBody: unsafe fn(*mut CancelableTaskManagerTest_EmptyCancelableTaskManager_Test),
    pub Setup: unsafe fn(
        *mut CancelableTaskManagerTest_EmptyCancelableTaskManager_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CancelableTaskManagerTest_EmptyCancelableTaskManager_Test_VTABLE: rt::Const<(
    rt::VTable<CancelableTaskManagerTest_EmptyCancelableTaskManager_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CancelableTaskManagerTest_EmptyCancelableTaskManager_Test_vtable {
        destroy: CancelableTaskManagerTest_EmptyCancelableTaskManager_Test::dtor,
        delete: |p0| unsafe {
            CancelableTaskManagerTest_EmptyCancelableTaskManager_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CancelableTaskManagerTest_EmptyCancelableTaskManager_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CancelableTaskManagerTest_EmptyCancelableTaskManager_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CancelableTaskManagerTest::ctor(this as *mut CancelableTaskManagerTest);
        (*this).base.base.vptr =
            &raw const CancelableTaskManagerTest_EmptyCancelableTaskManager_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        CancelableTaskManagerTest::CancelAndWait(this as *mut CancelableTaskManagerTest);
    }
}

pub static CancelableTaskManagerTest_EmptyCancelableTaskManager_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CancelableTaskManagerTest_EmptyCancelableTaskManager_Test_test_info_() {
    *CancelableTaskManagerTest_EmptyCancelableTaskManager_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ad4d_2ad4d);
        string::ctor_0(t_1.p(), c"CancelableTaskManagerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EmptyCancelableTaskManager".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_CancelableTaskManagerTest(),
            SuiteApiResolver::<CancelableTaskManagerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                123,
            ),
            SuiteApiResolver::<CancelableTaskManagerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                123,
            ),
            __Cr_unique_ptr_ad4d_2ad4d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CancelableTaskManagerTest_EmptyCancelableTaskManager_Test>,
                >(TestFactoryImpl::<
                    CancelableTaskManagerTest_EmptyCancelableTaskManager_Test,
                >::internal_new_d0493());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CancelableTaskManagerTest_EmptyCancelableTaskManager_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CancelableTaskManagerTest::dtor(this as *mut CancelableTaskManagerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTest_SequentialCancelAndWait_Test {
    pub base: CancelableTaskManagerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTest_SequentialCancelAndWait_Test_vtable {
    pub destroy: unsafe fn(*mut CancelableTaskManagerTest_SequentialCancelAndWait_Test),
    pub delete: unsafe fn(*mut CancelableTaskManagerTest_SequentialCancelAndWait_Test),
    pub SetUp: unsafe fn(*mut CancelableTaskManagerTest_SequentialCancelAndWait_Test),
    pub TearDown: unsafe fn(*mut CancelableTaskManagerTest_SequentialCancelAndWait_Test),
    pub TestBody: unsafe fn(*mut CancelableTaskManagerTest_SequentialCancelAndWait_Test),
    pub Setup: unsafe fn(
        *mut CancelableTaskManagerTest_SequentialCancelAndWait_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CancelableTaskManagerTest_SequentialCancelAndWait_Test_VTABLE: rt::Const<(
    rt::VTable<CancelableTaskManagerTest_SequentialCancelAndWait_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CancelableTaskManagerTest_SequentialCancelAndWait_Test_vtable {
        destroy: CancelableTaskManagerTest_SequentialCancelAndWait_Test::dtor,
        delete: |p0| unsafe {
            CancelableTaskManagerTest_SequentialCancelAndWait_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CancelableTaskManagerTest_SequentialCancelAndWait_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CancelableTaskManagerTest_SequentialCancelAndWait_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CancelableTaskManagerTest::ctor(this as *mut CancelableTaskManagerTest);
        (*this).base.base.vptr =
            &raw const CancelableTaskManagerTest_SequentialCancelAndWait_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut result1 = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        let mut runner1 = SequentialRunner::new(CancelableTaskManagerTest::NewTask(
            this as *mut CancelableTaskManagerTest,
            &raw mut result1,
            TestTask::kCheckNotRun,
        ));
        let _runner1 = rt::guard(&raw mut runner1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_atomic_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"result1".as_ptr(),
                &0,
                &raw const result1,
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
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        130,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        CancelableTaskManagerTest::CancelAndWait(this as *mut CancelableTaskManagerTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_atomic_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"result1".as_ptr(),
                &0,
                &raw const result1,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        SequentialRunner::Run(&raw mut runner1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_atomic_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"result1".as_ptr(),
                &0,
                &raw const result1,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static CancelableTaskManagerTest_SequentialCancelAndWait_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CancelableTaskManagerTest_SequentialCancelAndWait_Test_test_info_() {
    *CancelableTaskManagerTest_SequentialCancelAndWait_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cea8);
        string::ctor_0(t_1.p(), c"CancelableTaskManagerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SequentialCancelAndWait".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_CancelableTaskManagerTest(),
            SuiteApiResolver::<CancelableTaskManagerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                127,
            ),
            SuiteApiResolver::<CancelableTaskManagerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                127,
            ),
            unique_ptr_cea8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CancelableTaskManagerTest_SequentialCancelAndWait_Test>>(
                    TestFactoryImpl::<CancelableTaskManagerTest_SequentialCancelAndWait_Test>::internal_new_ec1f3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CancelableTaskManagerTest_SequentialCancelAndWait_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CancelableTaskManagerTest::dtor(this as *mut CancelableTaskManagerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTest_SequentialMultipleTasks_Test {
    pub base: CancelableTaskManagerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTest_SequentialMultipleTasks_Test_vtable {
    pub destroy: unsafe fn(*mut CancelableTaskManagerTest_SequentialMultipleTasks_Test),
    pub delete: unsafe fn(*mut CancelableTaskManagerTest_SequentialMultipleTasks_Test),
    pub SetUp: unsafe fn(*mut CancelableTaskManagerTest_SequentialMultipleTasks_Test),
    pub TearDown: unsafe fn(*mut CancelableTaskManagerTest_SequentialMultipleTasks_Test),
    pub TestBody: unsafe fn(*mut CancelableTaskManagerTest_SequentialMultipleTasks_Test),
    pub Setup: unsafe fn(
        *mut CancelableTaskManagerTest_SequentialMultipleTasks_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CancelableTaskManagerTest_SequentialMultipleTasks_Test_VTABLE: rt::Const<(
    rt::VTable<CancelableTaskManagerTest_SequentialMultipleTasks_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CancelableTaskManagerTest_SequentialMultipleTasks_Test_vtable {
        destroy: CancelableTaskManagerTest_SequentialMultipleTasks_Test::dtor,
        delete: |p0| unsafe {
            CancelableTaskManagerTest_SequentialMultipleTasks_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CancelableTaskManagerTest_SequentialMultipleTasks_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CancelableTaskManagerTest_SequentialMultipleTasks_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CancelableTaskManagerTest::ctor(this as *mut CancelableTaskManagerTest);
        (*this).base.base.vptr =
            &raw const CancelableTaskManagerTest_SequentialMultipleTasks_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut result1 = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        let mut result2 = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        let mut runner1 = SequentialRunner::new(CancelableTaskManagerTest::NewTask(
            this as *mut CancelableTaskManagerTest,
            &raw mut result1,
            TestTask::kDoNothing,
        ));
        let _runner1 = rt::guard(&raw mut runner1);
        let mut runner2 = SequentialRunner::new(CancelableTaskManagerTest::NewTask(
            this as *mut CancelableTaskManagerTest,
            &raw mut result2,
            TestTask::kDoNothing,
        ));
        let _runner2 = rt::guard(&raw mut runner2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"runner1.task_id()".as_ptr(),
                &1,
                &runner1.task_id(),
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
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        142,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"runner2.task_id()".as_ptr(),
                &2,
                &runner2.task_id(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        143,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_atomic_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"result1".as_ptr(),
                &0,
                &raw const result1,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        SequentialRunner::Run(&raw mut runner1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_atomic_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"result1".as_ptr(),
                &1,
                &raw const result1,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_atomic_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"result2".as_ptr(),
                &0,
                &raw const result2,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        149,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        SequentialRunner::Run(&raw mut runner2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_atomic_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"result2".as_ptr(),
                &2,
                &raw const result2,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        151,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        CancelableTaskManagerTest::CancelAndWait(this as *mut CancelableTaskManagerTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b08af(
                &raw mut gtest_ar,
                c"TryAbortResult::kTaskRemoved".as_ptr(),
                c"manager()->TryAbort(1)".as_ptr(),
                &try_abort_result::kTaskRemoved,
                &CancelableTaskManager::TryAbort(
                    CancelableTaskManagerTest::manager(this as *mut CancelableTaskManagerTest),
                    1,
                ),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b08af(
                &raw mut gtest_ar,
                c"TryAbortResult::kTaskRemoved".as_ptr(),
                c"manager()->TryAbort(2)".as_ptr(),
                &try_abort_result::kTaskRemoved,
                &CancelableTaskManager::TryAbort(
                    CancelableTaskManagerTest::manager(this as *mut CancelableTaskManagerTest),
                    2,
                ),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        155,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
    }
}

pub static CancelableTaskManagerTest_SequentialMultipleTasks_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CancelableTaskManagerTest_SequentialMultipleTasks_Test_test_info_() {
    *CancelableTaskManagerTest_SequentialMultipleTasks_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5e78);
        string::ctor_0(t_1.p(), c"CancelableTaskManagerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SequentialMultipleTasks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_CancelableTaskManagerTest(),
            SuiteApiResolver::<CancelableTaskManagerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                137,
            ),
            SuiteApiResolver::<CancelableTaskManagerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                137,
            ),
            unique_ptr_5e78::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CancelableTaskManagerTest_SequentialMultipleTasks_Test>>(
                    TestFactoryImpl::<CancelableTaskManagerTest_SequentialMultipleTasks_Test>::internal_new_17112(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CancelableTaskManagerTest_SequentialMultipleTasks_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CancelableTaskManagerTest::dtor(this as *mut CancelableTaskManagerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTest_ThreadedMultipleTasksStarted_Test {
    pub base: CancelableTaskManagerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTest_ThreadedMultipleTasksStarted_Test_vtable {
    pub destroy: unsafe fn(*mut CancelableTaskManagerTest_ThreadedMultipleTasksStarted_Test),
    pub delete: unsafe fn(*mut CancelableTaskManagerTest_ThreadedMultipleTasksStarted_Test),
    pub SetUp: unsafe fn(*mut CancelableTaskManagerTest_ThreadedMultipleTasksStarted_Test),
    pub TearDown: unsafe fn(*mut CancelableTaskManagerTest_ThreadedMultipleTasksStarted_Test),
    pub TestBody: unsafe fn(*mut CancelableTaskManagerTest_ThreadedMultipleTasksStarted_Test),
    pub Setup: unsafe fn(
        *mut CancelableTaskManagerTest_ThreadedMultipleTasksStarted_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CancelableTaskManagerTest_ThreadedMultipleTasksStarted_Test_VTABLE: rt::Const<(
    rt::VTable<CancelableTaskManagerTest_ThreadedMultipleTasksStarted_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CancelableTaskManagerTest_ThreadedMultipleTasksStarted_Test_vtable {
        destroy: CancelableTaskManagerTest_ThreadedMultipleTasksStarted_Test::dtor,
        delete: |p0| unsafe {
            CancelableTaskManagerTest_ThreadedMultipleTasksStarted_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CancelableTaskManagerTest_ThreadedMultipleTasksStarted_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CancelableTaskManagerTest_ThreadedMultipleTasksStarted_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CancelableTaskManagerTest::ctor(this as *mut CancelableTaskManagerTest);
        (*this).base.base.vptr =
            &raw const CancelableTaskManagerTest_ThreadedMultipleTasksStarted_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut result1 = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        let mut result2 = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        rt::local!(runner1, ThreadedRunner);
        ThreadedRunner::ctor(
            runner1,
            CancelableTaskManagerTest::NewTask(
                this as *mut CancelableTaskManagerTest,
                &raw mut result1,
                TestTask::kWaitTillCancelTriggered,
            ),
        );
        let _runner1 = rt::guard(runner1);
        rt::local!(runner2, ThreadedRunner);
        ThreadedRunner::ctor(
            runner2,
            CancelableTaskManagerTest::NewTask(
                this as *mut CancelableTaskManagerTest,
                &raw mut result2,
                TestTask::kWaitTillCancelTriggered,
            ),
        );
        let _runner2 = rt::guard(runner2);
        rt::check!(Thread::Start(runner1 as *mut Thread), V8_Fatal, c"runner1.Start()");
        rt::check!(Thread::Start(runner2 as *mut Thread), V8_Fatal, c"runner2.Start()");
        // Busy wait on result to make sure both tasks are done.
        while __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const result1.base.base,
            memory_order_seq_cst,
        ) == 0
            || __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
                &raw const result2.base.base,
                memory_order_seq_cst,
            ) == 0
        {}
        CancelableTaskManagerTest::CancelAndWait(this as *mut CancelableTaskManagerTest);
        Thread::Join(runner1 as *mut Thread);
        Thread::Join(runner2 as *mut Thread);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_atomic_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"result1".as_ptr(),
                &1,
                &raw const result1,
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
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        171,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_atomic_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"result2".as_ptr(),
                &2,
                &raw const result2,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        172,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static CancelableTaskManagerTest_ThreadedMultipleTasksStarted_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CancelableTaskManagerTest_ThreadedMultipleTasksStarted_Test_test_info_() {
    *CancelableTaskManagerTest_ThreadedMultipleTasksStarted_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fcbc);
        string::ctor_0(t_1.p(), c"CancelableTaskManagerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ThreadedMultipleTasksStarted".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_CancelableTaskManagerTest(),
            SuiteApiResolver::<CancelableTaskManagerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<CancelableTaskManagerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                158,
            ),
            unique_ptr_fcbc::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CancelableTaskManagerTest_ThreadedMultipleTasksStarted_Test>,
                >(TestFactoryImpl::<
                    CancelableTaskManagerTest_ThreadedMultipleTasksStarted_Test,
                >::internal_new_2fc0a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CancelableTaskManagerTest_ThreadedMultipleTasksStarted_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CancelableTaskManagerTest::dtor(this as *mut CancelableTaskManagerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTest_ThreadedMultipleTasksNotRun_Test {
    pub base: CancelableTaskManagerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTest_ThreadedMultipleTasksNotRun_Test_vtable {
    pub destroy: unsafe fn(*mut CancelableTaskManagerTest_ThreadedMultipleTasksNotRun_Test),
    pub delete: unsafe fn(*mut CancelableTaskManagerTest_ThreadedMultipleTasksNotRun_Test),
    pub SetUp: unsafe fn(*mut CancelableTaskManagerTest_ThreadedMultipleTasksNotRun_Test),
    pub TearDown: unsafe fn(*mut CancelableTaskManagerTest_ThreadedMultipleTasksNotRun_Test),
    pub TestBody: unsafe fn(*mut CancelableTaskManagerTest_ThreadedMultipleTasksNotRun_Test),
    pub Setup: unsafe fn(
        *mut CancelableTaskManagerTest_ThreadedMultipleTasksNotRun_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CancelableTaskManagerTest_ThreadedMultipleTasksNotRun_Test_VTABLE: rt::Const<(
    rt::VTable<CancelableTaskManagerTest_ThreadedMultipleTasksNotRun_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CancelableTaskManagerTest_ThreadedMultipleTasksNotRun_Test_vtable {
        destroy: CancelableTaskManagerTest_ThreadedMultipleTasksNotRun_Test::dtor,
        delete: |p0| unsafe {
            CancelableTaskManagerTest_ThreadedMultipleTasksNotRun_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CancelableTaskManagerTest_ThreadedMultipleTasksNotRun_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CancelableTaskManagerTest_ThreadedMultipleTasksNotRun_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CancelableTaskManagerTest::ctor(this as *mut CancelableTaskManagerTest);
        (*this).base.base.vptr =
            &raw const CancelableTaskManagerTest_ThreadedMultipleTasksNotRun_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut result1 = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        let mut result2 = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        rt::local!(runner1, ThreadedRunner);
        ThreadedRunner::ctor(
            runner1,
            CancelableTaskManagerTest::NewTask(
                this as *mut CancelableTaskManagerTest,
                &raw mut result1,
                TestTask::kCheckNotRun,
            ),
        );
        let _runner1 = rt::guard(runner1);
        rt::local!(runner2, ThreadedRunner);
        ThreadedRunner::ctor(
            runner2,
            CancelableTaskManagerTest::NewTask(
                this as *mut CancelableTaskManagerTest,
                &raw mut result2,
                TestTask::kCheckNotRun,
            ),
        );
        let _runner2 = rt::guard(runner2);
        CancelableTaskManagerTest::CancelAndWait(this as *mut CancelableTaskManagerTest);
        // Tasks are canceled, hence the runner will bail out and not update result.
        rt::check!(Thread::Start(runner1 as *mut Thread), V8_Fatal, c"runner1.Start()");
        rt::check!(Thread::Start(runner2 as *mut Thread), V8_Fatal, c"runner2.Start()");
        Thread::Join(runner1 as *mut Thread);
        Thread::Join(runner2 as *mut Thread);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_atomic_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"result1".as_ptr(),
                &0,
                &raw const result1,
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
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        186,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_atomic_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"result2".as_ptr(),
                &0,
                &raw const result2,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        187,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static CancelableTaskManagerTest_ThreadedMultipleTasksNotRun_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CancelableTaskManagerTest_ThreadedMultipleTasksNotRun_Test_test_info_() {
    *CancelableTaskManagerTest_ThreadedMultipleTasksNotRun_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2323);
        string::ctor_0(t_1.p(), c"CancelableTaskManagerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ThreadedMultipleTasksNotRun".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_CancelableTaskManagerTest(),
            SuiteApiResolver::<CancelableTaskManagerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                175,
            ),
            SuiteApiResolver::<CancelableTaskManagerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                175,
            ),
            unique_ptr_2323::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CancelableTaskManagerTest_ThreadedMultipleTasksNotRun_Test>,
                >(TestFactoryImpl::<
                    CancelableTaskManagerTest_ThreadedMultipleTasksNotRun_Test,
                >::internal_new_fff2a069ee939a81());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CancelableTaskManagerTest_ThreadedMultipleTasksNotRun_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CancelableTaskManagerTest::dtor(this as *mut CancelableTaskManagerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTest_RemoveBeforeCancelAndWait_Test {
    pub base: CancelableTaskManagerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTest_RemoveBeforeCancelAndWait_Test_vtable {
    pub destroy: unsafe fn(*mut CancelableTaskManagerTest_RemoveBeforeCancelAndWait_Test),
    pub delete: unsafe fn(*mut CancelableTaskManagerTest_RemoveBeforeCancelAndWait_Test),
    pub SetUp: unsafe fn(*mut CancelableTaskManagerTest_RemoveBeforeCancelAndWait_Test),
    pub TearDown: unsafe fn(*mut CancelableTaskManagerTest_RemoveBeforeCancelAndWait_Test),
    pub TestBody: unsafe fn(*mut CancelableTaskManagerTest_RemoveBeforeCancelAndWait_Test),
    pub Setup: unsafe fn(
        *mut CancelableTaskManagerTest_RemoveBeforeCancelAndWait_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CancelableTaskManagerTest_RemoveBeforeCancelAndWait_Test_VTABLE: rt::Const<(
    rt::VTable<CancelableTaskManagerTest_RemoveBeforeCancelAndWait_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CancelableTaskManagerTest_RemoveBeforeCancelAndWait_Test_vtable {
        destroy: CancelableTaskManagerTest_RemoveBeforeCancelAndWait_Test::dtor,
        delete: |p0| unsafe {
            CancelableTaskManagerTest_RemoveBeforeCancelAndWait_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CancelableTaskManagerTest_RemoveBeforeCancelAndWait_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CancelableTaskManagerTest_RemoveBeforeCancelAndWait_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CancelableTaskManagerTest::ctor(this as *mut CancelableTaskManagerTest);
        (*this).base.base.vptr =
            &raw const CancelableTaskManagerTest_RemoveBeforeCancelAndWait_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut result1 = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        rt::local!(runner1, ThreadedRunner);
        ThreadedRunner::ctor(
            runner1,
            CancelableTaskManagerTest::NewTask(
                this as *mut CancelableTaskManagerTest,
                &raw mut result1,
                TestTask::kCheckNotRun,
            ),
        );
        let _runner1 = rt::guard(runner1);
        let id = ThreadedRunner::task_id(runner1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(&raw mut gtest_ar, c"1u".as_ptr(), c"id".as_ptr(), &1, &raw const id);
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
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        194,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b08af(
                &raw mut gtest_ar,
                c"TryAbortResult::kTaskAborted".as_ptr(),
                c"manager()->TryAbort(id)".as_ptr(),
                &try_abort_result::kTaskAborted,
                &CancelableTaskManager::TryAbort(
                    CancelableTaskManagerTest::manager(this as *mut CancelableTaskManagerTest),
                    id,
                ),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        195,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        rt::check!(Thread::Start(runner1 as *mut Thread), V8_Fatal, c"runner1.Start()");
        Thread::Join(runner1 as *mut Thread);
        CancelableTaskManagerTest::CancelAndWait(this as *mut CancelableTaskManagerTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_atomic_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"result1".as_ptr(),
                &0,
                &raw const result1,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        199,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static CancelableTaskManagerTest_RemoveBeforeCancelAndWait_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CancelableTaskManagerTest_RemoveBeforeCancelAndWait_Test_test_info_() {
    *CancelableTaskManagerTest_RemoveBeforeCancelAndWait_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2191);
        string::ctor_0(t_1.p(), c"CancelableTaskManagerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RemoveBeforeCancelAndWait".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_CancelableTaskManagerTest(),
            SuiteApiResolver::<CancelableTaskManagerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                190,
            ),
            SuiteApiResolver::<CancelableTaskManagerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                190,
            ),
            unique_ptr_2191::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CancelableTaskManagerTest_RemoveBeforeCancelAndWait_Test>>(
                    TestFactoryImpl::<CancelableTaskManagerTest_RemoveBeforeCancelAndWait_Test>::internal_new_a4c9d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CancelableTaskManagerTest_RemoveBeforeCancelAndWait_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CancelableTaskManagerTest::dtor(this as *mut CancelableTaskManagerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTest_RemoveAfterCancelAndWait_Test {
    pub base: CancelableTaskManagerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTest_RemoveAfterCancelAndWait_Test_vtable {
    pub destroy: unsafe fn(*mut CancelableTaskManagerTest_RemoveAfterCancelAndWait_Test),
    pub delete: unsafe fn(*mut CancelableTaskManagerTest_RemoveAfterCancelAndWait_Test),
    pub SetUp: unsafe fn(*mut CancelableTaskManagerTest_RemoveAfterCancelAndWait_Test),
    pub TearDown: unsafe fn(*mut CancelableTaskManagerTest_RemoveAfterCancelAndWait_Test),
    pub TestBody: unsafe fn(*mut CancelableTaskManagerTest_RemoveAfterCancelAndWait_Test),
    pub Setup: unsafe fn(
        *mut CancelableTaskManagerTest_RemoveAfterCancelAndWait_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CancelableTaskManagerTest_RemoveAfterCancelAndWait_Test_VTABLE: rt::Const<(
    rt::VTable<CancelableTaskManagerTest_RemoveAfterCancelAndWait_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CancelableTaskManagerTest_RemoveAfterCancelAndWait_Test_vtable {
        destroy: CancelableTaskManagerTest_RemoveAfterCancelAndWait_Test::dtor,
        delete: |p0| unsafe {
            CancelableTaskManagerTest_RemoveAfterCancelAndWait_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CancelableTaskManagerTest_RemoveAfterCancelAndWait_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CancelableTaskManagerTest_RemoveAfterCancelAndWait_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CancelableTaskManagerTest::ctor(this as *mut CancelableTaskManagerTest);
        (*this).base.base.vptr =
            &raw const CancelableTaskManagerTest_RemoveAfterCancelAndWait_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut result1 = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        rt::local!(runner1, ThreadedRunner);
        ThreadedRunner::ctor(
            runner1,
            CancelableTaskManagerTest::NewTask(
                this as *mut CancelableTaskManagerTest,
                &raw mut result1,
                TestTask::kDoNothing,
            ),
        );
        let _runner1 = rt::guard(runner1);
        let id = ThreadedRunner::task_id(runner1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(&raw mut gtest_ar, c"1u".as_ptr(), c"id".as_ptr(), &1, &raw const id);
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
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        206,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        rt::check!(Thread::Start(runner1 as *mut Thread), V8_Fatal, c"runner1.Start()");
        Thread::Join(runner1 as *mut Thread);
        CancelableTaskManagerTest::CancelAndWait(this as *mut CancelableTaskManagerTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b08af(
                &raw mut gtest_ar,
                c"TryAbortResult::kTaskRemoved".as_ptr(),
                c"manager()->TryAbort(id)".as_ptr(),
                &try_abort_result::kTaskRemoved,
                &CancelableTaskManager::TryAbort(
                    CancelableTaskManagerTest::manager(this as *mut CancelableTaskManagerTest),
                    id,
                ),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        210,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_atomic_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"result1".as_ptr(),
                &1,
                &raw const result1,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        211,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static CancelableTaskManagerTest_RemoveAfterCancelAndWait_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CancelableTaskManagerTest_RemoveAfterCancelAndWait_Test_test_info_() {
    *CancelableTaskManagerTest_RemoveAfterCancelAndWait_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1082_51082);
        string::ctor_0(t_1.p(), c"CancelableTaskManagerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RemoveAfterCancelAndWait".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_CancelableTaskManagerTest(),
            SuiteApiResolver::<CancelableTaskManagerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                202,
            ),
            SuiteApiResolver::<CancelableTaskManagerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                202,
            ),
            __Cr_unique_ptr_1082_51082::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CancelableTaskManagerTest_RemoveAfterCancelAndWait_Test>>(
                    TestFactoryImpl::<CancelableTaskManagerTest_RemoveAfterCancelAndWait_Test>::internal_new_899cd(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CancelableTaskManagerTest_RemoveAfterCancelAndWait_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CancelableTaskManagerTest::dtor(this as *mut CancelableTaskManagerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTest_RemoveUnmanagedId_Test {
    pub base: CancelableTaskManagerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTest_RemoveUnmanagedId_Test_vtable {
    pub destroy: unsafe fn(*mut CancelableTaskManagerTest_RemoveUnmanagedId_Test),
    pub delete: unsafe fn(*mut CancelableTaskManagerTest_RemoveUnmanagedId_Test),
    pub SetUp: unsafe fn(*mut CancelableTaskManagerTest_RemoveUnmanagedId_Test),
    pub TearDown: unsafe fn(*mut CancelableTaskManagerTest_RemoveUnmanagedId_Test),
    pub TestBody: unsafe fn(*mut CancelableTaskManagerTest_RemoveUnmanagedId_Test),
    pub Setup:
        unsafe fn(*mut CancelableTaskManagerTest_RemoveUnmanagedId_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CancelableTaskManagerTest_RemoveUnmanagedId_Test_VTABLE: rt::Const<(
    rt::VTable<CancelableTaskManagerTest_RemoveUnmanagedId_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CancelableTaskManagerTest_RemoveUnmanagedId_Test_vtable {
        destroy: CancelableTaskManagerTest_RemoveUnmanagedId_Test::dtor,
        delete: |p0| unsafe {
            CancelableTaskManagerTest_RemoveUnmanagedId_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CancelableTaskManagerTest_RemoveUnmanagedId_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CancelableTaskManagerTest_RemoveUnmanagedId_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CancelableTaskManagerTest::ctor(this as *mut CancelableTaskManagerTest);
        (*this).base.base.vptr =
            &raw const CancelableTaskManagerTest_RemoveUnmanagedId_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b08af(
                &raw mut gtest_ar,
                c"TryAbortResult::kTaskRemoved".as_ptr(),
                c"manager()->TryAbort(1)".as_ptr(),
                &try_abort_result::kTaskRemoved,
                &CancelableTaskManager::TryAbort(
                    CancelableTaskManagerTest::manager(this as *mut CancelableTaskManagerTest),
                    1,
                ),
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
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        215,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b08af(
                &raw mut gtest_ar,
                c"TryAbortResult::kTaskRemoved".as_ptr(),
                c"manager()->TryAbort(2)".as_ptr(),
                &try_abort_result::kTaskRemoved,
                &CancelableTaskManager::TryAbort(
                    CancelableTaskManagerTest::manager(this as *mut CancelableTaskManagerTest),
                    2,
                ),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        216,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        CancelableTaskManagerTest::CancelAndWait(this as *mut CancelableTaskManagerTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b08af(
                &raw mut gtest_ar,
                c"TryAbortResult::kTaskRemoved".as_ptr(),
                c"manager()->TryAbort(1)".as_ptr(),
                &try_abort_result::kTaskRemoved,
                &CancelableTaskManager::TryAbort(
                    CancelableTaskManagerTest::manager(this as *mut CancelableTaskManagerTest),
                    1,
                ),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        218,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b08af(
                &raw mut gtest_ar,
                c"TryAbortResult::kTaskRemoved".as_ptr(),
                c"manager()->TryAbort(3)".as_ptr(),
                &try_abort_result::kTaskRemoved,
                &CancelableTaskManager::TryAbort(
                    CancelableTaskManagerTest::manager(this as *mut CancelableTaskManagerTest),
                    3,
                ),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        219,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static CancelableTaskManagerTest_RemoveUnmanagedId_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CancelableTaskManagerTest_RemoveUnmanagedId_Test_test_info_() {
    *CancelableTaskManagerTest_RemoveUnmanagedId_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6310);
        string::ctor_0(t_1.p(), c"CancelableTaskManagerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RemoveUnmanagedId".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_CancelableTaskManagerTest(),
            SuiteApiResolver::<CancelableTaskManagerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                214,
            ),
            SuiteApiResolver::<CancelableTaskManagerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                214,
            ),
            unique_ptr_6310::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CancelableTaskManagerTest_RemoveUnmanagedId_Test>>(
                    TestFactoryImpl::<CancelableTaskManagerTest_RemoveUnmanagedId_Test>::internal_new_fedab(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CancelableTaskManagerTest_RemoveUnmanagedId_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CancelableTaskManagerTest::dtor(this as *mut CancelableTaskManagerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTest_EmptyTryAbortAll_Test {
    pub base: CancelableTaskManagerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTest_EmptyTryAbortAll_Test_vtable {
    pub destroy: unsafe fn(*mut CancelableTaskManagerTest_EmptyTryAbortAll_Test),
    pub delete: unsafe fn(*mut CancelableTaskManagerTest_EmptyTryAbortAll_Test),
    pub SetUp: unsafe fn(*mut CancelableTaskManagerTest_EmptyTryAbortAll_Test),
    pub TearDown: unsafe fn(*mut CancelableTaskManagerTest_EmptyTryAbortAll_Test),
    pub TestBody: unsafe fn(*mut CancelableTaskManagerTest_EmptyTryAbortAll_Test),
    pub Setup:
        unsafe fn(*mut CancelableTaskManagerTest_EmptyTryAbortAll_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CancelableTaskManagerTest_EmptyTryAbortAll_Test_VTABLE: rt::Const<(
    rt::VTable<CancelableTaskManagerTest_EmptyTryAbortAll_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CancelableTaskManagerTest_EmptyTryAbortAll_Test_vtable {
        destroy: CancelableTaskManagerTest_EmptyTryAbortAll_Test::dtor,
        delete: |p0| unsafe {
            CancelableTaskManagerTest_EmptyTryAbortAll_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CancelableTaskManagerTest_EmptyTryAbortAll_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CancelableTaskManagerTest_EmptyTryAbortAll_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CancelableTaskManagerTest::ctor(this as *mut CancelableTaskManagerTest);
        (*this).base.base.vptr =
            &raw const CancelableTaskManagerTest_EmptyTryAbortAll_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b08af(
                &raw mut gtest_ar,
                c"TryAbortResult::kTaskRemoved".as_ptr(),
                c"TryAbortAll()".as_ptr(),
                &try_abort_result::kTaskRemoved,
                &CancelableTaskManagerTest::TryAbortAll(this as *mut CancelableTaskManagerTest),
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
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        223,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        CancelableTaskManagerTest::CancelAndWait(this as *mut CancelableTaskManagerTest);
    }
}

pub static CancelableTaskManagerTest_EmptyTryAbortAll_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CancelableTaskManagerTest_EmptyTryAbortAll_Test_test_info_() {
    *CancelableTaskManagerTest_EmptyTryAbortAll_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_85da_d85da);
        string::ctor_0(t_1.p(), c"CancelableTaskManagerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EmptyTryAbortAll".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_CancelableTaskManagerTest(),
            SuiteApiResolver::<CancelableTaskManagerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                222,
            ),
            SuiteApiResolver::<CancelableTaskManagerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                222,
            ),
            __Cr_unique_ptr_85da_d85da::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CancelableTaskManagerTest_EmptyTryAbortAll_Test>>(
                    TestFactoryImpl::<CancelableTaskManagerTest_EmptyTryAbortAll_Test>::internal_new_afe39(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CancelableTaskManagerTest_EmptyTryAbortAll_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CancelableTaskManagerTest::dtor(this as *mut CancelableTaskManagerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTest_ThreadedMultipleTasksNotRunTryAbortAll_Test {
    pub base: CancelableTaskManagerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTest_ThreadedMultipleTasksNotRunTryAbortAll_Test_vtable {
    pub destroy: unsafe fn(*mut CancelableTaskManagerTest_ThreadedMultipleTasksNotRunTryAbortAll_Test),
    pub delete: unsafe fn(*mut CancelableTaskManagerTest_ThreadedMultipleTasksNotRunTryAbortAll_Test),
    pub SetUp: unsafe fn(*mut CancelableTaskManagerTest_ThreadedMultipleTasksNotRunTryAbortAll_Test),
    pub TearDown: unsafe fn(*mut CancelableTaskManagerTest_ThreadedMultipleTasksNotRunTryAbortAll_Test),
    pub TestBody: unsafe fn(*mut CancelableTaskManagerTest_ThreadedMultipleTasksNotRunTryAbortAll_Test),
    pub Setup: unsafe fn(
        *mut CancelableTaskManagerTest_ThreadedMultipleTasksNotRunTryAbortAll_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CancelableTaskManagerTest_ThreadedMultipleTasksNotRunTryAbortAll_Test_VTABLE: rt::Const<(
    rt::VTable<CancelableTaskManagerTest_ThreadedMultipleTasksNotRunTryAbortAll_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CancelableTaskManagerTest_ThreadedMultipleTasksNotRunTryAbortAll_Test_vtable {
        destroy: CancelableTaskManagerTest_ThreadedMultipleTasksNotRunTryAbortAll_Test::dtor,
        delete: |p0| unsafe {
            CancelableTaskManagerTest_ThreadedMultipleTasksNotRunTryAbortAll_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CancelableTaskManagerTest_ThreadedMultipleTasksNotRunTryAbortAll_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CancelableTaskManagerTest_ThreadedMultipleTasksNotRunTryAbortAll_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CancelableTaskManagerTest::ctor(this as *mut CancelableTaskManagerTest);
        (*this).base.base.vptr =
            &raw const CancelableTaskManagerTest_ThreadedMultipleTasksNotRunTryAbortAll_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut result1 = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        let mut result2 = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        rt::local!(runner1, ThreadedRunner);
        ThreadedRunner::ctor(
            runner1,
            CancelableTaskManagerTest::NewTask(
                this as *mut CancelableTaskManagerTest,
                &raw mut result1,
                TestTask::kCheckNotRun,
            ),
        );
        let _runner1 = rt::guard(runner1);
        rt::local!(runner2, ThreadedRunner);
        ThreadedRunner::ctor(
            runner2,
            CancelableTaskManagerTest::NewTask(
                this as *mut CancelableTaskManagerTest,
                &raw mut result2,
                TestTask::kCheckNotRun,
            ),
        );
        let _runner2 = rt::guard(runner2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b08af(
                &raw mut gtest_ar,
                c"TryAbortResult::kTaskAborted".as_ptr(),
                c"TryAbortAll()".as_ptr(),
                &try_abort_result::kTaskAborted,
                &CancelableTaskManagerTest::TryAbortAll(this as *mut CancelableTaskManagerTest),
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
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        232,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // Tasks are canceled, hence the runner will bail out and not update result.
        rt::check!(Thread::Start(runner1 as *mut Thread), V8_Fatal, c"runner1.Start()");
        rt::check!(Thread::Start(runner2 as *mut Thread), V8_Fatal, c"runner2.Start()");
        Thread::Join(runner1 as *mut Thread);
        Thread::Join(runner2 as *mut Thread);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_atomic_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"result1".as_ptr(),
                &0,
                &raw const result1,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        238,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_atomic_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"result2".as_ptr(),
                &0,
                &raw const result2,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        239,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        CancelableTaskManagerTest::CancelAndWait(this as *mut CancelableTaskManagerTest);
    }
}

pub static CancelableTaskManagerTest_ThreadedMultipleTasksNotRunTryAbortAll_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CancelableTaskManagerTest_ThreadedMultipleTasksNotRunTryAbortAll_Test_test_info_() {
    *CancelableTaskManagerTest_ThreadedMultipleTasksNotRunTryAbortAll_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6efe_06efe);
        string::ctor_0(t_1.p(), c"CancelableTaskManagerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ThreadedMultipleTasksNotRunTryAbortAll".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_CancelableTaskManagerTest(),
            SuiteApiResolver::<CancelableTaskManagerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                227,
            ),
            SuiteApiResolver::<CancelableTaskManagerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                227,
            ),
            __Cr_unique_ptr_6efe_06efe::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CancelableTaskManagerTest_ThreadedMultipleTasksNotRunTryAbortAll_Test>,
                >(TestFactoryImpl::<
                    CancelableTaskManagerTest_ThreadedMultipleTasksNotRunTryAbortAll_Test,
                >::internal_new_10e0b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CancelableTaskManagerTest_ThreadedMultipleTasksNotRunTryAbortAll_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CancelableTaskManagerTest::dtor(this as *mut CancelableTaskManagerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTest_ThreadedMultipleTasksStartedTryAbortAll_Test {
    pub base: CancelableTaskManagerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManagerTest_ThreadedMultipleTasksStartedTryAbortAll_Test_vtable {
    pub destroy: unsafe fn(*mut CancelableTaskManagerTest_ThreadedMultipleTasksStartedTryAbortAll_Test),
    pub delete: unsafe fn(*mut CancelableTaskManagerTest_ThreadedMultipleTasksStartedTryAbortAll_Test),
    pub SetUp: unsafe fn(*mut CancelableTaskManagerTest_ThreadedMultipleTasksStartedTryAbortAll_Test),
    pub TearDown: unsafe fn(*mut CancelableTaskManagerTest_ThreadedMultipleTasksStartedTryAbortAll_Test),
    pub TestBody: unsafe fn(*mut CancelableTaskManagerTest_ThreadedMultipleTasksStartedTryAbortAll_Test),
    pub Setup: unsafe fn(
        *mut CancelableTaskManagerTest_ThreadedMultipleTasksStartedTryAbortAll_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CancelableTaskManagerTest_ThreadedMultipleTasksStartedTryAbortAll_Test_VTABLE: rt::Const<(
    rt::VTable<CancelableTaskManagerTest_ThreadedMultipleTasksStartedTryAbortAll_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CancelableTaskManagerTest_ThreadedMultipleTasksStartedTryAbortAll_Test_vtable {
        destroy: CancelableTaskManagerTest_ThreadedMultipleTasksStartedTryAbortAll_Test::dtor,
        delete: |p0| unsafe {
            CancelableTaskManagerTest_ThreadedMultipleTasksStartedTryAbortAll_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CancelableTaskManagerTest_ThreadedMultipleTasksStartedTryAbortAll_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CancelableTaskManagerTest_ThreadedMultipleTasksStartedTryAbortAll_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CancelableTaskManagerTest::ctor(this as *mut CancelableTaskManagerTest);
        (*this).base.base.vptr =
            &raw const CancelableTaskManagerTest_ThreadedMultipleTasksStartedTryAbortAll_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut result1 = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        let mut result2 = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        rt::local!(runner1, ThreadedRunner);
        ThreadedRunner::ctor(
            runner1,
            CancelableTaskManagerTest::NewTask(
                this as *mut CancelableTaskManagerTest,
                &raw mut result1,
                TestTask::kWaitTillCancelTriggered,
            ),
        );
        let _runner1 = rt::guard(runner1);
        rt::local!(runner2, ThreadedRunner);
        ThreadedRunner::ctor(
            runner2,
            CancelableTaskManagerTest::NewTask(
                this as *mut CancelableTaskManagerTest,
                &raw mut result2,
                TestTask::kWaitTillCancelTriggered,
            ),
        );
        let _runner2 = rt::guard(runner2);
        rt::check!(Thread::Start(runner1 as *mut Thread), V8_Fatal, c"runner1.Start()");
        // Busy wait on result to make sure task1 is done.
        while __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const result1.base.base,
            memory_order_seq_cst,
        ) == 0
        {}
        // If the task saw that we triggered the cancel and finished *before* the
        // actual cancel happened, we get {kTaskAborted}. Otherwise, we get
        // {kTaskRunning}.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<VariadicMatcher_AnyOfMatcherImpl_3442>::call_TryAbortResult(
                &raw mut gtest_ar,
                &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<VariadicMatcher_AnyOfMatcherImpl_3442>(
                    AnyOf_04bc(
                        Eq::<TryAbortResult>(try_abort_result::kTaskAborted),
                        Eq::<TryAbortResult>(try_abort_result::kTaskRunning),
                    ),
                ),
                c"TryAbortAll()".as_ptr(),
                &CancelableTaskManagerTest::TryAbortAll(this as *mut CancelableTaskManagerTest),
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
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        257,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        rt::check!(Thread::Start(runner2 as *mut Thread), V8_Fatal, c"runner2.Start()");
        Thread::Join(runner1 as *mut Thread);
        Thread::Join(runner2 as *mut Thread);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_atomic_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"result1".as_ptr(),
                &1,
                &raw const result1,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        261,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_atomic_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"result2".as_ptr(),
                &0,
                &raw const result2,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                        262,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        CancelableTaskManagerTest::CancelAndWait(this as *mut CancelableTaskManagerTest);
    }
}

pub static CancelableTaskManagerTest_ThreadedMultipleTasksStartedTryAbortAll_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CancelableTaskManagerTest_ThreadedMultipleTasksStartedTryAbortAll_Test_test_info_() {
    *CancelableTaskManagerTest_ThreadedMultipleTasksStartedTryAbortAll_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a975_4a975);
        string::ctor_0(t_1.p(), c"CancelableTaskManagerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ThreadedMultipleTasksStartedTryAbortAll".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_CancelableTaskManagerTest(),
            SuiteApiResolver::<CancelableTaskManagerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                243,
            ),
            SuiteApiResolver::<CancelableTaskManagerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/tasks/cancelable-tasks-unittest.cc".as_ptr(),
                243,
            ),
            __Cr_unique_ptr_a975_4a975::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CancelableTaskManagerTest_ThreadedMultipleTasksStartedTryAbortAll_Test>,
                >(TestFactoryImpl::<
                    CancelableTaskManagerTest_ThreadedMultipleTasksStartedTryAbortAll_Test,
                >::internal_new_6b9ab());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CancelableTaskManagerTest_ThreadedMultipleTasksStartedTryAbortAll_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CancelableTaskManagerTest::dtor(this as *mut CancelableTaskManagerTest); }
}
