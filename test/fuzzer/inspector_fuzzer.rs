// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/inspector-fuzzer.cc

#[cfg(feature = "v8_simple_inspector_fuzzer")]
use crate::test_::fuzzer::inspector_fuzzer::llvm_fuzzer_initialize as llvm_fuzzer_initialize_;
#[cfg(feature = "v8_simple_json_fuzzer")]
use crate::test_::fuzzer::json::llvm_fuzzer_initialize as llvm_fuzzer_initialize_;
#[cfg(feature = "v8_simple_multi_return_fuzzer")]
use crate::test_::fuzzer::multi_return::llvm_fuzzer_initialize as llvm_fuzzer_initialize_;
#[cfg(feature = "v8_simple_parser_fuzzer")]
use crate::test_::fuzzer::parser::llvm_fuzzer_initialize as llvm_fuzzer_initialize_;
#[cfg(feature = "v8_simple_regexp_fuzzer")]
use crate::test_::fuzzer::regexp::llvm_fuzzer_initialize as llvm_fuzzer_initialize_;
#[cfg(feature = "v8_simple_wasm_async_fuzzer")]
use crate::test_::fuzzer::wasm::async_::llvm_fuzzer_initialize as llvm_fuzzer_initialize_;
#[cfg(feature = "v8_simple_wasm_code_fuzzer")]
use crate::test_::fuzzer::wasm::code::llvm_fuzzer_initialize as llvm_fuzzer_initialize_;
#[cfg(feature = "v8_simple_wasm_compile_fuzzer")]
use crate::test_::fuzzer::wasm::compile::llvm_fuzzer_initialize as llvm_fuzzer_initialize_;
#[cfg(feature = "v8_simple_wasm_compile_all_fuzzer")]
use crate::test_::fuzzer::wasm::compile_all::llvm_fuzzer_initialize as llvm_fuzzer_initialize_;
#[cfg(feature = "v8_simple_wasm_compile_revec_fuzzer")]
use crate::test_::fuzzer::wasm::compile_revec::llvm_fuzzer_initialize as llvm_fuzzer_initialize_;
#[cfg(feature = "v8_simple_wasm_compile_simd_fuzzer")]
use crate::test_::fuzzer::wasm::compile_simd::llvm_fuzzer_initialize as llvm_fuzzer_initialize_;
#[cfg(feature = "v8_simple_wasm_compile_wasmgc_fuzzer")]
use crate::test_::fuzzer::wasm::compile_wasmgc::llvm_fuzzer_initialize as llvm_fuzzer_initialize_;
#[cfg(feature = "v8_simple_wasm_deopt_fuzzer")]
use crate::test_::fuzzer::wasm::deopt::llvm_fuzzer_initialize as llvm_fuzzer_initialize_;
#[cfg(feature = "v8_simple_wasm_init_expr_fuzzer")]
use crate::test_::fuzzer::wasm::init_expr::llvm_fuzzer_initialize as llvm_fuzzer_initialize_;
#[cfg(feature = "v8_simple_wasm_module_fuzzer")]
use crate::test_::fuzzer::wasm::module::llvm_fuzzer_initialize as llvm_fuzzer_initialize_;
#[cfg(feature = "v8_simple_wasm_streaming_fuzzer")]
use crate::test_::fuzzer::wasm::streaming::llvm_fuzzer_initialize as llvm_fuzzer_initialize_;
use crate::include::v8_array_buffer::{ArrayBuffer, ArrayBufferBase, BackingStore, BackingStoreInitializationMode};
use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo, ReturnValue};
use crate::include::v8_inspector::{StringView, V8EmbedderState, V8InspectorChannel, V8StackTraceId};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::{DONT_DELETE, NONE, Object, Private, SideEffectType};
use crate::include::v8_primitive::{Boolean, Int32, Integer, Name, String, true_};
use crate::include::v8_snapshot::StartupData;
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate, Signature, Template};
use crate::include::v8_value::Value;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrExecuteStringTask, UniquePtrSendMessageToBackendTask, UniquePtrSetTimeoutTask_2, UniquePtrTaskRunnerTask,
    allocator, make_shared_3, make_unique, shared_ptr,
};
use crate::lib::optional::optional;
use crate::lib::string::basic_string;
use crate::lib::vector::{VectorSetupGlobalTask, VectorU16Allocator, VectorV8URLBreakpoint, VectorWasmType};
use crate::src::base::logging::check;
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::small_vector::SmallVector;
use crate::src::builtins::builtins_array_gen::Call;
use crate::src::copies::base::small_vector::INLINE_SIZE_2;
use crate::test_::common::copies::lib::memory::{
    make_unique_isolate_execute_string_task_isolate, make_unique_isolate_execute_string_task_string,
    make_unique_isolate_send_message_to_backend_task,
};
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;
use crate::test_::inspector::frontend_channel::FrontendChannelImpl;
use crate::test_::inspector::isolate_data::{InspectorIsolateData, SetupGlobalTask, WithInspector};
use crate::test_::inspector::task_runner::{CatchExceptions, TaskRunner};
use crate::test_::inspector::tasks::{
    ExecuteStringTask, SendMessageToBackendTask, SetTimeoutExtension, SetTimeoutTask, run_async_task, run_sync_task,
};
use crate::test_::inspector::utils::{to_bytes, to_v8_string, to_v8_string_u8, to_vector};

pub static TASK_RUNNERS: rt::Global<SmallVector<*mut TaskRunner, 2>> = rt::Global::zeroed();

