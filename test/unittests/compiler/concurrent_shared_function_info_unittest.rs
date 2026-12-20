// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/concurrent-shared-function-info-unittest.cc

use crate::include::v8_object;
use crate::include::v8_context::Context;
use crate::include::v8_function::Function;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrConcurrentSharedFunctionInfoTestTestConcurrentSharedFunctionInfoTest, UniquePtrTurbofanCompilationJob,
    allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::platform::platform::{PreventNonDefaultParameters, Stack, Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::codegen::compiler::{
    CompilationHandleScope, CompilationJobStatus, OptimizedCompilationJob, TurbofanCompilationJob,
};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::{ACQUIRE_LOAD, ThreadKind};
use crate::src::compiler::pipeline::Pipeline;
use crate::src::copies::base::logging::cmp_eq_impl_compilation_job_status;
use crate::src::debug::debug::{BreakPointKind, Debug};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::logging::runtime_call_stats::{RuntimeCallStats, ThreadType};
use crate::src::objects::casting::{cast, checked_cast};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::debug_objects::DebugInfo;
use crate::src::objects::heap_object::{is_bytecode_array, is_script_heap_object};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo};
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::utils::BytecodeOffset;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_native_context_and_zone;
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithInternalIsolateMixinTestWithContext,
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable, WithZoneMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SfiState {
    Compiled,
    DebugInfo,
    PreparedForDebugExecution,
}

pub unsafe fn expect_shared_function_info_state(
    isolate: *mut Isolate,
    sfi: Tagged<SharedFunctionInfo>,
    expected_state: SfiState,
) {
    let function_data =
        SharedFunctionInfo::get_trusted_data_2(sfi.arrow(), IsolateForSandbox::new::<Isolate>(isolate)).base;
    let script = SharedFunctionInfo::script_with_acquire_load_tag(sfi.arrow(), ACQUIRE_LOAD);
    match expected_state {
        SfiState::Compiled => {
            check!(
                is_bytecode_array(function_data)
                    || matches!(
                        Code::kind(
                            checked_cast::<TaggedObject, Tagged<Code>, Code, Object, (), (), (), (), (), (), false>(
                                function_data
                            )
                            .arrow()
                        ),
                        CodeKind::BASELINE
                    ),
                c"IsBytecodeArray(function_data) || CheckedCast<Code>(function_data)->kind() == CodeKind::BASELINE"
            );
            check!(is_script_heap_object(script), c"IsScript(script)");
        }
        SfiState::DebugInfo => {
            check!(
                is_bytecode_array(function_data)
                    || matches!(
                        Code::kind(
                            checked_cast::<TaggedObject, Tagged<Code>, Code, Object, (), (), (), (), (), (), false>(
                                function_data
                            )
                            .arrow()
                        ),
                        CodeKind::BASELINE
                    ),
                c"IsBytecodeArray(function_data) || CheckedCast<Code>(function_data)->kind() == CodeKind::BASELINE"
            );
            check!(is_script_heap_object(script), c"IsScript(script)");
            let debug_info = SharedFunctionInfo::get_debug_info(sfi.arrow(), isolate);
            check!(
                !DebugInfo::has_instrumented_bytecode_array(debug_info.arrow()),
                c"!debug_info->HasInstrumentedBytecodeArray()"
            );
        }
        SfiState::PreparedForDebugExecution => {
            check!(is_bytecode_array(function_data), c"IsBytecodeArray(function_data)");
            check!(is_script_heap_object(script), c"IsScript(script)");
            let debug_info = SharedFunctionInfo::get_debug_info(sfi.arrow(), isolate);
            check!(
                DebugInfo::has_instrumented_bytecode_array(debug_info.arrow()),
                c"debug_info->HasInstrumentedBytecodeArray()"
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompilationThread {
    pub base: Thread,
    pub isolate: *mut Isolate,
    pub sema_execute_start: *mut Semaphore,
    pub sema_execute_complete: *mut Semaphore,
    pub job: *mut OptimizedCompilationJob,
}

impl BackgroundCompilationThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        sema_execute_start: *mut Semaphore,
        sema_execute_complete: *mut Semaphore,
        job: *mut OptimizedCompilationJob,
    ) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"BackgroundCompilationThread".as_ptr(), 0));
        (*this).base.vptr = &raw const BACKGROUND_COMPILATION_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate = isolate;
        (*this).sema_execute_start = sema_execute_start;
        (*this).sema_execute_complete = sema_execute_complete;
        (*this).job = job;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        let mut stats = RuntimeCallStats::new(ThreadType::WorkerThread);
        rt::object!(
            local_isolate = LocalIsolate::construct(
                (*this).isolate,
                ThreadKind::Background,
                Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
            )
        );
        Semaphore::wait((*this).sema_execute_start);
        let status = OptimizedCompilationJob::execute_job((*this).job, &raw mut stats, local_isolate);
        let _cmp = cmp_eq_impl_compilation_job_status(status, CompilationJobStatus::SUCCEEDED);
        rt::check!(_cmp, v8_fatal, c"status == CompilationJob::SUCCEEDED");
        Semaphore::signal((*this).sema_execute_complete);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompilationThreadVtable {
    pub destroy: unsafe fn(*mut BackgroundCompilationThread),
    pub delete: unsafe fn(*mut BackgroundCompilationThread),
    pub run: unsafe fn(*mut BackgroundCompilationThread),
    pub notify_started_and_dispatch: unsafe fn(*mut BackgroundCompilationThread),
    pub dispatch: unsafe fn(*mut BackgroundCompilationThread),
}

impl rt::Destroy for BackgroundCompilationThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut BackgroundCompilationThread) { BackgroundCompilationThread::destroy(this) }
}

