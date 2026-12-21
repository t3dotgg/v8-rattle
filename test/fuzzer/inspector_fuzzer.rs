// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/inspector-fuzzer.cc

use std::ptr;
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
use crate::include::v8_array_buffer::{ArrayBuffer, BackingStoreInitializationMode};
use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo};
use crate::include::v8_inspector::{StringView, V8EmbedderState, V8StackTraceId};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::{DONT_DELETE, NONE, Object, Private, SideEffectType};
use crate::include::v8_primitive::{Boolean, Integer, Name, true_};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate};
use crate::include::v8_value::Value;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{allocator, default_delete, make_shared_2, make_unique, shared_ptr, unique_ptr};
use crate::lib::optional::optional_2;
use crate::lib::string::string;
use crate::lib::vector::{VectorSetupGlobalTask, vector};
use crate::src::base::logging::check;
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::small_vector::SmallVector;
use crate::src::copies::base::small_vector::INLINE_SIZE_2;
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;
use crate::test_::inspector::frontend_channel::FrontendChannelImpl;
use crate::test_::inspector::isolate_data::{InspectorIsolateData, SetupGlobalTask, WithInspector};
use crate::test_::inspector::task_runner::{CatchExceptions, TaskRunner, TaskRunnerTask};
use crate::test_::inspector::tasks::{
    ExecuteStringTask, SendMessageToBackendTask, SetTimeoutExtension, SetTimeoutTask, run_async_task, run_sync_task,
};
use crate::test_::inspector::utils::{to_bytes, to_v8_string, to_v8_string_u8, to_vector};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::api::api::validate_callback_info_value};

pub static TASK_RUNNERS: rt::Global<SmallVector<Ptr<TaskRunner>, 2>> = rt::Global::zeroed();