pub unsafe fn start_task_runners() {
    <SmallVector<*mut TaskRunner, 2>>::construct_2(TASK_RUNNERS.p());
    rt::at_exit!(TASK_RUNNERS.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsExtension {
    pub base: SetupGlobalTask,
}

impl UtilsExtension {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: SetupGlobalTask::new() };
        this.base.vptr = &raw const UTILS_EXTENSION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SetupGlobalTask::destroy(this as *mut SetupGlobalTask); }

    #[inline]
    pub unsafe fn run(this: *mut Self, isolate: *mut Isolate, global: Local<ObjectTemplate>) {
        let utils = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        let set = UtilsExtensionRunClosure { isolate };
        UtilsExtensionRunClosure::call(
            &raw const set,
            utils,
            c"quit".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::quit),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
        );
        UtilsExtensionRunClosure::call(
            &raw const set,
            utils,
            c"compileAndRunWithOrigin".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::compile_and_run_with_origin),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
        );
        UtilsExtensionRunClosure::call(
            &raw const set,
            utils,
            c"schedulePauseOnNextStatement".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::schedule_pause_on_next_statement),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
        );
        UtilsExtensionRunClosure::call(
            &raw const set,
            utils,
            c"cancelPauseOnNextStatement".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::cancel_pause_on_next_statement),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
        );
        UtilsExtensionRunClosure::call(
            &raw const set,
            utils,
            c"createContextGroup".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::create_context_group),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
        );
        UtilsExtensionRunClosure::call(
            &raw const set,
            utils,
            c"resetContextGroup".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::reset_context_group),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
        );
        UtilsExtensionRunClosure::call(
            &raw const set,
            utils,
            c"connectSession".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::connect_session),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
        );
        UtilsExtensionRunClosure::call(
            &raw const set,
            utils,
            c"disconnectSession".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::disconnect_session),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
        );
        UtilsExtensionRunClosure::call(
            &raw const set,
            utils,
            c"sendMessageToBackend".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::send_message_to_backend),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
        );
        UtilsExtensionRunClosure::call(
            &raw const set,
            global,
            c"utils".as_ptr(),
            Local::<Data>::from_local_object_template(utils),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsExtensionRunClosure {
    pub isolate: *mut Isolate,
}

impl UtilsExtensionRunClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, tmpl: Local<ObjectTemplate>, str_: *const i8, value: Local<Data>) {
        // Do not set {ReadOnly}, because fuzzer inputs might overwrite individual
        // methods, or the whole "utils" global. See the
        // `testing/libfuzzer/fuzzers/generate_v8_inspector_fuzzer_corpus.py` file
        // in chromium.
        Template::set(
            Local::<ObjectTemplate>::arrow(&raw const tmpl) as *mut Template,
            Local::<Name>::from_local(to_v8_string((*this).isolate, str_)),
            value,
            DONT_DELETE,
        );
    }
}

impl UtilsExtension {
    #[inline]
    pub unsafe fn set_backend_task_runner(runner: *mut TaskRunner) { *BACKEND_RUNNER.p() = runner; }

    #[inline]
    pub unsafe fn quit(info: *const FunctionCallbackInfo<Value>) {
        // Only terminate, so not join the threads here, since joining concurrently
        // from multiple threads can be undefined behaviour (see pthread_join).
        for task_runner in rt::values(
            <SmallVector<*mut TaskRunner, 2>>::begin(TASK_RUNNERS.p()),
            <SmallVector<*mut TaskRunner, 2>>::end(TASK_RUNNERS.p()),
        ) {
            TaskRunner::terminate(task_runner);
        }
    }

