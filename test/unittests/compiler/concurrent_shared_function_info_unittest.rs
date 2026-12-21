// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/concurrent-shared-function-info-unittest.cc

use std::ptr;
use crate::include::v8_function::Function;
use crate::include::v8_local_handle::Local;
use crate::lib::memory::{
    UniquePtrConcurrentSharedFunctionInfoTestTestConcurrentSharedFunctionInfoTest, allocator, default_delete,
    make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::platform::platform::{
    PreventNonDefaultParameters, Stack, Thread, ThreadOptions, default_current_frame_address,
};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::codegen::compiler::{
    CompilationHandleScope, CompilationJobStatus, OptimizedCompilationJob, TurbofanCompilationJob,
};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::{ACQUIRE_LOAD, ThreadKind};
use crate::src::compiler::pipeline::Pipeline;
use crate::src::debug::debug::BreakPointKind;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, HandleScope, Handle_2};
use crate::src::logging::runtime_call_stats::{RuntimeCallStats, ThreadType};
use crate::src::objects::casting::{CastTraitsImpl, cast, checked_cast};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::heap_object::{is_bytecode_array, is_script_heap_object};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::objects::{CastTraitsCode, Object, WriteBarrierMode};
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo};
use crate::src::objects::tagged::Tagged;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::utils::BytecodeOffset;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_native_context_and_zone;
use crate::test_::unittests::test_utils::{
    TestWithContext, TestWithIsolate, TestWithNativeContext, TestWithNativeContextAndZone,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SfiState {
    Compiled,
    DebugInfo,
    PreparedForDebugExecution,
}

pub unsafe fn expect_shared_function_info_state(
    isolate: Ptr<Isolate>,
    sfi: Tagged<SharedFunctionInfo>,
    expected_state: SfiState,
) {
    let function_data = sfi.get_trusted_data(IsolateForSandbox::from_isolate(isolate)).base;
    let script = sfi.script_with_acquire_load_tag(ACQUIRE_LOAD);
    match expected_state {
        SfiState::Compiled => {
            check!(
                is_bytecode_array(function_data)
                    || matches!(
                        checked_cast::<
                            Code,
                            Object,
                            _,
                            Tagged<Code>,
                            CastTraitsImpl<Code>,
                            CastTraitsCode,
                            (),
                            _,
                            CastTraitsCode,
                            (),
                            _,
                            _,
                            _,
                            _,
                        >(function_data)
                        .kind(),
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
                        checked_cast::<
                            Code,
                            Object,
                            _,
                            Tagged<Code>,
                            CastTraitsImpl<Code>,
                            CastTraitsCode,
                            (),
                            _,
                            CastTraitsCode,
                            (),
                            _,
                            _,
                            _,
                            _,
                        >(function_data)
                        .kind(),
                        CodeKind::BASELINE
                    ),
                c"IsBytecodeArray(function_data) || CheckedCast<Code>(function_data)->kind() == CodeKind::BASELINE"
            );
            check!(is_script_heap_object(script), c"IsScript(script)");
            let debug_info = sfi.get_debug_info(isolate);
            check!(!debug_info.has_instrumented_bytecode_array(), c"!debug_info->HasInstrumentedBytecodeArray()");
        }
        SfiState::PreparedForDebugExecution => {
            check!(is_bytecode_array(function_data), c"IsBytecodeArray(function_data)");
            check!(is_script_heap_object(script), c"IsScript(script)");
            let debug_info = sfi.get_debug_info(isolate);
            check!(debug_info.has_instrumented_bytecode_array(), c"debug_info->HasInstrumentedBytecodeArray()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompilationThread {
    pub base: Thread,
    pub isolate: Ptr<Isolate>,
    pub sema_execute_start: Ptr<Semaphore>,
    pub sema_execute_complete: Ptr<Semaphore>,
    pub job: Ptr<OptimizedCompilationJob>,
}

rt::derives!(BackgroundCompilationThread, base: Thread);

impl BackgroundCompilationThread {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        sema_execute_start: Ptr<Semaphore>,
        sema_execute_complete: Ptr<Semaphore>,
        job: Ptr<OptimizedCompilationJob>,
    ) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"BackgroundCompilationThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(BACKGROUND_COMPILATION_THREAD_VTABLE));
        self.m().isolate = isolate;
        self.m().sema_execute_start = sema_execute_start;
        self.m().sema_execute_complete = sema_execute_complete;
        self.m().job = job;
    }

    #[inline]
    pub unsafe fn run(&self) {
        let mut stats = RuntimeCallStats::new(ThreadType::WorkerThread);
        rt::object!(
            local_isolate = LocalIsolate::construct(
                self.isolate,
                ThreadKind::Background,
                Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!()
                )
            )
        );
        self.sema_execute_start.wait();
        let status = self.job.execute_job(stats.p(), local_isolate);
        let _cmp = matches!(status, CompilationJobStatus::SUCCEEDED);
        rt::check!(_cmp, v8_fatal, c"status == CompilationJob::SUCCEEDED");
        self.sema_execute_complete.signal();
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
    unsafe fn destroy(this: *mut BackgroundCompilationThread) { BackgroundCompilationThread::destroy(&*this) }
}

pub static BACKGROUND_COMPILATION_THREAD_VTABLE: rt::Const<(rt::VTable<BackgroundCompilationThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BackgroundCompilationThreadVtable {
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
pub struct ConcurrentSharedFunctionInfoTestTestConcurrentSharedFunctionInfoTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(ConcurrentSharedFunctionInfoTestTestConcurrentSharedFunctionInfoTest, base: TestWithNativeContextAndZone);

impl ConcurrentSharedFunctionInfoTestTestConcurrentSharedFunctionInfoTest {
    pub unsafe fn test_body(&self) {
        rt::object!(allow_natives_syntax = FlagScope::<bool>::construct(V8_FLAGS.p().allow_natives_syntax.p(), true));
        let isolate = TestWithIsolate::i_isolate(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let source_code = c"function f(x, y) { return x + y; }\nfunction test(x) { return f(f(1, x), f(x, 1)); }\n%PrepareFunctionForOptimization(f);\n%PrepareFunctionForOptimization(test);\ntest(3);\ntest(-9);\n".p();
        TestWithNativeContext::run_js(self, source_code);
        // Get function "test"
        let function_test = Local::<Function>::cast(
            Ptr::to(&mut TestWithContext::v8_context(self).global().get(
                TestWithContext::v8_context(self),
                Local::from_local(TestWithIsolate::new_string(self, c"test".p())),
            ))
            .to_local_checked(),
        );
        let test =
            cast::<JSFunction, JSReceiver, _, Handle_2<JSFunction>>(Utils::open_handle_function(function_test.deref()));
        let test_sfi = Handle_2::with_object(test.shared(), isolate);
        // DCHECK(test_sfi->has_bytecode_array());
        let mut compiled_scope_test = IsCompiledScope::with_shared(test_sfi.deref(), isolate);
        JSFunction::ensure_feedback_vector(isolate, DirectHandle::from_handle(test), compiled_scope_test.p());
        // Get function "f"
        let function_f = Local::<Function>::cast(
            Ptr::to(&mut TestWithContext::v8_context(self).global().get(
                TestWithContext::v8_context(self),
                Local::from_local(TestWithIsolate::new_string(self, c"f".p())),
            ))
            .to_local_checked(),
        );
        let f =
            cast::<JSFunction, JSReceiver, _, Handle_2<JSFunction>>(Utils::open_handle_function(function_f.deref()));
        let f_sfi = Handle_2::with_object(f.shared(), isolate);
        // DCHECK(f_sfi->has_bytecode_array());
        rt::object!(
            f_info =
                OptimizedCompilationInfo::construct_with_zone(self.zone(), isolate, f_sfi, f, CodeKind::TURBOFAN_JS)
        );
        let f_code =
            <DirectHandle<Code>>::from_handle(Pipeline::generate_code_for_testing(f_info, isolate).to_handle_checked());
        f.update_optimized_code(isolate, f_code.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        let mut compiled_scope_f = IsCompiledScope::with_shared(f_sfi.deref(), isolate);
        JSFunction::ensure_feedback_vector(isolate, DirectHandle::from_handle(f), compiled_scope_f.p());
        expect_shared_function_info_state(isolate, test_sfi.deref(), SfiState::Compiled);
        rt::scoped!(unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>, job = Pipeline::new_compilation_job(isolate, test, CodeKind::TURBOFAN_JS, true, BytecodeOffset::none()));
        // Prepare job.
        {
            rt::object!(compilation = CompilationHandleScope::construct(isolate, job.compilation_info()));
            job.compilation_info().reopen_and_canonicalize_handles_in_new_scope(isolate);
            let status = job.prepare_job(isolate);
            let _cmp = matches!(status, CompilationJobStatus::SUCCEEDED);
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
                job.get().cast()
            )
        );
        check!(thread.start(), c"thread.Start()");
        sema_execute_start.signal();
        // Background thread is running, now mess with test's SFI.
        expect_shared_function_info_state(isolate, test_sfi.deref(), SfiState::Compiled);
        // Compiled ==> DebugInfo
        isolate.debug().get_or_create_debug_info(DirectHandle::from_handle(test_sfi));
        expect_shared_function_info_state(isolate, test_sfi.deref(), SfiState::DebugInfo);
        for _ in 0..100i32 {
            // DebugInfo ==> PreparedForDebugExecution
            let mut breakpoint_id: i32 = 0;
            check!(isolate.debug().set_breakpoint_for_function(test_sfi, DirectHandle::from_handle_internalized_string(isolate.factory().empty_string()), breakpoint_id.p(), BreakPointKind::Regular), c"isolate->debug()->SetBreakpointForFunction( test_sfi, isolate->factory()->empty_string(), &breakpoint_id)");
            expect_shared_function_info_state(isolate, test_sfi.deref(), SfiState::PreparedForDebugExecution);
            // PreparedForDebugExecution ==> DebugInfo
            let debug_info = test_sfi.get_debug_info(isolate);
            debug_info.clear_break_info(isolate);
            expect_shared_function_info_state(isolate, test_sfi.deref(), SfiState::DebugInfo);
        }
        sema_execute_complete.wait();
        thread.join();
        // Finalize job.
        // Cannot assert successful completion here since concurrent modifications
        // may have invalidated compilation dependencies (e.g. since the serialized
        // JSFunctionRef no longer matches the actual JSFunction state).
        let status = job.finalize_job(isolate);
        if matches!(status, CompilationJobStatus::SUCCEEDED) {
            check!(job.compilation_info().has_bytecode_array(), c"job->compilation_info()->has_bytecode_array()");
        } else {
            let _cmp = matches!(status, CompilationJobStatus::FAILED);
            rt::check!(_cmp, v8_fatal, c"status == CompilationJob::FAILED");
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentSharedFunctionInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestConcurrentSharedFunctionInfo".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/concurrent-shared-function-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 93)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/concurrent-shared-function-info-unittest.cc".p(), 93), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/concurrent-shared-function-info-unittest.cc".p(), 93), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentSharedFunctionInfoTestTestConcurrentSharedFunctionInfoTest>(TestFactoryImpl::<ConcurrentSharedFunctionInfoTestTestConcurrentSharedFunctionInfoTest>::new_concurrent_shared_function_info_test_test_concurrent_shared_function_info_test())).0).release().cast())
    };
}

impl ConcurrentSharedFunctionInfoTestTestConcurrentSharedFunctionInfoTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONCURRENT_SHARED_FUNCTION_INFO_TEST_TEST_CONCURRENT_SHARED_FUNCTION_INFO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: ConcurrentSharedFunctionInfoTestTestConcurrentSharedFunctionInfoTestVtable {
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