pub unsafe fn start_task_runners() {
    TASK_RUNNERS.p().construct();
    rt::at_exit!(TASK_RUNNERS.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsExtension {
    pub base: SetupGlobalTask,
}

rt::derives!(UtilsExtension, base: SetupGlobalTask);

impl UtilsExtension {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: SetupGlobalTask::new() };
        this.vptr = Ptr::new(rt::table!(UTILS_EXTENSION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { SetupGlobalTask::destroy(self); }

    #[inline]
    pub unsafe fn run(&self, isolate: Ptr<Isolate>, global: Local<ObjectTemplate>) {
        let utils = ObjectTemplate::make(isolate, Local::new());
        let set = move |tmpl: Local<ObjectTemplate>, str_: Ptr<i8>, value: Local<Data>| {
            // Do not set {ReadOnly}, because fuzzer inputs might overwrite individual
            // methods, or the whole "utils" global. See the
            // `testing/libfuzzer/fuzzers/generate_v8_inspector_fuzzer_corpus.py` file
            // in chromium.
            tmpl.set(Local::from_local(to_v8_string(isolate, str_)), value, DONT_DELETE);
        };
        set(
            utils,
            c"quit".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::quit_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
        );
        set(
            utils,
            c"compileAndRunWithOrigin".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::compile_and_run_with_origin_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
        );
        set(
            utils,
            c"schedulePauseOnNextStatement".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::schedule_pause_on_next_statement_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
        );
        set(
            utils,
            c"cancelPauseOnNextStatement".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::cancel_pause_on_next_statement_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
        );
        set(
            utils,
            c"createContextGroup".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::create_context_group_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
        );
        set(
            utils,
            c"resetContextGroup".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::reset_context_group_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
        );
        set(
            utils,
            c"connectSession".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::connect_session_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
        );
        set(
            utils,
            c"disconnectSession".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::disconnect_session_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
        );
        set(
            utils,
            c"sendMessageToBackend".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::send_message_to_backend_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
        );
        set(global, c"utils".p(), Local::<Data>::from_local_object_template(utils));
    }

    #[inline]
    pub unsafe fn set_backend_task_runner(runner: Ptr<TaskRunner>) { *BACKEND_RUNNER.p().m() = runner; }

    #[inline]
    pub unsafe fn quit(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        // Only terminate, so not join the threads here, since joining concurrently
        // from multiple threads can be undefined behaviour (see pthread_join).
        for task_runner in rt::values(TASK_RUNNERS.p().begin_mut(), TASK_RUNNERS.p().end_mut()) {
            task_runner.terminate();
        }
    }

    pub unsafe fn quit_plain(p0: *const FunctionCallbackInfo<Value>) { Self::quit(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn compile_and_run_with_origin(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        if info.length() != 6
            || !info.index(0).is_int32()
            || !info.index(1).is_string()
            || !info.index(2).is_string()
            || !info.index(3).is_int32()
            || !info.index(4).is_int32()
            || !info.index(5).is_boolean()
        {
            return;
        }
        rt::temp!(t, vector<u16, allocator<u16>>);
        rt::temp!(t_2, unique_ptr<ExecuteStringTask, default_delete<ExecuteStringTask>>);
        (*BACKEND_RUNNER.p()).append(unique_ptr::<TaskRunnerTask, default_delete<TaskRunnerTask>>::from_unique_ptr::<
            ExecuteStringTask,
        >({
            let a = info.get_isolate();
            let a_2 = info.index(0).as_int32().value();
            to_vector(t.p(), info.get_isolate(), info.index(1).as_string());
            *t_2.p().m() = make_unique(ExecuteStringTask::with_isolate(
                a,
                a_2,
                t.live(),
                info.index(2).as_string(),
                Local::<Integer>::from_local_int32(info.index(3).as_int32()),
                Local::<Integer>::from_local_int32(info.index(4).as_int32()),
                info.index(5).as_boolean(),
                true,
            ));
            t_2.live()
        }));
    }

    pub unsafe fn compile_and_run_with_origin_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::compile_and_run_with_origin(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn schedule_pause_on_next_statement(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        if info.length() != 3 || !info.index(0).is_int32() || !info.index(1).is_string() || !info.index(2).is_string() {
            return;
        }
        rt::object!(vector<u16, allocator<u16>>, reason = to_vector(info.get_isolate(), info.index(1).as_string()));
        rt::object!(vector<u16, allocator<u16>>, details = to_vector(info.get_isolate(), info.index(2).as_string()));
        let context_group_id = info.index(0).as_int32().value();
        run_sync_task(
            *BACKEND_RUNNER.p(),
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut InspectorIsolateData>>(rt::function!(
                    move |data: Ptr<InspectorIsolateData>| {
                        data.schedule_pause_on_next_statement(
                            context_group_id,
                            Ptr::to(&mut StringView::with_characters_u16(reason.data_mut(), reason.size())),
                            Ptr::to(&mut StringView::with_characters_u16(details.data_mut(), details.size())),
                        );
                    }
                ))
                .0,
            ),
        );
    }

    pub unsafe fn schedule_pause_on_next_statement_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::schedule_pause_on_next_statement(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn cancel_pause_on_next_statement(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        if info.length() != 1 || !info.index(0).is_int32() {
            return;
        }
        let context_group_id = info.index(0).as_int32().value();
        run_sync_task(
            *BACKEND_RUNNER.p(),
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut InspectorIsolateData>>(rt::function!(
                    move |data: Ptr<InspectorIsolateData>| {
                        data.cancel_pause_on_next_statement(context_group_id);
                    }
                ))
                .0,
            ),
        );
    }

    pub unsafe fn cancel_pause_on_next_statement_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::cancel_pause_on_next_statement(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn create_context_group(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        if info.length() != 0 {
            return;
        }
        let mut context_group_id: i32 = 0;
        run_sync_task(
            *BACKEND_RUNNER.p(),
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut InspectorIsolateData>>(rt::function!({
                    let context_group_id = context_group_id.p();
                    move |data: Ptr<InspectorIsolateData>| {
                        *context_group_id.m() = data.create_context_group();
                    }
                }))
                .0,
            ),
        );
        Ptr::to(&mut info.get_return_value()).set_local(Integer::make(info.get_isolate(), context_group_id));
    }

    pub unsafe fn create_context_group_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::create_context_group(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn reset_context_group(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        if info.length() != 1 || !info.index(0).is_int32() {
            return;
        }
        let context_group_id = info.index(0).as_int32().value();
        run_sync_task(
            *BACKEND_RUNNER.p(),
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut InspectorIsolateData>>(rt::function!(
                    move |data: Ptr<InspectorIsolateData>| {
                        data.reset_context_group(context_group_id);
                    }
                ))
                .0,
            ),
        );
    }

    pub unsafe fn reset_context_group_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::reset_context_group(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn is_valid_connect_session_args(info: Ptr<FunctionCallbackInfo<Value>>) -> bool {
        if info.length() < 3 || info.length() > 4 {
            return false;
        }
        if !info.index(0).is_int32() || !info.index(1).is_string() || !info.index(2).is_function() {
            return false;
        }
        info.length() == 3 || info.index(3).is_boolean()
    }

    #[inline]
    pub unsafe fn connect_session(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        if !Self::is_valid_connect_session_args(info) {
            return;
        }
        let context = info.get_isolate().get_current_context();
        rt::scoped!(
            shared_ptr<FrontendChannelImpl>,
            channel = make_shared_2::<
                FrontendChannelImpl,
                i32,
                Ptr<Isolate>,
                Local<Function>,
                TaskRunner,
                i32,
                Isolate,
                Local<Function>,
                TaskRunner,
            >(
                InspectorIsolateData::from_context(context).task_runner(),
                InspectorIsolateData::from_context(context).get_context_group_id(context),
                info.get_isolate(),
                info.index(2).as_function()
            )
        );
        rt::object!(vector<u8, allocator<u8>>, state = to_bytes(info.get_isolate(), info.index(1).as_string()));
        let context_group_id = info.index(0).as_int32().value();
        let is_fully_trusted = info.length() == 3 || info.index(3).as_boolean().value();
        let mut session_id = optional_2::<i32>::new();
        run_sync_task(
            *BACKEND_RUNNER.p(),
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut InspectorIsolateData>>(rt::function!({
                    let session_id = session_id.p();
                    let channel = channel.p();
                    move |data: Ptr<InspectorIsolateData>| {
                        *session_id.m() = data.connect_session(
                            context_group_id,
                            Ptr::to(&mut StringView::with_characters(state.data_mut(), state.size())),
                            shared_ptr::from_shared_ptr(channel),
                            is_fully_trusted,
                            Ptr::to(&mut rt::scoped(V8EmbedderState { url_breakpoints: vector::new() }).0),
                        );
                    }
                }))
                .0,
            ),
        );
        if session_id.has_value() {
            Ptr::to(&mut info.get_return_value()).set_local(Integer::make(info.get_isolate(), *session_id.deref_mut()));
        } else {
            info.get_isolate().throw_error::<35, 35>(Ptr::new(rt::literal(b"Unable to connect to context group\0")));
        }
    }

    pub unsafe fn connect_session_plain(p0: *const FunctionCallbackInfo<Value>) { Self::connect_session(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn disconnect_session(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        if info.length() != 1 || !info.index(0).is_int32() {
            return;
        }
        let session_id = info.index(0).as_int32().value();
        let context = info.get_isolate().get_current_context();
        let context_task_runner = InspectorIsolateData::from_context(context).task_runner();
        rt::scoped!(vector<u8, allocator<u8>>, state = vector::<u8, allocator<u8>>::new());
        run_sync_task(
            *BACKEND_RUNNER.p(),
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut InspectorIsolateData>>(rt::function!({
                    let state = state.p();
                    move |data: Ptr<InspectorIsolateData>| {
                        rt::temp!(t, vector<u8, allocator<u8>>);
                        state.assign_move({
                            data.disconnect_session(t.p(), session_id, context_task_runner);
                            t.live()
                        });
                    }
                }))
                .0,
            ),
        );
        Ptr::to(&mut info.get_return_value()).set_local(to_v8_string_u8(info.get_isolate(), state.p()));
    }

    pub unsafe fn disconnect_session_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::disconnect_session(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn send_message_to_backend(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        if info.length() != 2 || !info.index(0).is_int32() || !info.index(1).is_string() {
            return;
        }
        rt::temp!(t, vector<u16, allocator<u16>>);
        rt::temp!(t_2, unique_ptr<SendMessageToBackendTask, default_delete<SendMessageToBackendTask>>);
        (*BACKEND_RUNNER.p()).append(unique_ptr::<TaskRunnerTask, default_delete<TaskRunnerTask>>::from_unique_ptr::<
            SendMessageToBackendTask,
        >({
            let a = info.index(0).as_int32().value();
            to_vector(t.p(), info.get_isolate(), info.index(1).as_string());
            *t_2.p().m() = make_unique(SendMessageToBackendTask::new(a, t.live()));
            t_2.live()
        }));
    }

    pub unsafe fn send_message_to_backend_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::send_message_to_backend(Ptr::new(p0))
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
    type_info: ptr::null(),
    slots: UtilsExtensionVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1, p2| unsafe { (*p0).run(Ptr::new(p1), rt::same_bytes(p2)) },
    },
},));

pub static BACKEND_RUNNER: rt::Global<Ptr<TaskRunner>> = rt::Global::new(Ptr::null());

pub unsafe fn strict_access_check(
    accessing_context: Local<Context>,
    accessed_object: Local<Object>,
    data: Local<Value>,
) -> bool {
    check!(accessing_context.base.is_empty(), c"accessing_context.IsEmpty()");
    accessing_context.base.is_empty()
}

pub unsafe fn strict_access_check_plain(p0: usize, p1: usize, p2: usize) -> bool {
    strict_access_check(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorExtension {
    pub base: SetupGlobalTask,
}

rt::derives!(InspectorExtension, base: SetupGlobalTask);

impl InspectorExtension {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: SetupGlobalTask::new() };
        this.vptr = Ptr::new(rt::table!(INSPECTOR_EXTENSION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { SetupGlobalTask::destroy(self); }

    #[inline]
    pub unsafe fn run(&self, isolate: Ptr<Isolate>, global: Local<ObjectTemplate>) {
        let inspector = ObjectTemplate::make(isolate, Local::new());
        inspector.set(
            Local::from_local(to_v8_string(isolate, c"fireContextCreated".p())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::fire_context_created_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        inspector.set(
            Local::from_local(to_v8_string(isolate, c"fireContextDestroyed".p())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::fire_context_destroyed_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        inspector.set(
            Local::from_local(to_v8_string(isolate, c"freeContext".p())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::free_context_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        inspector.set(
            Local::from_local(to_v8_string(isolate, c"addInspectedObject".p())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::add_inspected_object_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        inspector.set(
            Local::from_local(to_v8_string(isolate, c"setMaxAsyncTaskStacks".p())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::set_max_async_task_stacks_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        inspector.set(
            Local::from_local(to_v8_string(isolate, c"breakProgram".p())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::break_program_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        inspector.set(
            Local::from_local(to_v8_string(isolate, c"createObjectWithStrictCheck".p())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::create_object_with_strict_check_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        inspector.set(
            Local::from_local(to_v8_string(isolate, c"callWithScheduledBreak".p())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::call_with_scheduled_break_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        inspector.set(
            Local::from_local(to_v8_string(isolate, c"markObjectAsNotInspectable".p())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::mark_object_as_not_inspectable_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        inspector.set(
            Local::from_local(to_v8_string(isolate, c"createObjectWithNativeDataProperty".p())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::create_object_with_native_data_property_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        inspector.set(
            Local::from_local(to_v8_string(isolate, c"storeCurrentStackTrace".p())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::store_current_stack_trace_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        inspector.set(
            Local::from_local(to_v8_string(isolate, c"externalAsyncTaskStarted".p())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::external_async_task_started_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        inspector.set(
            Local::from_local(to_v8_string(isolate, c"externalAsyncTaskFinished".p())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::external_async_task_finished_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        inspector.set(
            Local::from_local(to_v8_string(isolate, c"scheduleWithAsyncStack".p())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::schedule_with_async_stack_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        inspector.set(
            Local::from_local(to_v8_string(isolate, c"setAllowCodeGenerationFromStrings".p())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::set_allow_code_generation_from_strings_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        inspector.set(
            Local::from_local(to_v8_string(isolate, c"setResourceNamePrefix".p())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::set_resource_name_prefix_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        global.set(
            Local::from_local(to_v8_string(isolate, c"inspector".p())),
            Local::from_local_object_template(inspector),
            NONE,
        );
    }

    #[inline]
    pub unsafe fn fire_context_created(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let context = info.get_isolate().get_current_context();
        let data = InspectorIsolateData::from_context(context);
        data.fire_context_created(context, data.get_context_group_id(context), StringView::new());
    }

    pub unsafe fn fire_context_created_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::fire_context_created(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn fire_context_destroyed(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let context = info.get_isolate().get_current_context();
        let data = InspectorIsolateData::from_context(context);
        data.fire_context_destroyed(context);
    }

    pub unsafe fn fire_context_destroyed_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::fire_context_destroyed(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn free_context(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let context = info.get_isolate().get_current_context();
        let data = InspectorIsolateData::from_context(context);
        data.free_context(context);
    }

    pub unsafe fn free_context_plain(p0: *const FunctionCallbackInfo<Value>) { Self::free_context(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn add_inspected_object(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        if info.length() != 2 || !info.index(0).is_int32() {
            return;
        }
        let context = info.get_isolate().get_current_context();
        let data = InspectorIsolateData::from_context(context);
        data.add_inspected_object(info.index(0).as_int32().value(), info.index(1));
    }

    pub unsafe fn add_inspected_object_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::add_inspected_object(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn set_max_async_task_stacks(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        if info.length() != 1 || !info.index(0).is_int32() {
            return;
        }
        InspectorIsolateData::from_context(info.get_isolate().get_current_context())
            .set_max_async_task_stacks_for_test(info.index(0).as_int32().value());
    }

    pub unsafe fn set_max_async_task_stacks_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::set_max_async_task_stacks(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn break_program(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        if info.length() != 2 || !info.index(0).is_string() || !info.index(1).is_string() {
            return;
        }
        let context = info.get_isolate().get_current_context();
        let data = InspectorIsolateData::from_context(context);
        rt::object!(vector<u16, allocator<u16>>, reason = to_vector(info.get_isolate(), info.index(0).as_string()));
        let reason_view = StringView::with_characters_u16(reason.data_mut(), reason.size());
        rt::object!(vector<u16, allocator<u16>>, details = to_vector(info.get_isolate(), info.index(1).as_string()));
        let details_view = StringView::with_characters_u16(details.data_mut(), details.size());
        data.break_program(data.get_context_group_id(context), reason_view.p(), details_view.p());
    }

    pub unsafe fn break_program_plain(p0: *const FunctionCallbackInfo<Value>) { Self::break_program(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn create_object_with_strict_check(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        if info.length() != 0 {
            return;
        }
        let templ = ObjectTemplate::make(info.get_isolate(), Local::new());
        templ.set_access_check_callback(Some(strict_access_check_plain), Local::new());
        Ptr::to(&mut info.get_return_value())
            .set_local(Ptr::to(&mut templ.new_instance(info.get_isolate().get_current_context())).to_local_checked());
    }

    pub unsafe fn create_object_with_strict_check_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::create_object_with_strict_check(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn call_with_scheduled_break(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        if info.length() != 3
            || !info.index(0).is_function()
            || !info.index(1).is_string()
            || !info.index(2).is_string()
        {
            return;
        }
        rt::object!(vector<u16, allocator<u16>>, reason = to_vector(info.get_isolate(), info.index(1).as_string()));
        let reason_view = StringView::with_characters_u16(reason.data_mut(), reason.size());
        rt::object!(vector<u16, allocator<u16>>, details = to_vector(info.get_isolate(), info.index(2).as_string()));
        let details_view = StringView::with_characters_u16(details.data_mut(), details.size());
        let context = info.get_isolate().get_current_context();
        let data = InspectorIsolateData::from_context(context);
        let context_group_id = data.get_context_group_id(context);
        data.schedule_pause_on_next_statement(context_group_id, reason_view.p(), details_view.p());
        let result =
            info.index(0).as_function().call(context, Local::from_local_object(context.global()), 0, Ptr::null());
        data.cancel_pause_on_next_statement(context_group_id);
    }

    pub unsafe fn call_with_scheduled_break_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_with_scheduled_break(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn mark_object_as_not_inspectable(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        if info.length() != 1 || !info.index(0).is_object() {
            return;
        }
        let object = info.index(0).as_();
        let isolate = info.get_isolate();
        let not_inspectable_private = Private::for_api(isolate, to_v8_string(isolate, c"notInspectable".p()));
        object
            .set_private(
                isolate.get_current_context(),
                not_inspectable_private,
                Local::from_local_boolean(true_(isolate)),
            )
            .to_checked();
    }

    pub unsafe fn mark_object_as_not_inspectable_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::mark_object_as_not_inspectable(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn create_object_with_native_data_property(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        if info.length() != 2 || !info.index(0).is_string() || !info.index(1).is_boolean() {
            return;
        }
        let isolate = info.get_isolate();
        let templ = ObjectTemplate::make(isolate, Local::new());
        if info.index(1).as_boolean().value() {
            templ.set_native_data_property(
                Local::from_local(Local::cast(info.index(0))),
                Some(Self::accessor_getter_plain),
                Some(Self::accessor_setter_plain),
                Local::new(),
                NONE,
                SideEffectType::HasSideEffect,
                SideEffectType::HasSideEffect,
            );
        } else {
            templ.set_native_data_property(
                Local::from_local(Local::cast(info.index(0))),
                Some(Self::accessor_getter_plain),
                None,
                Local::new(),
                NONE,
                SideEffectType::HasSideEffect,
                SideEffectType::HasSideEffect,
            );
        }
        Ptr::to(&mut info.get_return_value())
            .set_local(Ptr::to(&mut templ.new_instance(isolate.get_current_context())).to_local_checked());
    }

    pub unsafe fn create_object_with_native_data_property_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::create_object_with_native_data_property(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn accessor_getter(property: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
        let isolate = info.get_isolate();
        isolate.throw_error::<17, 17>(Ptr::new(rt::literal(b"Getter is called\0")));
    }

    pub unsafe fn accessor_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::accessor_getter(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn accessor_setter(
        property: Local<Name>,
        value: Local<Value>,
        info: Ptr<PropertyCallbackInfo<Boolean>>,
    ) {
        let isolate = info.get_isolate();
        isolate.throw_error::<17, 17>(Ptr::new(rt::literal(b"Setter is called\0")));
    }

    pub unsafe fn accessor_setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
        Self::accessor_setter(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn store_current_stack_trace(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        if info.length() != 1 || !info.index(0).is_string() {
            return;
        }
        let isolate = info.get_isolate();
        let context = isolate.get_current_context();
        let data = InspectorIsolateData::from_context(context);
        rt::object!(vector<u16, allocator<u16>>, description = to_vector(isolate, info.index(0).as_string()));
        let description_view = StringView::with_characters_u16(description.data_mut(), description.size());
        let id = data.store_current_stack_trace(description_view.p());
        let buffer = ArrayBuffer::make_usize(
            isolate,
            size_of::<V8StackTraceId>(),
            BackingStoreInitializationMode::ZeroInitialized,
        );
        rt::scoped(buffer.get_backing_store()).0.data().cast::<V8StackTraceId>().assign(id.p());
        Ptr::to(&mut info.get_return_value()).set_local(buffer);
    }

    pub unsafe fn store_current_stack_trace_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::store_current_stack_trace(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn external_async_task_started(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        if info.length() != 1 || !info.index(0).is_array_buffer() {
            return;
        }
        let context = info.get_isolate().get_current_context();
        let data = InspectorIsolateData::from_context(context);
        let id = rt::scoped(info.index(0).as_array_buffer().get_backing_store()).0.data().cast::<V8StackTraceId>();
        data.external_async_task_started(id);
    }

    pub unsafe fn external_async_task_started_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::external_async_task_started(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn external_async_task_finished(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        if info.length() != 1 || !info.index(0).is_array_buffer() {
            return;
        }
        let context = info.get_isolate().get_current_context();
        let data = InspectorIsolateData::from_context(context);
        let id = rt::scoped(info.index(0).as_array_buffer().get_backing_store()).0.data().cast::<V8StackTraceId>();
        data.external_async_task_finished(id);
    }

    pub unsafe fn external_async_task_finished_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::external_async_task_finished(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn schedule_with_async_stack(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        if info.length() != 3
            || !info.index(0).is_function()
            || !info.index(1).is_string()
            || !info.index(2).is_boolean()
        {
            return;
        }
        let isolate = info.get_isolate();
        let context = isolate.get_current_context();
        let data = InspectorIsolateData::from_context(context);
        let context_group_id = data.get_context_group_id(context);
        let with_empty_stack = info.index(2).as_boolean().value();
        if with_empty_stack {
            context.exit();
        }
        rt::object!(vector<u16, allocator<u16>>, task_name = to_vector(isolate, info.index(1).as_string()));
        let task_name_view = StringView::with_characters_u16(task_name.data_mut(), task_name.size());
        run_async_task(
            data.task_runner(),
            task_name_view.p(),
            unique_ptr::<TaskRunnerTask, default_delete<TaskRunnerTask>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique::<_, unique_ptr<SetTimeoutTask, default_delete<SetTimeoutTask>>>(
                    SetTimeoutTask::new(context_group_id, isolate, Local::cast(info.index(0))),
                ))
                .0,
            )),
        );
        if with_empty_stack {
            context.enter();
        }
    }

    pub unsafe fn schedule_with_async_stack_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::schedule_with_async_stack(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn set_allow_code_generation_from_strings(info: Ptr<FunctionCallbackInfo<Value>>) {
        if info.length() != 1 || !info.index(0).is_boolean() {
            return;
        }
        info.get_isolate().get_current_context().allow_code_generation_from_strings(info.index(0).as_boolean().value());
    }

    pub unsafe fn set_allow_code_generation_from_strings_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::set_allow_code_generation_from_strings(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn set_resource_name_prefix(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        if info.length() != 1 || !info.index(0).is_string() {
            return;
        }
        let isolate = info.get_isolate();
        let context = isolate.get_current_context();
        let data = InspectorIsolateData::from_context(context);
        data.set_resource_name_prefix(Local::cast(info.index(0)));
    }

    pub unsafe fn set_resource_name_prefix_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::set_resource_name_prefix(Ptr::new(p0))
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
        type_info: ptr::null(),
        slots: InspectorExtensionVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0, p1, p2| unsafe { (*p0).run(Ptr::new(p1), rt::same_bytes(p2)) },
        },
    },));

pub const MAX_EXECUTION_SECONDS: TimeDelta = TimeDelta { delta: 2000000 };

pub static MAX_EXECUTION_SECONDS_STATIC: rt::Const<TimeDelta> = rt::Const::new(MAX_EXECUTION_SECONDS);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Watchdog {
    pub base: Thread,
    pub semaphore: Ptr<Semaphore>,
}

rt::derives!(Watchdog, base: Thread);

impl Watchdog {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, semaphore: Ptr<Semaphore>) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"InspectorFuzzerWatchdog".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(WATCHDOG_VTABLE));
        self.m().semaphore = semaphore;
        check!(self.start(), c"Start()");
    }

    #[inline]
    pub unsafe fn run(&self) {
        if self.semaphore.wait_for(MAX_EXECUTION_SECONDS_STATIC.p()) {
            return;
        }
        for task_runner in rt::values(TASK_RUNNERS.p().begin_mut(), TASK_RUNNERS.p().end_mut()) {
            task_runner.terminate();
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
    unsafe fn destroy(this: *mut Watchdog) { Watchdog::destroy(&*this) }
}

pub static WATCHDOG_VTABLE: rt::Const<(rt::VTable<WatchdogVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WatchdogVtable {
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

pub unsafe fn fuzz_inspector(data: Ptr<u8>, size: usize) {
    rt::object!(ready_semaphore = Semaphore::construct(0));
    rt::scoped!(VectorSetupGlobalTask, frontend_extensions = VectorSetupGlobalTask::new());
    frontend_extensions.emplace_back_with_arg_3::<Ptr<UtilsExtension>, _>(Ptr::to(&mut rt::new_at(
        rt::operator_new(size_of::<UtilsExtension>()).cast::<UtilsExtension>(),
        UtilsExtension::new(),
    )));
    rt::object!(
        frontend_runner = TaskRunner::construct(
            Ptr::to(&mut rt::scoped(VectorSetupGlobalTask::new_move(frontend_extensions.p())).0),
            CatchExceptions::SuppressUncaughtExceptions,
            ready_semaphore,
            Ptr::null(),
            WithInspector::NoInspector
        )
    );
    ready_semaphore.wait();
    let mut frontend_context_group_id: i32 = 0;
    run_sync_task(
        frontend_runner,
        Ptr::to(
            &mut rt::scoped::<function<*const __policy_storage, *mut InspectorIsolateData>>(rt::function!({
                let frontend_context_group_id = frontend_context_group_id.p();
                move |data: Ptr<InspectorIsolateData>| {
                    *frontend_context_group_id.m() = data.create_context_group();
                }
            }))
            .0,
        ),
    );
    rt::scoped!(VectorSetupGlobalTask, backend_extensions = VectorSetupGlobalTask::new());
    backend_extensions.emplace_back_with_arg_3::<Ptr<SetTimeoutExtension>, _>(Ptr::to(&mut rt::new_at(
        rt::operator_new(size_of::<SetTimeoutExtension>()).cast::<SetTimeoutExtension>(),
        SetTimeoutExtension::new(),
    )));
    backend_extensions.emplace_back_with_arg_3::<Ptr<InspectorExtension>, _>(Ptr::to(&mut rt::new_at(
        rt::operator_new(size_of::<InspectorExtension>()).cast::<InspectorExtension>(),
        InspectorExtension::new(),
    )));
    rt::object!(
        backend_runner = TaskRunner::construct(
            Ptr::to(&mut rt::scoped(VectorSetupGlobalTask::new_move(backend_extensions.p())).0),
            CatchExceptions::SuppressUncaughtExceptions,
            ready_semaphore,
            Ptr::null(),
            WithInspector::WithInspector
        )
    );
    ready_semaphore.wait();
    UtilsExtension::set_backend_task_runner(backend_runner);
    {
        let mut t = rt::room!([Ptr<TaskRunner>; 2]);
        rt::object!(
            SmallVector<Ptr<TaskRunner>, 2>,
            t_2 = <SmallVector<Ptr<TaskRunner>, 2>>::construct_with_init::<{ INLINE_SIZE_2 }>(
                initializer_list::<Ptr<TaskRunner>>::of({
                    t = [frontend_runner, backend_runner];
                    t.p().raw()
                }),
                rt::zeroed!(allocator<Ptr<TaskRunner>>)
            )
        );
        TASK_RUNNERS.p().assign_move::<16, { INLINE_SIZE_2 }>(t_2);
    }
    rt::object!(watchdog = Watchdog::construct(ready_semaphore));
    frontend_runner.append(unique_ptr::<TaskRunnerTask, default_delete<TaskRunnerTask>>::from_unique_ptr(Ptr::to(
        &mut rt::scoped(make_unique::<_, unique_ptr<ExecuteStringTask, default_delete<ExecuteStringTask>>>(
            ExecuteStringTask::new(
                Ptr::to(&mut rt::scoped(string::with_value_and_n(data.cast(), size, rt::zeroed!(allocator<i8>))).0),
                frontend_context_group_id,
            ),
        ))
        .0,
    )));
    frontend_runner.join();
    backend_runner.join();
    ready_semaphore.signal();
    watchdog.join();
    // TaskRunners go out of scope here, which causes Isolate teardown and all
    // running background tasks to be properly joined.
}

#[unsafe(export_name = "LLVMFuzzerInitialize")]
pub unsafe extern "C" fn llvm_fuzzer_initialize_c(p0: *mut i32, p1: *mut Ptr<Ptr<i8>>) -> i32 {
    llvm_fuzzer_initialize_(Ptr::new(p0), Ptr::new(p1))
}

#[cfg(feature = "v8_simple_inspector_fuzzer")]
pub unsafe fn llvm_fuzzer_initialize(argc: Ptr<i32>, argv: Ptr<Ptr<Ptr<i8>>>) -> i32 {
    FuzzerSupport::initialize_fuzzer_support(argc, argv);
    0
}

#[cfg(feature = "v8_simple_inspector_fuzzer")]
pub unsafe fn llvm_fuzzer_test_one_input(data: Ptr<u8>, size: usize) -> i32 {
    fuzz_inspector(data, size);
    0
}