    #[inline]
    pub unsafe fn compile_and_run_with_origin(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 6
            || !Value::is_int32(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
            || !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)))
            || !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 2)))
            || !Value::is_int32(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 3)))
            || !Value::is_int32(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 4)))
            || !Value::is_boolean(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 5)))
        {
            return;
        }
        {
            rt::temp!(t, VectorU16Allocator);
            rt::temp!(t_2, UniquePtrExecuteStringTask);
            TaskRunner::append(
                *BACKEND_RUNNER.p(),
                UniquePtrTaskRunnerTask::from_unique_ptr::<UniquePtrExecuteStringTask, ExecuteStringTask>({
                    let a = FunctionCallbackInfo::<Value>::get_isolate(info);
                    let a_2 =
                        Int32::value(Local::<Int32>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0).as_int32()));
                    to_vector(
                        t.p(),
                        FunctionCallbackInfo::<Value>::get_isolate(info),
                        FunctionCallbackInfo::<Value>::index(info, 1).as_string(),
                    );
                    *t_2.p() = make_unique_isolate_execute_string_task_isolate(
                        a,
                        a_2,
                        t.live(),
                        FunctionCallbackInfo::<Value>::index(info, 2).as_string(),
                        Local::<Integer>::from_local_int32(FunctionCallbackInfo::<Value>::index(info, 3).as_int32()),
                        Local::<Integer>::from_local_int32(FunctionCallbackInfo::<Value>::index(info, 4).as_int32()),
                        FunctionCallbackInfo::<Value>::index(info, 5).as_boolean(),
                        true,
                    );
                    t_2.live()
                }),
            );
        }
    }

    #[inline]
    pub unsafe fn schedule_pause_on_next_statement(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 3
            || !Value::is_int32(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
            || !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)))
            || !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 2)))
        {
            return;
        }
        rt::object!(
            VectorU16Allocator,
            reason = to_vector(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                FunctionCallbackInfo::<Value>::index(info, 1).as_string()
            )
        );
        rt::object!(
            VectorU16Allocator,
            details = to_vector(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                FunctionCallbackInfo::<Value>::index(info, 2).as_string()
            )
        );
        let mut context_group_id =
            Int32::value(Local::<Int32>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0).as_int32()));
        {
            rt::temp!(t, function<*const __policy_storage, *mut InspectorIsolateData>);
            run_sync_task(*BACKEND_RUNNER.p(), {
                function::<*const __policy_storage, *mut InspectorIsolateData>::construct::<
                    UtilsExtensionSchedulePauseOnNextStatementClosure,
                >(
                    t.p(),
                    UtilsExtensionSchedulePauseOnNextStatementClosure {
                        context_group_id: &raw mut context_group_id,
                        reason,
                        details,
                    },
                );
                t.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsExtensionSchedulePauseOnNextStatementClosure {
    pub context_group_id: *mut i32,
    pub reason: *mut VectorU16Allocator,
    pub details: *mut VectorU16Allocator,
}

impl UtilsExtensionSchedulePauseOnNextStatementClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        InspectorIsolateData::schedule_pause_on_next_statement(
            data,
            *(*this).context_group_id,
            &StringView::with_characters_u16(
                VectorU16Allocator::data((*this).reason),
                VectorU16Allocator::size((*this).reason),
            ),
            &StringView::with_characters_u16(
                VectorU16Allocator::data((*this).details),
                VectorU16Allocator::size((*this).details),
            ),
        );
    }
}

impl UtilsExtension {
    #[inline]
    pub unsafe fn cancel_pause_on_next_statement(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 1
            || !Value::is_int32(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            return;
        }
        let mut context_group_id =
            Int32::value(Local::<Int32>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0).as_int32()));
        {
            rt::temp!(t, function<*const __policy_storage, *mut InspectorIsolateData>);
            run_sync_task(*BACKEND_RUNNER.p(), {
                function::<*const __policy_storage, *mut InspectorIsolateData>::construct::<
                    UtilsExtensionCancelPauseOnNextStatementClosure,
                >(
                    t.p(),
                    UtilsExtensionCancelPauseOnNextStatementClosure { context_group_id: &raw mut context_group_id },
                );
                t.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsExtensionCancelPauseOnNextStatementClosure {
    pub context_group_id: *mut i32,
}

impl UtilsExtensionCancelPauseOnNextStatementClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        InspectorIsolateData::cancel_pause_on_next_statement(data, *(*this).context_group_id);
    }
}

impl UtilsExtension {
    #[inline]
    pub unsafe fn create_context_group(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 0 {
            return;
        }
        let mut context_group_id: i32 = 0;
        {
            rt::temp!(t, function<*const __policy_storage, *mut InspectorIsolateData>);
            run_sync_task(*BACKEND_RUNNER.p(), {
                function::<*const __policy_storage, *mut InspectorIsolateData>::construct::<
                    UtilsExtensionCreateContextGroupClosure,
                >(
                    t.p(), UtilsExtensionCreateContextGroupClosure { context_group_id: &raw mut context_group_id }
                );
                t.live()
            });
        }
        ReturnValue::<Value>::set_local::<Integer>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            Integer::make(FunctionCallbackInfo::<Value>::get_isolate(info), context_group_id),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsExtensionCreateContextGroupClosure {
    pub context_group_id: *mut i32,
}

impl UtilsExtensionCreateContextGroupClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        *(*this).context_group_id = InspectorIsolateData::create_context_group(data);
    }
}

impl UtilsExtension {
    #[inline]
    pub unsafe fn reset_context_group(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 1
            || !Value::is_int32(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            return;
        }
        let mut context_group_id =
            Int32::value(Local::<Int32>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0).as_int32()));
        {
            rt::temp!(t, function<*const __policy_storage, *mut InspectorIsolateData>);
            run_sync_task(*BACKEND_RUNNER.p(), {
                function::<*const __policy_storage, *mut InspectorIsolateData>::construct::<
                    UtilsExtensionResetContextGroupClosure,
                >(
                    t.p(), UtilsExtensionResetContextGroupClosure { context_group_id: &raw mut context_group_id }
                );
                t.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsExtensionResetContextGroupClosure {
    pub context_group_id: *mut i32,
}

impl UtilsExtensionResetContextGroupClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        InspectorIsolateData::reset_context_group(data, *(*this).context_group_id);
    }
}

impl UtilsExtension {
    #[inline]
    pub unsafe fn is_valid_connect_session_args(info: *const FunctionCallbackInfo<Value>) -> bool {
        if FunctionCallbackInfo::<Value>::length(info) < 3 || FunctionCallbackInfo::<Value>::length(info) > 4 {
            return false;
        }
        if !Value::is_int32(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
            || !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)))
            || !Value::is_function(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 2)))
        {
            return false;
        }
        FunctionCallbackInfo::<Value>::length(info) == 3
            || Value::is_boolean(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 3)))
    }

    #[inline]
    pub unsafe fn connect_session(info: *const FunctionCallbackInfo<Value>) {
        if !Self::is_valid_connect_session_args(info) {
            return;
        }
        let context = Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info));
        rt::scoped!(
            shared_ptr<FrontendChannelImpl>,
            channel = make_shared_3::<
                *mut TaskRunner,
                i32,
                *mut Isolate,
                Local<Function>,
                FrontendChannelImpl,
                TaskRunner,
                i32,
                *mut Isolate,
                Local<Function>,
            >(
                InspectorIsolateData::task_runner(InspectorIsolateData::from_context(context)),
                InspectorIsolateData::get_context_group_id(InspectorIsolateData::from_context(context), context),
                FunctionCallbackInfo::<Value>::get_isolate(info),
                FunctionCallbackInfo::<Value>::index(info, 2).as_function()
            )
        );
        rt::object!(
            VectorWasmType,
            state = to_bytes(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                FunctionCallbackInfo::<Value>::index(info, 1).as_string()
            )
        );
        let context_group_id =
            Int32::value(Local::<Int32>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0).as_int32()));
        let is_fully_trusted = FunctionCallbackInfo::<Value>::length(info) == 3
            || Boolean::value(Local::<Boolean>::arrow(&FunctionCallbackInfo::<Value>::index(info, 3).as_boolean()));
        let mut session_id = optional::<i32>::new_2();
        {
            rt::temp!(t, function<*const __policy_storage, *mut InspectorIsolateData>);
            run_sync_task(*BACKEND_RUNNER.p(), {
                function::<*const __policy_storage, *mut InspectorIsolateData>::construct::<
                    UtilsExtensionConnectSessionClosure,
                >(
                    t.p(),
                    UtilsExtensionConnectSessionClosure {
                        context_group_id,
                        session_id: &raw mut session_id,
                        channel: &raw mut channel,
                        state,
                        is_fully_trusted,
                    },
                );
                t.live()
            });
        }
        if session_id.base.base.base.base.base.has_value() {
            ReturnValue::<Value>::set_local::<Integer>(
                &mut FunctionCallbackInfo::<Value>::get_return_value(info),
                Integer::make(
                    FunctionCallbackInfo::<Value>::get_isolate(info),
                    *optional::<i32>::deref_mut(&raw mut session_id),
                ),
            );
        } else {
            Isolate::throw_error::<35, 35>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"Unable to connect to context group\0"),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsExtensionConnectSessionClosure {
    pub context_group_id: i32,
    pub session_id: *mut optional<i32>,
    pub channel: *mut shared_ptr<FrontendChannelImpl>,
    pub state: *mut VectorWasmType,
    pub is_fully_trusted: bool,
}

impl UtilsExtensionConnectSessionClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        *(*this).session_id = InspectorIsolateData::connect_session(
            data,
            (*this).context_group_id,
            &StringView::with_characters(VectorWasmType::data((*this).state), VectorWasmType::size((*this).state)),
            <shared_ptr<V8InspectorChannel>>::from_shared_ptr_move_2::<FrontendChannelImpl>((*this).channel),
            (*this).is_fully_trusted,
            &mut rt::scoped(V8EmbedderState { url_breakpoints: VectorV8URLBreakpoint::new() }).0,
        );
    }
}

impl UtilsExtension {
    #[inline]
    pub unsafe fn disconnect_session(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 1
            || !Value::is_int32(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            return;
        }
        let mut session_id =
            Int32::value(Local::<Int32>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0).as_int32()));
        let context = Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info));
        let mut context_task_runner = InspectorIsolateData::task_runner(InspectorIsolateData::from_context(context));
        rt::scoped!(VectorWasmType, state = VectorWasmType::new());
        {
            rt::temp!(t, function<*const __policy_storage, *mut InspectorIsolateData>);
            run_sync_task(*BACKEND_RUNNER.p(), {
                function::<*const __policy_storage, *mut InspectorIsolateData>::construct::<
                    UtilsExtensionDisconnectSessionClosure,
                >(
                    t.p(),
                    UtilsExtensionDisconnectSessionClosure {
                        session_id: &raw mut session_id,
                        context_task_runner: &raw mut context_task_runner,
                        state: &raw mut state,
                    },
                );
                t.live()
            });
        }
        ReturnValue::<Value>::set_local::<String>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            to_v8_string_u8(FunctionCallbackInfo::<Value>::get_isolate(info), &raw const state),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsExtensionDisconnectSessionClosure {
    pub session_id: *mut i32,
    pub context_task_runner: *mut *mut TaskRunner,
    pub state: *mut VectorWasmType,
}

impl UtilsExtensionDisconnectSessionClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        {
            rt::temp!(t, VectorWasmType);
            VectorWasmType::assign_move((*this).state, {
                InspectorIsolateData::disconnect_session(
                    t.p(),
                    data,
                    *(*this).session_id,
                    *(*this).context_task_runner,
                );
                t.live()
            });
        }
    }
}

impl UtilsExtension {
    #[inline]
    pub unsafe fn send_message_to_backend(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 2
            || !Value::is_int32(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
            || !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)))
        {
            return;
        }
        {
            rt::temp!(t, VectorU16Allocator);
            rt::temp!(t_2, UniquePtrSendMessageToBackendTask);
            TaskRunner::append(
                *BACKEND_RUNNER.p(),
                UniquePtrTaskRunnerTask::from_unique_ptr::<UniquePtrSendMessageToBackendTask, SendMessageToBackendTask>(
                    {
                        *t_2.p() = make_unique_isolate_send_message_to_backend_task(
                            Int32::value(Local::<Int32>::arrow(
                                &FunctionCallbackInfo::<Value>::index(info, 0).as_int32(),
                            )),
                            {
                                to_vector(
                                    t.p(),
                                    FunctionCallbackInfo::<Value>::get_isolate(info),
                                    FunctionCallbackInfo::<Value>::index(info, 1).as_string(),
                                );
                                t.live()
                            },
                        );
                        t_2.live()
                    },
                ),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsExtensionVtable {
    pub destroy: unsafe fn(*mut UtilsExtension),
    pub delete: unsafe fn(*mut UtilsExtension),
    pub run: unsafe fn(*mut UtilsExtension, *mut Isolate, usize),
}

pub static UTILS_EXTENSION_VTABLE: rt::Const<(rt::VTable<UtilsExtensionVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsExtensionVtable {
        destroy: UtilsExtension::destroy,
        delete: |p0| unsafe {
            UtilsExtension::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: |p0, p1, p2| unsafe { UtilsExtension::run(p0, p1, rt::same_bytes(p2)) },
    },
},));

impl Call<*mut InspectorIsolateData, ()> for UtilsExtensionSchedulePauseOnNextStatementClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        UtilsExtensionSchedulePauseOnNextStatementClosure::call(this, data)
    }
}

impl Call<*mut InspectorIsolateData, ()> for UtilsExtensionCancelPauseOnNextStatementClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        UtilsExtensionCancelPauseOnNextStatementClosure::call(this, data)
    }
}

impl Call<*mut InspectorIsolateData, ()> for UtilsExtensionCreateContextGroupClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        UtilsExtensionCreateContextGroupClosure::call(this, data)
    }
}

impl Call<*mut InspectorIsolateData, ()> for UtilsExtensionResetContextGroupClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        UtilsExtensionResetContextGroupClosure::call(this, data)
    }
}

