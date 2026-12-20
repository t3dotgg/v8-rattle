// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc

use crate::lib::memory::{
    UniquePtrOptimizingCompileDispatcherTestConstructTest,
    UniquePtrOptimizingCompileDispatcherTestNonBlockingFlushTest, UniquePtrTurbofanCompilationJob, allocator,
    make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::base::atomic_utils::{AtomicValue, AtomicValueCastHelper};
use crate::src::base::logging::unreachable;
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::codegen::compiler::{
    ClearExceptionFlag, CompilationJobState, CompilationJobStatus, Compiler, TurbofanCompilationJob,
};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::BlockingBehavior;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::{
    OptimizingCompileDispatcher, OptimizingCompileTaskExecutor,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo};
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_native_context;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixinTestWithContext, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockingCompilationJob {
    pub base: TurbofanCompilationJob,
    pub shared: Handle<SharedFunctionInfo>,
    pub zone: Zone,
    pub info: OptimizedCompilationInfo,
    pub blocking: AtomicValue<bool>,
    pub semaphore: Semaphore,
}

impl BlockingCompilationJob {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, function: Handle<JSFunction>) {
        *(this as *mut *const rt::Table) = &raw const BLOCKING_COMPILATION_JOB_VTABLE.0.0.slots as *const rt::Table;
        TurbofanCompilationJob::construct(
            this as *mut TurbofanCompilationJob,
            isolate,
            &raw mut (*this).info,
            CompilationJobState::ReadyToExecute,
        );
        *(this as *mut *const rt::Table) = &raw const BLOCKING_COMPILATION_JOB_VTABLE.0.0.slots as *const rt::Table;
        (*this).shared =
            Handle::<SharedFunctionInfo>::with_object(JSFunction::shared(function.arrow().arrow()), isolate);
        Zone::construct(&raw mut (*this).zone, Isolate::allocator(isolate), c"BlockingCompilationJob".as_ptr());
        OptimizedCompilationInfo::construct_with_zone(
            &raw mut (*this).info,
            &raw mut (*this).zone,
            isolate,
            (*this).shared,
            function,
            CodeKind::TURBOFAN_JS,
        );
        (*this).blocking = AtomicValue::<bool>::new::<AtomicValueCastHelper<bool>>(false);
        Semaphore::construct(&raw mut (*this).semaphore, 0);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const BLOCKING_COMPILATION_JOB_VTABLE.0.0.slots as *const rt::Table;
        Semaphore::destroy(&raw mut (*this).semaphore);
        OptimizedCompilationInfo::destroy(&raw mut (*this).info);
        Zone::destroy(&raw mut (*this).zone);
        TurbofanCompilationJob::destroy(this as *mut TurbofanCompilationJob);
    }

    #[inline]
    pub unsafe fn is_blocking(this: *const Self) -> bool { AtomicValue::<bool>::value_2(&raw const (*this).blocking) }

    #[inline]
    pub unsafe fn signal(this: *mut Self) { Semaphore::signal(&raw mut (*this).semaphore); }

    /// OptimiziedCompilationJob implementation.
    #[inline]
    pub unsafe fn prepare_job_impl(this: *mut Self, isolate: *mut Isolate) -> CompilationJobStatus { unreachable!() }

    #[inline]
    pub unsafe fn execute_job_impl(
        this: *mut Self,
        stats: *mut RuntimeCallStats,
        local_isolate: *mut LocalIsolate,
    ) -> CompilationJobStatus {
        AtomicValue::<bool>::set_value::<AtomicValueCastHelper<bool>>(&raw mut (*this).blocking, true);
        Semaphore::wait(&raw mut (*this).semaphore);
        AtomicValue::<bool>::set_value::<AtomicValueCastHelper<bool>>(&raw mut (*this).blocking, false);
        CompilationJobStatus::SUCCEEDED
    }

    #[inline]
    pub unsafe fn finalize_job_impl(this: *mut Self, isolate: *mut Isolate) -> CompilationJobStatus {
        CompilationJobStatus::SUCCEEDED
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockingCompilationJobVtable {
    pub destroy: unsafe fn(*mut BlockingCompilationJob),
    pub delete: unsafe fn(*mut BlockingCompilationJob),
    pub prepare_job_impl: unsafe fn(*mut BlockingCompilationJob, *mut Isolate) -> u32,
    pub execute_job_impl: unsafe fn(*mut BlockingCompilationJob, *mut RuntimeCallStats, *mut LocalIsolate) -> u32,
    pub finalize_job_impl: unsafe fn(*mut BlockingCompilationJob, *mut Isolate) -> u32,
    pub finalize_order: unsafe fn(*const BlockingCompilationJob) -> i32,
}

pub static BLOCKING_COMPILATION_JOB_VTABLE: rt::Const<(rt::VTable<BlockingCompilationJobVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BlockingCompilationJobVtable {
            destroy: BlockingCompilationJob::destroy,
            delete: |p0| unsafe {
                BlockingCompilationJob::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            prepare_job_impl: |p0, p1| unsafe { BlockingCompilationJob::prepare_job_impl(p0, p1) as u32 },
            execute_job_impl: |p0, p1, p2| unsafe { BlockingCompilationJob::execute_job_impl(p0, p1, p2) as u32 },
            finalize_job_impl: |p0, p1| unsafe { BlockingCompilationJob::finalize_job_impl(p0, p1) as u32 },
            finalize_order: |p0| unsafe { TurbofanCompilationJob::finalize_order(p0 as *const TurbofanCompilationJob) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizingCompileDispatcherTestConstructTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OptimizingCompileDispatcherTestConstructTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(task_executor = OptimizingCompileTaskExecutor::construct());
        rt::object!(dispatcher = OptimizingCompileDispatcher::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), task_executor));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(OptimizingCompileDispatcher::enabled()),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc"
                                    .as_ptr(),
                            __size: 82,
                            _of: std::marker::PhantomData,
                        },
                        73,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"OptimizingCompileDispatcher::Enabled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(OptimizingCompileDispatcher::is_queue_available(
                        dispatcher
                    )),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc"
                                    .as_ptr(),
                            __size: 82,
                            _of: std::marker::PhantomData,
                        },
                        74,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsQueueAvailable()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOptimizingCompileDispatcherTestConstructTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"OptimizingCompileDispatcherTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"Construct".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc".as_ptr(),
                70,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc".as_ptr(),
                70,
            ),
            UniquePtrOptimizingCompileDispatcherTestConstructTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OptimizingCompileDispatcherTestConstructTest>>(TestFactoryImplVtable::<OptimizingCompileDispatcherTestConstructTest>::new_optimizing_compile_dispatcher_test_construct_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OptimizingCompileDispatcherTestConstructTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const OPTIMIZING_COMPILE_DISPATCHER_TEST_CONSTRUCT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizingCompileDispatcherTestConstructTestVtable {
    pub destroy: unsafe fn(*mut OptimizingCompileDispatcherTestConstructTest),
    pub delete: unsafe fn(*mut OptimizingCompileDispatcherTestConstructTest),
    pub set_up: unsafe fn(*mut OptimizingCompileDispatcherTestConstructTest),
    pub tear_down: unsafe fn(*mut OptimizingCompileDispatcherTestConstructTest),
    pub test_body: unsafe fn(*mut OptimizingCompileDispatcherTestConstructTest),
    pub setup: unsafe fn(*mut OptimizingCompileDispatcherTestConstructTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OPTIMIZING_COMPILE_DISPATCHER_TEST_CONSTRUCT_TEST_VTABLE: rt::Const<(
    rt::VTable<OptimizingCompileDispatcherTestConstructTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OptimizingCompileDispatcherTestConstructTestVtable {
        destroy: OptimizingCompileDispatcherTestConstructTest::destroy,
        delete: |p0| unsafe {
            OptimizingCompileDispatcherTestConstructTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OptimizingCompileDispatcherTestConstructTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizingCompileDispatcherTestNonBlockingFlushTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OptimizingCompileDispatcherTestNonBlockingFlushTest {
    pub unsafe fn test_body(this: *mut Self) {
        let fun = WithInternalIsolateMixinTestWithContext::run_js_js_function_str(
            this as *mut WithInternalIsolateMixinTestWithContext,
            c"function f() { function g() {}; return g;}; f();".as_ptr(),
        );
        let mut is_compiled_scope = IsCompiledScope::new();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ =
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Compiler::compile(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            DirectHandle::<JSFunction>::from_handle(fun),
                            ClearExceptionFlag::CLEAR_EXCEPTION,
                            &raw mut is_compiled_scope
                        )),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc"
                                    .as_ptr(),
                            __size: 82,
                            _of: std::marker::PhantomData,
                        },
                        82,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Compiler::Compile(i_isolate(), fun, Compiler::CLEAR_EXCEPTION, &is_compiled_scope)"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        rt::object!(task_executor = OptimizingCompileTaskExecutor::construct());
        OptimizingCompileTaskExecutor::ensure_started(task_executor);
        rt::object!(dispatcher = OptimizingCompileDispatcher::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), task_executor));
        let job = rt::operator_new(size_of::<BlockingCompilationJob>()) as *mut BlockingCompilationJob;
        BlockingCompilationJob::construct(job, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), fun);
        let original = Isolate::set_optimizing_compile_dispatcher_for_testing(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), dispatcher);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(OptimizingCompileDispatcher::enabled()),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc"
                                    .as_ptr(),
                            __size: 82,
                            _of: std::marker::PhantomData,
                        },
                        90,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"OptimizingCompileDispatcher::Enabled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(OptimizingCompileDispatcher::is_queue_available(
                        dispatcher
                    )),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc"
                                    .as_ptr(),
                            __size: 82,
                            _of: std::marker::PhantomData,
                        },
                        91,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsQueueAvailable()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        rt::scoped!(
            UniquePtrTurbofanCompilationJob,
            compilation_job = UniquePtrTurbofanCompilationJob::with_p(job as *mut TurbofanCompilationJob)
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        OptimizingCompileDispatcher::try_queue_for_optimization(dispatcher, &raw mut compilation_job)
                    ),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc"
                                    .as_ptr(),
                            __size: 82,
                            _of: std::marker::PhantomData,
                        },
                        93,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.TryQueueForOptimization(compilation_job)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        // Busy-wait for the job to run on a background thread.
        while !BlockingCompilationJob::is_blocking(job) {}
        // Should not block.
        OptimizingCompileDispatcher::flush(dispatcher, BlockingBehavior::DontBlock);
        // Unblock the job & finish.
        BlockingCompilationJob::signal(job);
        OptimizingCompileDispatcher::start_tear_down(dispatcher);
        OptimizingCompileDispatcher::finish_tear_down(dispatcher);
        OptimizingCompileTaskExecutor::stop(task_executor);
        Isolate::set_optimizing_compile_dispatcher_for_testing(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), original);
    }
}

