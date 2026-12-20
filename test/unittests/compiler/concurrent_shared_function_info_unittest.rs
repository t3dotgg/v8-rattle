// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/concurrent-shared-function-info-unittest.cc

use crate::include::v8_context::Context;
use crate::include::v8_function::Function;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_primitive::String_;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_3e98_23e98, make_unique_T_712};
use crate::lib::string::string;
use crate::src::api::api::Utils;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_88ed3};
use crate::src::base::platform::platform::{Stack, Stack_PreventNonDefaultParameters, Thread, Thread_Options};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::codegen::compiler::{
    CompilationHandleScope, CompilationJob, OptimizedCompilationJob, TurbofanCompilationJob,
};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::{kAcquireLoad, thread_kind};
use crate::src::compiler::pipeline::Pipeline;
use crate::src::debug::debug::Debug;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::objects::casting::{CheckedCast_Code_Object_Tagged, internal_Cast_T_SourceLocation_520_d4b93};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::debug_objects::DebugInfo;
use crate::src::objects::heap_object::{IsBytecodeArray, IsScript_Tagged_HeapObject};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo};
use crate::src::objects::string::InternalizedString;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::utils::BytecodeOffset;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithNativeContextAndZone;
use crate::test_::unittests::test_utils::{
    TestWithNativeContext, WithContextMixin, WithDefaultPlatformMixin, WithIsolateMixin_TestWithPlatform,
    WithIsolateScopeMixin, WithZoneMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub type SfiState = i32;
pub mod sfi_state {
    pub const Compiled: i32 = 0;
    pub const DebugInfo: i32 = 1;
    pub const PreparedForDebugExecution: i32 = 2;
}

pub unsafe fn ExpectSharedFunctionInfoState(
    isolate: *mut Isolate,
    sfi: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    expectedState: SfiState,
) {
    let function_data =
        SharedFunctionInfo::GetTrustedData(sfi.op_arrow(), IsolateForSandbox::new_Isolate(isolate)).base;
    let script = SharedFunctionInfo::script_AcquireLoadTag(sfi.op_arrow(), kAcquireLoad);
    match expectedState {
        sfi_state::Compiled => {
            rt::check!(
                IsBytecodeArray(function_data)
                    || Code::kind(
                        CheckedCast_Code_Object_Tagged(function_data, SourceLocation::CurrentIfDebug()).op_arrow()
                    ) == code_kind::BASELINE,
                V8_Fatal,
                c"IsBytecodeArray(function_data) || CheckedCast<Code>(function_data)->kind() == CodeKind::BASELINE"
            );
            rt::check!(IsScript_Tagged_HeapObject(script), V8_Fatal, c"IsScript(script)");
        }
        sfi_state::DebugInfo => {
            rt::check!(
                IsBytecodeArray(function_data)
                    || Code::kind(
                        CheckedCast_Code_Object_Tagged(function_data, SourceLocation::CurrentIfDebug()).op_arrow()
                    ) == code_kind::BASELINE,
                V8_Fatal,
                c"IsBytecodeArray(function_data) || CheckedCast<Code>(function_data)->kind() == CodeKind::BASELINE"
            );
            rt::check!(IsScript_Tagged_HeapObject(script), V8_Fatal, c"IsScript(script)");
            let debug_info = SharedFunctionInfo::GetDebugInfo(sfi.op_arrow(), isolate);
            rt::check!(
                !DebugInfo::HasInstrumentedBytecodeArray(debug_info.op_arrow()),
                V8_Fatal,
                c"!debug_info->HasInstrumentedBytecodeArray()"
            );
        }
        sfi_state::PreparedForDebugExecution => {
            rt::check!(IsBytecodeArray(function_data), V8_Fatal, c"IsBytecodeArray(function_data)");
            rt::check!(IsScript_Tagged_HeapObject(script), V8_Fatal, c"IsScript(script)");
            let debug_info = SharedFunctionInfo::GetDebugInfo(sfi.op_arrow(), isolate);
            rt::check!(
                DebugInfo::HasInstrumentedBytecodeArray(debug_info.op_arrow()),
                V8_Fatal,
                c"debug_info->HasInstrumentedBytecodeArray()"
            );
        }
        _ => {}
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompilationThread {
    pub base: Thread,
    pub isolate_: *mut Isolate,
    pub sema_execute_start_: *mut Semaphore,
    pub sema_execute_complete_: *mut Semaphore,
    pub job_: *mut OptimizedCompilationJob,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompilationThread_vtable {
    pub destroy: unsafe fn(*mut BackgroundCompilationThread),
    pub delete: unsafe fn(*mut BackgroundCompilationThread),
    pub Run: unsafe fn(*mut BackgroundCompilationThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut BackgroundCompilationThread),
    pub Dispatch: unsafe fn(*mut BackgroundCompilationThread),
}

impl rt::Destroy for BackgroundCompilationThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut BackgroundCompilationThread) { BackgroundCompilationThread::dtor(this) }
}

pub static BackgroundCompilationThread_VTABLE: rt::Const<(rt::VTable<BackgroundCompilationThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BackgroundCompilationThread_vtable {
            destroy: BackgroundCompilationThread::dtor,
            delete: |p0| unsafe {
                BackgroundCompilationThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: BackgroundCompilationThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl BackgroundCompilationThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        sema_execute_start: *mut Semaphore,
        sema_execute_complete: *mut Semaphore,
        job: *mut OptimizedCompilationJob,
    ) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"BackgroundCompilationThread".as_ptr(), 0));
        (*this).base.vptr = &raw const BackgroundCompilationThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).sema_execute_start_ = sema_execute_start;
        (*this).sema_execute_complete_ = sema_execute_complete;
        (*this).job_ = job;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let mut stats = RuntimeCallStats::new(RuntimeCallStats::kWorkerThread);
        rt::local!(local_isolate, LocalIsolate);
        LocalIsolate::ctor(
            local_isolate,
            (*this).isolate_,
            thread_kind::kBackground,
            Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
        );
        let _local_isolate = rt::guard(local_isolate);
        Semaphore::Wait((*this).sema_execute_start_);
        let status = OptimizedCompilationJob::ExecuteJob((*this).job_, &raw mut stats, local_isolate);
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(status, CompilationJob::SUCCEEDED);
        rt::check!(_cmp, V8_Fatal, c"status == CompilationJob::SUCCEEDED");
        Semaphore::Signal((*this).sema_execute_complete_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSharedFunctionInfoTest_TestConcurrentSharedFunctionInfo_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSharedFunctionInfoTest_TestConcurrentSharedFunctionInfo_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentSharedFunctionInfoTest_TestConcurrentSharedFunctionInfo_Test),
    pub delete: unsafe fn(*mut ConcurrentSharedFunctionInfoTest_TestConcurrentSharedFunctionInfo_Test),
    pub SetUp: unsafe fn(*mut ConcurrentSharedFunctionInfoTest_TestConcurrentSharedFunctionInfo_Test),
    pub TearDown: unsafe fn(*mut ConcurrentSharedFunctionInfoTest_TestConcurrentSharedFunctionInfo_Test),
    pub TestBody: unsafe fn(*mut ConcurrentSharedFunctionInfoTest_TestConcurrentSharedFunctionInfo_Test),
    pub Setup: unsafe fn(
        *mut ConcurrentSharedFunctionInfoTest_TestConcurrentSharedFunctionInfo_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentSharedFunctionInfoTest_TestConcurrentSharedFunctionInfo_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentSharedFunctionInfoTest_TestConcurrentSharedFunctionInfo_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentSharedFunctionInfoTest_TestConcurrentSharedFunctionInfo_Test_vtable {
        destroy: ConcurrentSharedFunctionInfoTest_TestConcurrentSharedFunctionInfo_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentSharedFunctionInfoTest_TestConcurrentSharedFunctionInfo_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentSharedFunctionInfoTest_TestConcurrentSharedFunctionInfo_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentSharedFunctionInfoTest_TestConcurrentSharedFunctionInfo_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentSharedFunctionInfoTest_TestConcurrentSharedFunctionInfo_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(allow_natives_syntax, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            allow_natives_syntax,
            &raw mut (*v8_flags.p()).allow_natives_syntax,
            true,
        );
        let _allow_natives_syntax = rt::guard(allow_natives_syntax);
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let source_code: *const i8 = c"function f(x, y) { return x + y; }\nfunction test(x) { return f(f(1, x), f(x, 1)); }\n%PrepareFunctionForOptimization(f);\n%PrepareFunctionForOptimization(test);\ntest(3);\ntest(-9);\n".as_ptr();
        TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
            this as *mut TestWithNativeContext,
            source_code,
        );
        // Get function "test"
        let function_test = Local::<Function>::v8_Cast_T_416_d5435::<Value>(MaybeLocal::<Value>::ToLocalChecked(
            &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                Local::<crate::include::v8_object::Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(
                    &WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                ))),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"test".as_ptr(),
                    ),
                ),
            ),
        ));
        let test = internal_Cast_T_SourceLocation_520_d4b93::<JSReceiver, JSFunction>(
            Utils::OpenHandle_Function_ptr(Local::<Function>::op_deref(&raw const function_test), false),
            SourceLocation::CurrentIfDebug(),
        );
        let test_sfi = Handle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_8d6f3(
            JSFunction::shared(test.internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let mut compiled_scope_test =
            IsCompiledScope::new_Tagged_SharedFunctionInfo(test_sfi.internal_op_deref_const_a21ff(), isolate);
        JSFunction::EnsureFeedbackVector(
            isolate,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(test),
            &raw mut compiled_scope_test,
        );
        // Get function "f"
        let function_f = Local::<Function>::v8_Cast_T_416_d5435::<Value>(MaybeLocal::<Value>::ToLocalChecked(
            &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                Local::<crate::include::v8_object::Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(
                    &WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                ))),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"f".as_ptr(),
                    ),
                ),
            ),
        ));
        let f = internal_Cast_T_SourceLocation_520_d4b93::<JSReceiver, JSFunction>(
            Utils::OpenHandle_Function_ptr(Local::<Function>::op_deref(&raw const function_f), false),
            SourceLocation::CurrentIfDebug(),
        );
        let f_sfi = Handle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_8d6f3(
            JSFunction::shared(f.internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        rt::local!(f_info, OptimizedCompilationInfo);
        OptimizedCompilationInfo::internal_ctor_Zone_ptr_Isolate_ptr_Handle_SharedFunctionInfo__ac288(
            f_info,
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            isolate,
            f_sfi,
            f,
            code_kind::TURBOFAN_JS,
        );
        let _f_info = rt::guard(f_info);
        let f_code = DirectHandle::<Code>::internal_new_T_674_f08ef(
            Pipeline::GenerateCodeForTesting(f_info, isolate).ToHandleChecked(),
        );
        JSFunction::UpdateOptimizedCode(
            f.internal_op_arrow_const_e867b().op_arrow(),
            isolate,
            f_code.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        let mut compiled_scope_f =
            IsCompiledScope::new_Tagged_SharedFunctionInfo(f_sfi.internal_op_deref_const_a21ff(), isolate);
        JSFunction::EnsureFeedbackVector(
            isolate,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(f),
            &raw mut compiled_scope_f,
        );
        ExpectSharedFunctionInfoState(isolate, test_sfi.internal_op_deref_const_a21ff(), sfi_state::Compiled);
        let mut job = Pipeline::NewCompilationJob(isolate, test, code_kind::TURBOFAN_JS, true, BytecodeOffset::None_());
        let _job = rt::guard(&raw mut job);
        // Prepare job.
        {
            rt::local!(compilation, CompilationHandleScope);
            CompilationHandleScope::ctor(
                compilation,
                isolate,
                TurbofanCompilationJob::compilation_info(job.op_arrow()),
            );
            let _compilation = rt::guard(compilation);
            OptimizedCompilationInfo::ReopenAndCanonicalizeHandlesInNewScope(
                TurbofanCompilationJob::compilation_info(job.op_arrow()),
                isolate,
            );
            let status = OptimizedCompilationJob::PrepareJob(job.op_arrow() as *mut OptimizedCompilationJob, isolate);
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(status, CompilationJob::SUCCEEDED);
            rt::check!(_cmp, V8_Fatal, c"status == CompilationJob::SUCCEEDED");
        }
        // Start a background thread to execute the compilation job.
        rt::local!(sema_execute_start, Semaphore);
        Semaphore::ctor(sema_execute_start, 0);
        let _sema_execute_start = rt::guard(sema_execute_start);
        rt::local!(sema_execute_complete, Semaphore);
        Semaphore::ctor(sema_execute_complete, 0);
        let _sema_execute_complete = rt::guard(sema_execute_complete);
        rt::local!(thread, BackgroundCompilationThread);
        BackgroundCompilationThread::ctor(
            thread,
            isolate,
            sema_execute_start,
            sema_execute_complete,
            job.get() as *mut OptimizedCompilationJob,
        );
        let _thread = rt::guard(thread);
        rt::check!(Thread::Start(thread as *mut Thread), V8_Fatal, c"thread.Start()");
        Semaphore::Signal(sema_execute_start);
        // Background thread is running, now mess with test's SFI.
        ExpectSharedFunctionInfoState(isolate, test_sfi.internal_op_deref_const_a21ff(), sfi_state::Compiled);
        // Compiled ==> DebugInfo
        Debug::GetOrCreateDebugInfo(
            Isolate::debug(isolate),
            DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(test_sfi),
        );
        ExpectSharedFunctionInfoState(isolate, test_sfi.internal_op_deref_const_a21ff(), sfi_state::DebugInfo);
        for _ in 0..100i32 {
            // DebugInfo ==> PreparedForDebugExecution
            let mut breakpoint_id: i32 = 0;
            rt::check!(Debug::SetBreakpointForFunction(Isolate::debug(isolate), test_sfi, DirectHandle::<crate::src::objects::string::String_>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>)), &raw mut breakpoint_id, Debug::kRegular), V8_Fatal, c"isolate->debug()->SetBreakpointForFunction( test_sfi, isolate->factory()->empty_string(), &breakpoint_id)");
            ExpectSharedFunctionInfoState(
                isolate,
                test_sfi.internal_op_deref_const_a21ff(),
                sfi_state::PreparedForDebugExecution,
            );
            // PreparedForDebugExecution ==> DebugInfo
            let debug_info =
                SharedFunctionInfo::GetDebugInfo(test_sfi.internal_op_arrow_const_e867b().op_arrow(), isolate);
            DebugInfo::ClearBreakInfo(debug_info.op_arrow(), isolate);
            ExpectSharedFunctionInfoState(isolate, test_sfi.internal_op_deref_const_a21ff(), sfi_state::DebugInfo);
        }
        Semaphore::Wait(sema_execute_complete);
        Thread::Join(thread as *mut Thread);
        // Finalize job.
        // Cannot assert successful completion here since concurrent modifications
        // may have invalidated compilation dependencies (e.g. since the serialized
        // JSFunctionRef no longer matches the actual JSFunction state).
        let status = OptimizedCompilationJob::FinalizeJob(job.op_arrow() as *mut OptimizedCompilationJob, isolate);
        if status == CompilationJob::SUCCEEDED {
            rt::check!(
                OptimizedCompilationInfo::has_bytecode_array(TurbofanCompilationJob::compilation_info(job.op_arrow())),
                V8_Fatal,
                c"job->compilation_info()->has_bytecode_array()"
            );
        } else {
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(status, CompilationJob::FAILED);
            rt::check!(_cmp, V8_Fatal, c"status == CompilationJob::FAILED");
        }
    }
}

pub static ConcurrentSharedFunctionInfoTest_TestConcurrentSharedFunctionInfo_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConcurrentSharedFunctionInfoTest_TestConcurrentSharedFunctionInfo_Test_test_info_() {
    *ConcurrentSharedFunctionInfoTest_TestConcurrentSharedFunctionInfo_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3e98_23e98);
        string::ctor_0(t_1.p(), c"ConcurrentSharedFunctionInfoTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestConcurrentSharedFunctionInfo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/concurrent-shared-function-info-unittest.cc".as_ptr(),
                93,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/concurrent-shared-function-info-unittest.cc".as_ptr(),
                93,
            ),
            __Cr_unique_ptr_3e98_23e98::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ConcurrentSharedFunctionInfoTest_TestConcurrentSharedFunctionInfo_Test>,
                >(TestFactoryImpl::<
                    ConcurrentSharedFunctionInfoTest_TestConcurrentSharedFunctionInfo_Test,
                >::internal_new_3eb61());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentSharedFunctionInfoTest_TestConcurrentSharedFunctionInfo_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}