impl Call<*mut InspectorIsolateData, ()> for UtilsExtensionConnectSessionClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        UtilsExtensionConnectSessionClosure::call(this, data)
    }
}

impl Call<*mut InspectorIsolateData, ()> for UtilsExtensionDisconnectSessionClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        UtilsExtensionDisconnectSessionClosure::call(this, data)
    }
}

pub static BACKEND_RUNNER: rt::Global<*mut TaskRunner> = rt::Global::new(std::ptr::null_mut::<TaskRunner>());

pub unsafe fn strict_access_check(
    accessing_context: Local<Context>,
    accessed_object: Local<Object>,
    data: Local<Value>,
) -> bool {
    check!(accessing_context.base.base.is_empty(), c"accessing_context.IsEmpty()");
    accessing_context.base.base.is_empty()
}

pub unsafe fn strict_access_check_plain(p0: usize, p1: usize, p2: usize) -> bool {
    strict_access_check(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorExtension {
    pub base: SetupGlobalTask,
}

impl InspectorExtension {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: SetupGlobalTask::new() };
        this.base.vptr = &raw const INSPECTOR_EXTENSION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SetupGlobalTask::destroy(this as *mut SetupGlobalTask); }

    #[inline]
    pub unsafe fn run(this: *mut Self, isolate: *mut Isolate, global: Local<ObjectTemplate>) {
        let inspector = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        Template::set(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            Local::<Name>::from_local(to_v8_string(isolate, c"fireContextCreated".as_ptr())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::fire_context_created),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            Local::<Name>::from_local(to_v8_string(isolate, c"fireContextDestroyed".as_ptr())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::fire_context_destroyed),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            Local::<Name>::from_local(to_v8_string(isolate, c"freeContext".as_ptr())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::free_context),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            Local::<Name>::from_local(to_v8_string(isolate, c"addInspectedObject".as_ptr())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::add_inspected_object),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            Local::<Name>::from_local(to_v8_string(isolate, c"setMaxAsyncTaskStacks".as_ptr())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::set_max_async_task_stacks),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            Local::<Name>::from_local(to_v8_string(isolate, c"breakProgram".as_ptr())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::break_program),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            Local::<Name>::from_local(to_v8_string(isolate, c"createObjectWithStrictCheck".as_ptr())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::create_object_with_strict_check),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            Local::<Name>::from_local(to_v8_string(isolate, c"callWithScheduledBreak".as_ptr())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::call_with_scheduled_break),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            Local::<Name>::from_local(to_v8_string(isolate, c"markObjectAsNotInspectable".as_ptr())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::mark_object_as_not_inspectable),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            Local::<Name>::from_local(to_v8_string(isolate, c"createObjectWithNativeDataProperty".as_ptr())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::create_object_with_native_data_property),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            Local::<Name>::from_local(to_v8_string(isolate, c"storeCurrentStackTrace".as_ptr())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::store_current_stack_trace),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            Local::<Name>::from_local(to_v8_string(isolate, c"externalAsyncTaskStarted".as_ptr())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::external_async_task_started),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            Local::<Name>::from_local(to_v8_string(isolate, c"externalAsyncTaskFinished".as_ptr())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::external_async_task_finished),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            Local::<Name>::from_local(to_v8_string(isolate, c"scheduleWithAsyncStack".as_ptr())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::schedule_with_async_stack),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            Local::<Name>::from_local(to_v8_string(isolate, c"setAllowCodeGenerationFromStrings".as_ptr())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::set_allow_code_generation_from_strings),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            Local::<Name>::from_local(to_v8_string(isolate, c"setResourceNamePrefix".as_ptr())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::set_resource_name_prefix),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set(
            Local::<ObjectTemplate>::arrow(&raw const global) as *mut Template,
            Local::<Name>::from_local(to_v8_string(isolate, c"inspector".as_ptr())),
            Local::<Data>::from_local_object_template(inspector),
            NONE,
        );
    }

    #[inline]
    pub unsafe fn fire_context_created(info: *const FunctionCallbackInfo<Value>) {
        let context = Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info));
        let data = InspectorIsolateData::from_context(context);
        InspectorIsolateData::fire_context_created(
            data,
            context,
            InspectorIsolateData::get_context_group_id(data, context),
            StringView::new(),
        );
    }

    #[inline]
    pub unsafe fn fire_context_destroyed(info: *const FunctionCallbackInfo<Value>) {
        let context = Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info));
        let data = InspectorIsolateData::from_context(context);
        InspectorIsolateData::fire_context_destroyed(data, context);
    }

    #[inline]
    pub unsafe fn free_context(info: *const FunctionCallbackInfo<Value>) {
        let context = Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info));
        let data = InspectorIsolateData::from_context(context);
        InspectorIsolateData::free_context(data, context);
    }

    #[inline]
    pub unsafe fn add_inspected_object(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 2
            || !Value::is_int32(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            return;
        }
        let context = Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info));
        let data = InspectorIsolateData::from_context(context);
        InspectorIsolateData::add_inspected_object(
            data,
            Int32::value(Local::<Int32>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0).as_int32())),
            FunctionCallbackInfo::<Value>::index(info, 1),
        );
    }

    #[inline]
    pub unsafe fn set_max_async_task_stacks(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 1
            || !Value::is_int32(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            return;
        }
        InspectorIsolateData::set_max_async_task_stacks_for_test(
            InspectorIsolateData::from_context(Isolate::get_current_context(
                FunctionCallbackInfo::<Value>::get_isolate(info),
            )),
            Int32::value(Local::<Int32>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0).as_int32())),
        );
    }

    #[inline]
    pub unsafe fn break_program(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 2
            || !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
            || !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)))
        {
            return;
        }
        let context = Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info));
        let data = InspectorIsolateData::from_context(context);
        rt::object!(
            VectorU16Allocator,
            reason = to_vector(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                FunctionCallbackInfo::<Value>::index(info, 0).as_string()
            )
        );
        let reason_view =
            StringView::with_characters_u16(VectorU16Allocator::data(reason), VectorU16Allocator::size(reason));
        rt::object!(
            VectorU16Allocator,
            details = to_vector(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                FunctionCallbackInfo::<Value>::index(info, 1).as_string()
            )
        );
        let details_view =
            StringView::with_characters_u16(VectorU16Allocator::data(details), VectorU16Allocator::size(details));
        InspectorIsolateData::break_program(
            data,
            InspectorIsolateData::get_context_group_id(data, context),
            &raw const reason_view,
            &raw const details_view,
        );
    }

    #[inline]
    pub unsafe fn create_object_with_strict_check(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 0 {
            return;
        }
        let templ =
            ObjectTemplate::make(FunctionCallbackInfo::<Value>::get_isolate(info), Local::<FunctionTemplate>::new());
        ObjectTemplate::set_access_check_callback(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            Some(strict_access_check_plain),
            Local::<Value>::new(),
        );
        ReturnValue::<Value>::set_local::<Object>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
                Local::<ObjectTemplate>::arrow(&raw const templ),
                Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info)),
            )),
        );
    }

    #[inline]
    pub unsafe fn call_with_scheduled_break(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 3
            || !Value::is_function(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
            || !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)))
            || !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 2)))
        {
            return;
        }
        rt::object!(
            VectorU16Allocator,
            reason = to_vector(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                FunctionCallbackInfo::<Value>::index(info, 1).as_string()
            )
        );
        let reason_view =
            StringView::with_characters_u16(VectorU16Allocator::data(reason), VectorU16Allocator::size(reason));
        rt::object!(
            VectorU16Allocator,
            details = to_vector(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                FunctionCallbackInfo::<Value>::index(info, 2).as_string()
            )
        );
        let details_view =
            StringView::with_characters_u16(VectorU16Allocator::data(details), VectorU16Allocator::size(details));
        let context = Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info));
        let data = InspectorIsolateData::from_context(context);
        let context_group_id = InspectorIsolateData::get_context_group_id(data, context);
        InspectorIsolateData::schedule_pause_on_next_statement(
            data,
            context_group_id,
            &raw const reason_view,
            &raw const details_view,
        );
        let result = Function::call(
            Local::<Function>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0).as_function()),
            context,
            Local::<Value>::from_local_object(Context::global(Local::<Context>::arrow(&raw const context))),
            0,
            std::ptr::null_mut::<Local<Value>>(),
        );
        InspectorIsolateData::cancel_pause_on_next_statement(data, context_group_id);
    }

    #[inline]
    pub unsafe fn mark_object_as_not_inspectable(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 1
            || !Value::is_object(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            return;
        }
        let object = FunctionCallbackInfo::<Value>::index(info, 0).as_();
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let not_inspectable_private = Private::for_api(isolate, to_v8_string(isolate, c"notInspectable".as_ptr()));
        Maybe::<bool>::to_checked(&Object::set_private(
            Local::<Object>::arrow(&raw const object),
            Isolate::get_current_context(isolate),
            not_inspectable_private,
            Local::<Value>::from_local_boolean(true_(isolate)),
        ));
    }

    #[inline]
    pub unsafe fn create_object_with_native_data_property(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 2
            || !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
            || !Value::is_boolean(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)))
        {
            return;
        }
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        if Boolean::value(Local::<Boolean>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1).as_boolean())) {
            Template::set_native_data_property(
                Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
                Local::<Name>::from_local(Local::<String>::cast(FunctionCallbackInfo::<Value>::index(info, 0))),
                Some(Self::accessor_getter_plain),
                Some(Self::accessor_setter_plain),
                Local::<Data>::new(),
                NONE,
                SideEffectType::HasSideEffect,
                SideEffectType::HasSideEffect,
            );
        } else {
            Template::set_native_data_property(
                Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
                Local::<Name>::from_local(Local::<String>::cast(FunctionCallbackInfo::<Value>::index(info, 0))),
                Some(Self::accessor_getter_plain),
                None,
                Local::<Data>::new(),
                NONE,
                SideEffectType::HasSideEffect,
                SideEffectType::HasSideEffect,
            );
        }
        ReturnValue::<Value>::set_local::<Object>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
                Local::<ObjectTemplate>::arrow(&raw const templ),
                Isolate::get_current_context(isolate),
            )),
        );
    }

    #[inline]
    pub unsafe fn accessor_getter(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        let isolate = PropertyCallbackInfo::<Value>::get_isolate(info);
        Isolate::throw_error::<17, 17>(isolate, rt::literal(b"Getter is called\0"));
    }

    pub unsafe fn accessor_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::accessor_getter(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn accessor_setter(
        property: Local<Name>,
        value: Local<Value>,
        info: *const PropertyCallbackInfo<Boolean>,
    ) {
        let isolate = PropertyCallbackInfo::<Boolean>::get_isolate(info);
        Isolate::throw_error::<17, 17>(isolate, rt::literal(b"Setter is called\0"));
    }

    pub unsafe fn accessor_setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
        Self::accessor_setter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn store_current_stack_trace(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 1
            || !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            return;
        }
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let context = Isolate::get_current_context(isolate);
        let data = InspectorIsolateData::from_context(context);
        rt::object!(
            VectorU16Allocator,
            description = to_vector(isolate, FunctionCallbackInfo::<Value>::index(info, 0).as_string())
        );
        let description_view = StringView::with_characters_u16(
            VectorU16Allocator::data(description),
            VectorU16Allocator::size(description),
        );
        let id = InspectorIsolateData::store_current_stack_trace(data, &raw const description_view);
        let buffer = ArrayBuffer::make_usize(
            isolate,
            size_of::<V8StackTraceId>(),
            BackingStoreInitializationMode::ZeroInitialized,
        );
        V8StackTraceId::assign(
            BackingStore::data(
                rt::scoped(ArrayBufferBase::get_backing_store(
                    Local::<ArrayBuffer>::arrow(&raw const buffer) as *mut ArrayBufferBase
                ))
                .0
                .arrow(),
            ) as *mut V8StackTraceId,
            &raw const id,
        );
        ReturnValue::<Value>::set_local::<ArrayBuffer>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            buffer,
        );
    }

    #[inline]
    pub unsafe fn external_async_task_started(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 1
            || !Value::is_array_buffer(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            return;
        }
        let context = Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info));
        let data = InspectorIsolateData::from_context(context);
        let id = BackingStore::data(
            rt::scoped(ArrayBufferBase::get_backing_store(Local::<ArrayBuffer>::arrow(
                &FunctionCallbackInfo::<Value>::index(info, 0).as_array_buffer(),
            ) as *mut ArrayBufferBase))
            .0
            .arrow(),
        ) as *mut V8StackTraceId;
        InspectorIsolateData::external_async_task_started(data, id);
    }

    #[inline]
    pub unsafe fn external_async_task_finished(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 1
            || !Value::is_array_buffer(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            return;
        }
        let context = Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info));
        let data = InspectorIsolateData::from_context(context);
        let id = BackingStore::data(
            rt::scoped(ArrayBufferBase::get_backing_store(Local::<ArrayBuffer>::arrow(
                &FunctionCallbackInfo::<Value>::index(info, 0).as_array_buffer(),
            ) as *mut ArrayBufferBase))
            .0
            .arrow(),
        ) as *mut V8StackTraceId;
        InspectorIsolateData::external_async_task_finished(data, id);
    }

    #[inline]
    pub unsafe fn schedule_with_async_stack(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 3
            || !Value::is_function(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
            || !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)))
            || !Value::is_boolean(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 2)))
        {
            return;
        }
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let context = Isolate::get_current_context(isolate);
        let data = InspectorIsolateData::from_context(context);
        let context_group_id = InspectorIsolateData::get_context_group_id(data, context);
        let with_empty_stack =
            Boolean::value(Local::<Boolean>::arrow(&FunctionCallbackInfo::<Value>::index(info, 2).as_boolean()));
        if with_empty_stack {
            Context::exit(Local::<Context>::arrow(&raw const context));
        }
        rt::object!(
            VectorU16Allocator,
            task_name = to_vector(isolate, FunctionCallbackInfo::<Value>::index(info, 1).as_string())
        );
        let task_name_view =
            StringView::with_characters_u16(VectorU16Allocator::data(task_name), VectorU16Allocator::size(task_name));
        run_async_task(
            InspectorIsolateData::task_runner(data),
            &raw const task_name_view,
            UniquePtrTaskRunnerTask::from_unique_ptr::<UniquePtrSetTimeoutTask_2, SetTimeoutTask>(
                &mut rt::scoped(make_unique::<SetTimeoutTask>(SetTimeoutTask::new(
                    context_group_id,
                    isolate,
                    Local::<Function>::cast(FunctionCallbackInfo::<Value>::index(info, 0)),
                )))
                .0,
            ),
        );
        if with_empty_stack {
            Context::enter(Local::<Context>::arrow(&raw const context));
        }
    }

    #[inline]
    pub unsafe fn set_allow_code_generation_from_strings(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 1
            || !Value::is_boolean(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            return;
        }
        Context::allow_code_generation_from_strings(
            Local::<Context>::arrow(&Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info))),
            Boolean::value(Local::<Boolean>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0).as_boolean())),
        );
    }

    #[inline]
    pub unsafe fn set_resource_name_prefix(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 1
            || !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            return;
        }
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let context = Isolate::get_current_context(isolate);
        let data = InspectorIsolateData::from_context(context);
        InspectorIsolateData::set_resource_name_prefix(
            data,
            Local::<String>::cast(FunctionCallbackInfo::<Value>::index(info, 0)),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorExtensionVtable {
    pub destroy: unsafe fn(*mut InspectorExtension),
    pub delete: unsafe fn(*mut InspectorExtension),
    pub run: unsafe fn(*mut InspectorExtension, *mut Isolate, usize),
}

pub static INSPECTOR_EXTENSION_VTABLE: rt::Const<(rt::VTable<InspectorExtensionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InspectorExtensionVtable {
            destroy: InspectorExtension::destroy,
            delete: |p0| unsafe {
                InspectorExtension::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0, p1, p2| unsafe { InspectorExtension::run(p0, p1, rt::same_bytes(p2)) },
        },
    },));

