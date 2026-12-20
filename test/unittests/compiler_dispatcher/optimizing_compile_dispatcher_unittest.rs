// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_0b52, unique_ptr_4964, unique_ptr_TurbofanCompilationJob,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::atomic_utils::AtomicValue;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::codegen::compiler::{
    CompilationJob, CompilationJob_Status, Compiler, TurbofanCompilationJob, compilation_job_state,
};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::blocking_behavior;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::{
    OptimizingCompileDispatcher, OptimizingCompileTaskExecutor,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo};
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithNativeContext;
use crate::test_::unittests::test_utils::{
    TestWithIsolate, WithContextMixin, WithDefaultPlatformMixin, WithInternalIsolateMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithNativeContext, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockingCompilationJob {
    pub base: TurbofanCompilationJob,
    pub shared_: Handle<SharedFunctionInfo>,
    pub zone_: Zone,
    pub info_: OptimizedCompilationInfo,
    pub blocking_: AtomicValue<bool>,
    pub semaphore_: Semaphore,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockingCompilationJob_vtable {
    pub destroy: unsafe fn(*mut BlockingCompilationJob),
    pub delete: unsafe fn(*mut BlockingCompilationJob),
    pub PrepareJobImpl: unsafe fn(*mut BlockingCompilationJob, *mut Isolate) -> CompilationJob_Status,
    pub ExecuteJobImpl:
        unsafe fn(*mut BlockingCompilationJob, *mut RuntimeCallStats, *mut LocalIsolate) -> CompilationJob_Status,
    pub FinalizeJobImpl: unsafe fn(*mut BlockingCompilationJob, *mut Isolate) -> CompilationJob_Status,
    pub FinalizeOrder: unsafe fn(*const BlockingCompilationJob) -> i32,
}

pub static BlockingCompilationJob_VTABLE: rt::Const<(rt::VTable<BlockingCompilationJob_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BlockingCompilationJob_vtable {
            destroy: BlockingCompilationJob::dtor,
            delete: |p0| unsafe {
                BlockingCompilationJob::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            PrepareJobImpl: BlockingCompilationJob::PrepareJobImpl,
            ExecuteJobImpl: BlockingCompilationJob::ExecuteJobImpl,
            FinalizeJobImpl: BlockingCompilationJob::FinalizeJobImpl,
            FinalizeOrder: |p0| unsafe { TurbofanCompilationJob::FinalizeOrder(p0 as *const TurbofanCompilationJob) },
        },
    },));

impl BlockingCompilationJob {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, function: Handle<JSFunction>) {
        *(this as *mut *const rt::Table) = &raw const BlockingCompilationJob_VTABLE.0.0.slots as *const rt::Table;
        TurbofanCompilationJob::ctor(
            this as *mut TurbofanCompilationJob,
            isolate,
            &raw mut (*this).info_,
            compilation_job_state::kReadyToExecute,
        );
        *(this as *mut *const rt::Table) = &raw const BlockingCompilationJob_VTABLE.0.0.slots as *const rt::Table;
        (*this).shared_ = Handle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_8d6f3(
            JSFunction::shared(function.internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        Zone::ctor(&raw mut (*this).zone_, Isolate::allocator(isolate), c"BlockingCompilationJob".as_ptr());
        OptimizedCompilationInfo::internal_ctor_Zone_ptr_Isolate_ptr_Handle_SharedFunctionInfo__ac288(
            &raw mut (*this).info_,
            &raw mut (*this).zone_,
            isolate,
            (*this).shared_,
            function,
            code_kind::TURBOFAN_JS,
        );
        (*this).blocking_ = AtomicValue::<bool>::new_bool(false);
        Semaphore::ctor(&raw mut (*this).semaphore_, 0);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const BlockingCompilationJob_VTABLE.0.0.slots as *const rt::Table;
        Semaphore::dtor(&raw mut (*this).semaphore_);
        OptimizedCompilationInfo::dtor(&raw mut (*this).info_);
        Zone::dtor(&raw mut (*this).zone_);
        TurbofanCompilationJob::dtor(this as *mut TurbofanCompilationJob);
    }

    #[inline]
    pub unsafe fn IsBlocking(this: *const Self) -> bool {
        AtomicValue::<bool>::base_Value_const_7b11a(&raw const (*this).blocking_)
    }

    #[inline]
    pub unsafe fn Signal(this: *mut Self) { Semaphore::Signal(&raw mut (*this).semaphore_); }

    /// OptimiziedCompilationJob implementation.
    #[inline]
    pub unsafe fn PrepareJobImpl(this: *mut Self, isolate: *mut Isolate) -> CompilationJob_Status {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn ExecuteJobImpl(
        this: *mut Self,
        stats: *mut RuntimeCallStats,
        local_isolate: *mut LocalIsolate,
    ) -> CompilationJob_Status {
        AtomicValue::<bool>::SetValue_bool(&raw mut (*this).blocking_, true);
        Semaphore::Wait(&raw mut (*this).semaphore_);
        AtomicValue::<bool>::SetValue_bool(&raw mut (*this).blocking_, false);
        CompilationJob::SUCCEEDED
    }

    #[inline]
    pub unsafe fn FinalizeJobImpl(this: *mut Self, isolate: *mut Isolate) -> CompilationJob_Status {
        CompilationJob::SUCCEEDED
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizingCompileDispatcherTest_Construct_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizingCompileDispatcherTest_Construct_Test_vtable {
    pub destroy: unsafe fn(*mut OptimizingCompileDispatcherTest_Construct_Test),
    pub delete: unsafe fn(*mut OptimizingCompileDispatcherTest_Construct_Test),
    pub SetUp: unsafe fn(*mut OptimizingCompileDispatcherTest_Construct_Test),
    pub TearDown: unsafe fn(*mut OptimizingCompileDispatcherTest_Construct_Test),
    pub TestBody: unsafe fn(*mut OptimizingCompileDispatcherTest_Construct_Test),
    pub Setup:
        unsafe fn(*mut OptimizingCompileDispatcherTest_Construct_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OptimizingCompileDispatcherTest_Construct_Test_VTABLE: rt::Const<(
    rt::VTable<OptimizingCompileDispatcherTest_Construct_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OptimizingCompileDispatcherTest_Construct_Test_vtable {
        destroy: OptimizingCompileDispatcherTest_Construct_Test::dtor,
        delete: |p0| unsafe {
            OptimizingCompileDispatcherTest_Construct_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OptimizingCompileDispatcherTest_Construct_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OptimizingCompileDispatcherTest_Construct_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OptimizingCompileDispatcherTest_Construct_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(task_executor, OptimizingCompileTaskExecutor);
        OptimizingCompileTaskExecutor::ctor(task_executor);
        let _task_executor = rt::guard(task_executor);
        rt::local!(dispatcher, OptimizingCompileDispatcher);
        OptimizingCompileDispatcher::ctor(
            dispatcher,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            task_executor,
        );
        let _dispatcher = rt::guard(dispatcher);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(OptimizingCompileDispatcher::Enabled()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_:
                                c"../../test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc"
                                    .as_ptr(),
                            __size_: 82,
                            _of: std::marker::PhantomData,
                        },
                        73,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"OptimizingCompileDispatcher::Enabled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(OptimizingCompileDispatcher::IsQueueAvailable(
                    dispatcher,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_:
                                c"../../test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc"
                                    .as_ptr(),
                            __size_: 82,
                            _of: std::marker::PhantomData,
                        },
                        74,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsQueueAvailable()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
    }
}

pub static OptimizingCompileDispatcherTest_Construct_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OptimizingCompileDispatcherTest_Construct_Test_test_info_() {
    *OptimizingCompileDispatcherTest_Construct_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4964);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OptimizingCompileDispatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Construct".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    70,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc".as_ptr(),
                70,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc".as_ptr(),
                70,
            ),
            unique_ptr_4964::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<OptimizingCompileDispatcherTest_Construct_Test>>(
                    TestFactoryImpl::<OptimizingCompileDispatcherTest_Construct_Test>::internal_new_616ae(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OptimizingCompileDispatcherTest_Construct_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizingCompileDispatcherTest_NonBlockingFlush_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizingCompileDispatcherTest_NonBlockingFlush_Test_vtable {
    pub destroy: unsafe fn(*mut OptimizingCompileDispatcherTest_NonBlockingFlush_Test),
    pub delete: unsafe fn(*mut OptimizingCompileDispatcherTest_NonBlockingFlush_Test),
    pub SetUp: unsafe fn(*mut OptimizingCompileDispatcherTest_NonBlockingFlush_Test),
    pub TearDown: unsafe fn(*mut OptimizingCompileDispatcherTest_NonBlockingFlush_Test),
    pub TestBody: unsafe fn(*mut OptimizingCompileDispatcherTest_NonBlockingFlush_Test),
    pub Setup: unsafe fn(
        *mut OptimizingCompileDispatcherTest_NonBlockingFlush_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OptimizingCompileDispatcherTest_NonBlockingFlush_Test_VTABLE: rt::Const<(
    rt::VTable<OptimizingCompileDispatcherTest_NonBlockingFlush_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OptimizingCompileDispatcherTest_NonBlockingFlush_Test_vtable {
        destroy: OptimizingCompileDispatcherTest_NonBlockingFlush_Test::dtor,
        delete: |p0| unsafe {
            OptimizingCompileDispatcherTest_NonBlockingFlush_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OptimizingCompileDispatcherTest_NonBlockingFlush_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OptimizingCompileDispatcherTest_NonBlockingFlush_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OptimizingCompileDispatcherTest_NonBlockingFlush_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let fun = WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::RunJS::<
            JSFunction,
            WithDefaultPlatformMixin<Test>,
            0,
        >(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            c"function f() { function g() {}; return g;}; f();".as_ptr(),
        );
        let mut is_compiled_scope = IsCompiledScope::new();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Compiler::Compile(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    DirectHandle::<JSFunction>::internal_new_T_674_f08ef(fun),
                    Compiler::CLEAR_EXCEPTION,
                    &raw mut is_compiled_scope,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_:
                                c"../../test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc"
                                    .as_ptr(),
                            __size_: 82,
                            _of: std::marker::PhantomData,
                        },
                        82,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Compiler::Compile(i_isolate(), fun, Compiler::CLEAR_EXCEPTION, &is_compiled_scope)"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        rt::local!(task_executor, OptimizingCompileTaskExecutor);
        OptimizingCompileTaskExecutor::ctor(task_executor);
        let _task_executor = rt::guard(task_executor);
        OptimizingCompileTaskExecutor::EnsureStarted(task_executor);
        rt::local!(dispatcher, OptimizingCompileDispatcher);
        OptimizingCompileDispatcher::ctor(
            dispatcher,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            task_executor,
        );
        let _dispatcher = rt::guard(dispatcher);
        let job = rt::operator_new(size_of::<BlockingCompilationJob>()) as *mut BlockingCompilationJob;
        BlockingCompilationJob::ctor(job, TestWithIsolate::i_isolate(this as *const TestWithIsolate), fun);
        let original = Isolate::SetOptimizingCompileDispatcherForTesting(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            dispatcher,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(OptimizingCompileDispatcher::Enabled()),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_9, basic_string<i8>);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_8.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_:
                                c"../../test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc"
                                    .as_ptr(),
                            __size_: 82,
                            _of: std::marker::PhantomData,
                        },
                        90,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_9.p(),
                                &raw const gtest_are_.assertion_result,
                                c"OptimizingCompileDispatcher::Enabled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_9.live()
                        }),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(OptimizingCompileDispatcher::IsQueueAvailable(
                    dispatcher,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_:
                                c"../../test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc"
                                    .as_ptr(),
                            __size_: 82,
                            _of: std::marker::PhantomData,
                        },
                        91,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsQueueAvailable()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
                return;
            }
        }
        let mut compilation_job = unique_ptr_TurbofanCompilationJob::new_165(job as *mut TurbofanCompilationJob);
        let _compilation_job = rt::guard(&raw mut compilation_job);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(OptimizingCompileDispatcher::TryQueueForOptimization(
                    dispatcher,
                    &raw mut compilation_job,
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_:
                                c"../../test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc"
                                    .as_ptr(),
                            __size_: 82,
                            _of: std::marker::PhantomData,
                        },
                        93,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.TryQueueForOptimization(compilation_job)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
                return;
            }
        }
        // Busy-wait for the job to run on a background thread.
        while !BlockingCompilationJob::IsBlocking(job) {}
        // Should not block.
        OptimizingCompileDispatcher::Flush(dispatcher, blocking_behavior::kDontBlock);
        // Unblock the job & finish.
        BlockingCompilationJob::Signal(job);
        OptimizingCompileDispatcher::StartTearDown(dispatcher);
        OptimizingCompileDispatcher::FinishTearDown(dispatcher);
        OptimizingCompileTaskExecutor::Stop(task_executor);
        Isolate::SetOptimizingCompileDispatcherForTesting(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            original,
        );
    }
}

pub static OptimizingCompileDispatcherTest_NonBlockingFlush_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OptimizingCompileDispatcherTest_NonBlockingFlush_Test_test_info_() {
    *OptimizingCompileDispatcherTest_NonBlockingFlush_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0b52);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OptimizingCompileDispatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NonBlockingFlush".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    77,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc".as_ptr(),
                77,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc".as_ptr(),
                77,
            ),
            unique_ptr_0b52::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<OptimizingCompileDispatcherTest_NonBlockingFlush_Test>>(
                    TestFactoryImpl::<OptimizingCompileDispatcherTest_NonBlockingFlush_Test>::internal_new_bc826(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OptimizingCompileDispatcherTest_NonBlockingFlush_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}