pub static OPTIMIZING_COMPILE_DISPATCHER_TEST_NON_BLOCKING_FLUSH_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_optimizing_compile_dispatcher_test_non_blocking_flush_test_test_info() {
    *OPTIMIZING_COMPILE_DISPATCHER_TEST_NON_BLOCKING_FLUSH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOptimizingCompileDispatcherTestNonBlockingFlushTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"OptimizingCompileDispatcherTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"NonBlockingFlush".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc".as_ptr(),
                77,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc".as_ptr(),
                77,
            ),
            UniquePtrOptimizingCompileDispatcherTestNonBlockingFlushTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OptimizingCompileDispatcherTestNonBlockingFlushTest>>(TestFactoryImplVtable::<OptimizingCompileDispatcherTestNonBlockingFlushTest>::new_optimizing_compile_dispatcher_test_non_blocking_flush_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OptimizingCompileDispatcherTestNonBlockingFlushTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const OPTIMIZING_COMPILE_DISPATCHER_TEST_NON_BLOCKING_FLUSH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizingCompileDispatcherTestNonBlockingFlushTestVtable {
    pub destroy: unsafe fn(*mut OptimizingCompileDispatcherTestNonBlockingFlushTest),
    pub delete: unsafe fn(*mut OptimizingCompileDispatcherTestNonBlockingFlushTest),
    pub set_up: unsafe fn(*mut OptimizingCompileDispatcherTestNonBlockingFlushTest),
    pub tear_down: unsafe fn(*mut OptimizingCompileDispatcherTestNonBlockingFlushTest),
    pub test_body: unsafe fn(*mut OptimizingCompileDispatcherTestNonBlockingFlushTest),
    pub setup:
        unsafe fn(*mut OptimizingCompileDispatcherTestNonBlockingFlushTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OPTIMIZING_COMPILE_DISPATCHER_TEST_NON_BLOCKING_FLUSH_TEST_VTABLE: rt::Const<(
    rt::VTable<OptimizingCompileDispatcherTestNonBlockingFlushTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OptimizingCompileDispatcherTestNonBlockingFlushTestVtable {
        destroy: OptimizingCompileDispatcherTestNonBlockingFlushTest::destroy,
        delete: |p0| unsafe {
            OptimizingCompileDispatcherTestNonBlockingFlushTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OptimizingCompileDispatcherTestNonBlockingFlushTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