pub static BACKGROUND_COMPILATION_THREAD_VTABLE: rt::Const<(rt::VTable<BackgroundCompilationThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BackgroundCompilationThreadVtable {
            destroy: BackgroundCompilationThread::destroy,
            delete: |p0| unsafe {
                BackgroundCompilationThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: BackgroundCompilationThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSharedFunctionInfoTestTestConcurrentSharedFunctionInfoTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl ConcurrentSharedFunctionInfoTestTestConcurrentSharedFunctionInfoTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            allow_natives_syntax = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true)
        );
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let source_code: *const i8 = c"function f(x, y) { return x + y; }\nfunction test(x) { return f(f(1, x), f(x, 1)); }\n%PrepareFunctionForOptimization(f);\n%PrepareFunctionForOptimization(test);\ntest(3);\ntest(-9);\n".as_ptr();
        WithInternalIsolateMixinTestWithContext::run_js(
            this as *mut WithInternalIsolateMixinTestWithContext,
            source_code,
        );
        // Get function "test"
        let function_test =
            Local::<Function>::cast(MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(
                Local::<v8_object::Object>::arrow(&Context::global(Local::<Context>::arrow(
                    &WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::v8_context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                ))),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"test".as_ptr(),
                )),
            )));
        let test = cast::<Handle<JSReceiver>, Handle<JSFunction>, JSFunction, JSReceiver>(Utils::open_handle_function(
            Local::<Function>::deref(&raw const function_test),
        ));
        let test_sfi = Handle::<SharedFunctionInfo>::with_object(JSFunction::shared(test.arrow().arrow()), isolate);
        let mut compiled_scope_test = IsCompiledScope::with_shared(test_sfi.deref(), isolate);
        JSFunction::ensure_feedback_vector(
            isolate,
            DirectHandle::<JSFunction>::from_handle(test),
            &raw mut compiled_scope_test,
        );
        // Get function "f"
        let function_f = Local::<Function>::cast(MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(
            Local::<v8_object::Object>::arrow(&Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )))),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"f".as_ptr(),
            )),
        )));
        let f = cast::<Handle<JSReceiver>, Handle<JSFunction>, JSFunction, JSReceiver>(Utils::open_handle_function(
            Local::<Function>::deref(&raw const function_f),
        ));
        let f_sfi = Handle::<SharedFunctionInfo>::with_object(JSFunction::shared(f.arrow().arrow()), isolate);
        rt::object!(
            f_info = OptimizedCompilationInfo::construct_with_zone(
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                ),
                isolate,
                f_sfi,
                f,
                CodeKind::TURBOFAN_JS
            )
        );
        let f_code =
            DirectHandle::<Code>::from_handle(Pipeline::generate_code_for_testing(f_info, isolate).to_handle_checked());
        JSFunction::update_optimized_code(
            f.arrow().arrow(),
            isolate,
            f_code.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let mut compiled_scope_f = IsCompiledScope::with_shared(f_sfi.deref(), isolate);
        JSFunction::ensure_feedback_vector(
            isolate,
            DirectHandle::<JSFunction>::from_handle(f),
            &raw mut compiled_scope_f,
        );
        expect_shared_function_info_state(isolate, test_sfi.deref(), SfiState::Compiled);
        rt::scoped!(
            UniquePtrTurbofanCompilationJob,
            job = Pipeline::new_compilation_job(isolate, test, CodeKind::TURBOFAN_JS, true, BytecodeOffset::none())
        );
        // Prepare job.
        {
            rt::object!(
                compilation =
                    CompilationHandleScope::construct(isolate, TurbofanCompilationJob::compilation_info(job.arrow()))
            );
            OptimizedCompilationInfo::reopen_and_canonicalize_handles_in_new_scope(
                TurbofanCompilationJob::compilation_info(job.arrow()),
                isolate,
            );
            let status = OptimizedCompilationJob::prepare_job(job.arrow() as *mut OptimizedCompilationJob, isolate);
            let _cmp = cmp_eq_impl_compilation_job_status(status, CompilationJobStatus::SUCCEEDED);
            rt::check!(_cmp, v8_fatal, c"status == CompilationJob::SUCCEEDED");
        }
        // Start a background thread to execute the compilation job.
        rt::object!(sema_execute_start = Semaphore::construct(0));
        rt::object!(sema_execute_complete = Semaphore::construct(0));
        rt::object!(
            thread = BackgroundCompilationThread::construct(
                isolate,
                sema_execute_start,
                sema_execute_complete,
                job.get() as *mut OptimizedCompilationJob
            )
        );
        check!(Thread::start(thread as *mut Thread), c"thread.Start()");
        Semaphore::signal(sema_execute_start);
        // Background thread is running, now mess with test's SFI.
        expect_shared_function_info_state(isolate, test_sfi.deref(), SfiState::Compiled);
        // Compiled ==> DebugInfo
        Debug::get_or_create_debug_info(
            Isolate::debug(isolate),
            DirectHandle::<SharedFunctionInfo>::from_handle(test_sfi),
        );
        expect_shared_function_info_state(isolate, test_sfi.deref(), SfiState::DebugInfo);
        for _ in 0..100i32 {
            // DebugInfo ==> PreparedForDebugExecution
            let mut breakpoint_id: i32 = 0;
            check!(Debug::set_breakpoint_for_function(Isolate::debug(isolate), test_sfi, DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>)), &raw mut breakpoint_id, BreakPointKind::Regular), c"isolate->debug()->SetBreakpointForFunction( test_sfi, isolate->factory()->empty_string(), &breakpoint_id)");
            expect_shared_function_info_state(isolate, test_sfi.deref(), SfiState::PreparedForDebugExecution);
            // PreparedForDebugExecution ==> DebugInfo
            let debug_info = SharedFunctionInfo::get_debug_info(test_sfi.arrow().arrow(), isolate);
            DebugInfo::clear_break_info(debug_info.arrow(), isolate);
            expect_shared_function_info_state(isolate, test_sfi.deref(), SfiState::DebugInfo);
        }
        Semaphore::wait(sema_execute_complete);
        Thread::join(thread as *mut Thread);
        // Finalize job.
        // Cannot assert successful completion here since concurrent modifications
        // may have invalidated compilation dependencies (e.g. since the serialized
        // JSFunctionRef no longer matches the actual JSFunction state).
        let status = OptimizedCompilationJob::finalize_job(job.arrow() as *mut OptimizedCompilationJob, isolate);
        if matches!(status, CompilationJobStatus::SUCCEEDED) {
            check!(
                OptimizedCompilationInfo::has_bytecode_array(TurbofanCompilationJob::compilation_info(job.arrow())),
                c"job->compilation_info()->has_bytecode_array()"
            );
        } else {
            let _cmp = cmp_eq_impl_compilation_job_status(status, CompilationJobStatus::FAILED);
            rt::check!(_cmp, v8_fatal, c"status == CompilationJob::FAILED");
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentSharedFunctionInfoTestTestConcurrentSharedFunctionInfoTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"ConcurrentSharedFunctionInfoTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"TestConcurrentSharedFunctionInfo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/concurrent-shared-function-info-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    93,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/concurrent-shared-function-info-unittest.cc".as_ptr(),
                93,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/concurrent-shared-function-info-unittest.cc".as_ptr(),
                93,
            ),
            UniquePtrConcurrentSharedFunctionInfoTestTestConcurrentSharedFunctionInfoTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConcurrentSharedFunctionInfoTestTestConcurrentSharedFunctionInfoTest>>(TestFactoryImplVtable::<ConcurrentSharedFunctionInfoTestTestConcurrentSharedFunctionInfoTest>::new_concurrent_shared_function_info_test_test_concurrent_shared_function_info_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentSharedFunctionInfoTestTestConcurrentSharedFunctionInfoTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CONCURRENT_SHARED_FUNCTION_INFO_TEST_TEST_CONCURRENT_SHARED_FUNCTION_INFO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSharedFunctionInfoTestTestConcurrentSharedFunctionInfoTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentSharedFunctionInfoTestTestConcurrentSharedFunctionInfoTest),
    pub delete: unsafe fn(*mut ConcurrentSharedFunctionInfoTestTestConcurrentSharedFunctionInfoTest),
    pub set_up: unsafe fn(*mut ConcurrentSharedFunctionInfoTestTestConcurrentSharedFunctionInfoTest),
    pub tear_down: unsafe fn(*mut ConcurrentSharedFunctionInfoTestTestConcurrentSharedFunctionInfoTest),
    pub test_body: unsafe fn(*mut ConcurrentSharedFunctionInfoTestTestConcurrentSharedFunctionInfoTest),
    pub setup: unsafe fn(
        *mut ConcurrentSharedFunctionInfoTestTestConcurrentSharedFunctionInfoTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_SHARED_FUNCTION_INFO_TEST_TEST_CONCURRENT_SHARED_FUNCTION_INFO_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentSharedFunctionInfoTestTestConcurrentSharedFunctionInfoTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentSharedFunctionInfoTestTestConcurrentSharedFunctionInfoTestVtable {
        destroy: ConcurrentSharedFunctionInfoTestTestConcurrentSharedFunctionInfoTest::destroy,
        delete: |p0| unsafe {
            ConcurrentSharedFunctionInfoTestTestConcurrentSharedFunctionInfoTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentSharedFunctionInfoTestTestConcurrentSharedFunctionInfoTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