pub const MAX_EXECUTION_SECONDS: TimeDelta = TimeDelta { delta: 2000000 };

pub static MAX_EXECUTION_SECONDS_STATIC: rt::Const<TimeDelta> = rt::Const::new(MAX_EXECUTION_SECONDS);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Watchdog {
    pub base: Thread,
    pub semaphore: *mut Semaphore,
}

impl Watchdog {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, semaphore: *mut Semaphore) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"InspectorFuzzerWatchdog".as_ptr(), 0));
        (*this).base.vptr = &raw const WATCHDOG_VTABLE.0.0.slots as *const rt::Table;
        (*this).semaphore = semaphore;
        check!(Thread::start(this as *mut Thread), c"Start()");
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        if Semaphore::wait_for((*this).semaphore, MAX_EXECUTION_SECONDS_STATIC.p()) {
            return;
        }
        for task_runner in rt::values(
            <SmallVector<*mut TaskRunner, 2>>::begin(TASK_RUNNERS.p()),
            <SmallVector<*mut TaskRunner, 2>>::end(TASK_RUNNERS.p()),
        ) {
            TaskRunner::terminate(task_runner);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WatchdogVtable {
    pub destroy: unsafe fn(*mut Watchdog),
    pub delete: unsafe fn(*mut Watchdog),
    pub run: unsafe fn(*mut Watchdog),
    pub notify_started_and_dispatch: unsafe fn(*mut Watchdog),
    pub dispatch: unsafe fn(*mut Watchdog),
}

impl rt::Destroy for Watchdog {
    #[inline(always)]
    unsafe fn destroy(this: *mut Watchdog) { Watchdog::destroy(this) }
}

pub static WATCHDOG_VTABLE: rt::Const<(rt::VTable<WatchdogVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WatchdogVtable {
        destroy: Watchdog::destroy,
        delete: |p0| unsafe {
            Watchdog::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: Watchdog::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

pub unsafe fn fuzz_inspector(data: *const u8, size: usize) {
    rt::object!(ready_semaphore = Semaphore::construct(0));
    rt::scoped!(VectorSetupGlobalTask, frontend_extensions = VectorSetupGlobalTask::new());
    VectorSetupGlobalTask::emplace_back_ptr::<UtilsExtension>(
        &raw mut frontend_extensions,
        &mut rt::new_at(rt::operator_new(size_of::<UtilsExtension>()) as *mut UtilsExtension, UtilsExtension::new()),
    );
    rt::object!(
        frontend_runner = TaskRunner::construct(
            &mut rt::scoped(VectorSetupGlobalTask::new_move(&raw mut frontend_extensions)).0,
            CatchExceptions::SuppressUncaughtExceptions,
            ready_semaphore,
            std::ptr::null_mut::<StartupData>(),
            WithInspector::NoInspector
        )
    );
    Semaphore::wait(ready_semaphore);
    let mut frontend_context_group_id: i32 = 0;
    {
        rt::temp!(t, function<*const __policy_storage, *mut InspectorIsolateData>);
        function::<*const __policy_storage, *mut InspectorIsolateData>::construct::<FuzzInspectorClosure>(
            t.p(),
            FuzzInspectorClosure { frontend_context_group_id: &raw mut frontend_context_group_id },
        );
        run_sync_task(frontend_runner, t.live());
    }
    rt::scoped!(VectorSetupGlobalTask, backend_extensions = VectorSetupGlobalTask::new());
    VectorSetupGlobalTask::emplace_back_ptr::<SetTimeoutExtension>(
        &raw mut backend_extensions,
        &mut rt::new_at(
            rt::operator_new(size_of::<SetTimeoutExtension>()) as *mut SetTimeoutExtension,
            SetTimeoutExtension::new(),
        ),
    );
    VectorSetupGlobalTask::emplace_back_ptr::<InspectorExtension>(
        &raw mut backend_extensions,
        &mut rt::new_at(
            rt::operator_new(size_of::<InspectorExtension>()) as *mut InspectorExtension,
            InspectorExtension::new(),
        ),
    );
    rt::object!(
        backend_runner = TaskRunner::construct(
            &mut rt::scoped(VectorSetupGlobalTask::new_move(&raw mut backend_extensions)).0,
            CatchExceptions::SuppressUncaughtExceptions,
            ready_semaphore,
            std::ptr::null_mut::<StartupData>(),
            WithInspector::WithInspector
        )
    );
    Semaphore::wait(ready_semaphore);
    UtilsExtension::set_backend_task_runner(backend_runner);
    {
        let mut t = rt::room!([*mut TaskRunner; 2]);
        rt::temp!(t_2, SmallVector<*mut TaskRunner, 2>);
        <SmallVector<*mut TaskRunner, 2>>::construct_with_init::<{ INLINE_SIZE_2 }>(
            t_2.p(),
            initializer_list::<*mut TaskRunner> {
                __begin: {
                    t = [frontend_runner, backend_runner];
                    &raw const t
                } as *const *mut TaskRunner,
                __size: 2,
            },
            rt::zeroed!(allocator<*mut TaskRunner>),
        );
        <SmallVector<*mut TaskRunner, 2>>::assign_move::<16, { INLINE_SIZE_2 }>(TASK_RUNNERS.p(), t_2.live());
    }
    rt::object!(watchdog = Watchdog::construct(ready_semaphore));
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, UniquePtrExecuteStringTask);
        <basic_string<i8>>::construct_with_s_and_n(t.p(), data as *const i8, size, rt::zeroed!(allocator<i8>));
        *t_2.p() = make_unique_isolate_execute_string_task_string(t.live(), frontend_context_group_id);
        TaskRunner::append(
            frontend_runner,
            UniquePtrTaskRunnerTask::from_unique_ptr::<UniquePtrExecuteStringTask, ExecuteStringTask>(t_2.live()),
        );
    }
    Thread::join(frontend_runner as *mut Thread);
    Thread::join(backend_runner as *mut Thread);
    Semaphore::signal(ready_semaphore);
    Thread::join(watchdog as *mut Thread);
    // TaskRunners go out of scope here, which causes Isolate teardown and all
    // running background tasks to be properly joined.
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzInspectorClosure {
    pub frontend_context_group_id: *mut i32,
}

impl FuzzInspectorClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        *(*this).frontend_context_group_id = InspectorIsolateData::create_context_group(data);
    }
}

impl Call<*mut InspectorIsolateData, ()> for FuzzInspectorClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) { FuzzInspectorClosure::call(this, data) }
}

#[unsafe(export_name = "LLVMFuzzerInitialize")]
pub unsafe extern "C" fn llvm_fuzzer_initialize_c(p0: *mut i32, p1: *mut *mut *mut i8) -> i32 {
    llvm_fuzzer_initialize_(p0, p1)
}

#[cfg(feature = "v8_simple_inspector_fuzzer")]
pub unsafe fn llvm_fuzzer_initialize(argc: *mut i32, argv: *mut *mut *mut i8) -> i32 {
    FuzzerSupport::initialize_fuzzer_support(argc, argv);
    0
}

#[cfg(feature = "v8_simple_inspector_fuzzer")]
pub unsafe fn llvm_fuzzer_test_one_input(data: *const u8, size: usize) -> i32 {
    fuzz_inspector(data, size);
    0
}
