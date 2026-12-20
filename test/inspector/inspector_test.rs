// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/inspector/inspector-test.cc

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::commands::minimize_command::ConstructCopy;
use crate::imports::{fflush, fwrite, setlocale, stderr, stdout, strcmp};
use crate::include::libplatform::libplatform::{IdleTaskSupport, InProcessStackDumping, PriorityMode};
use crate::include::v8_array_buffer::{ArrayBuffer, ArrayBufferBase, BackingStore, BackingStoreInitializationMode};
use crate::include::v8_container::Array;
use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_exception::{Exception, TryCatch};
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo, ReturnValue};
use crate::include::v8_initialization::V8;
use crate::include::v8_inspector::{
    SelectorType, StringView, V8EmbedderState, V8InspectorChannel, V8StackTraceId, V8URLBreakpoint,
};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::{DONT_ENUM, NONE, Object, Private, SideEffectType};
use crate::include::v8_primitive::{
    Boolean, Int32, Integer, Name, NewStringType, Number, String, Symbol, Utf8Value, true_, undefined,
};
use crate::include::v8_snapshot::{FunctionCodeHandling, StartupData};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate, Signature, Template};
use crate::include::v8_value::Value;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::initializer_list::initializer_list;
use crate::lib::list::ListU16;
use crate::lib::memory::{
    UniquePtrExecuteStringTask, UniquePtrExecuteWrappedStringTask, UniquePtrPlatform,
    UniquePtrSendMessageToBackendTask, UniquePtrSetTimeoutTask_2, UniquePtrTaskRunnerTask, UniquePtrTracingController,
    allocator, make_shared_3, make_unique, shared_ptr,
};
use crate::lib::optional::optional;
use crate::lib::string::basic_string;
use crate::lib::vector::{VectorSetupGlobalTask, VectorU16Allocator, VectorV8URLBreakpoint, VectorWasmType};
use crate::src::base::logging::{check, fatal};
use crate::src::base::platform::platform::Thread;
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::small_vector::SmallVector;
use crate::src::builtins::builtins_array_gen::Call;
use crate::src::copies::base::small_vector::INLINE_SIZE_2;
use crate::src::execution::isolate::{disable_embedded_blob_refcounting, free_current_embedded_blob};
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::libplatform::default_platform::new_default_platform;
use crate::src::snapshot::snapshot::create_snapshot_data_blob_internal_for_inspector_test;
use crate::src::utils::utils::read_file;
use crate::test_::common::copies::lib::memory::{
    make_unique_isolate_execute_string_task_isolate, make_unique_isolate_execute_string_task_string,
    make_unique_isolate_execute_wrapped_string_task, make_unique_isolate_send_message_to_backend_task,
};
use crate::test_::inspector::frontend_channel::FrontendChannelImpl;
use crate::test_::inspector::isolate_data::{InspectorIsolateData, SetupGlobalTask, WithInspector};
use crate::test_::inspector::task_runner::{CatchExceptions, TaskRunner};
use crate::test_::inspector::tasks::{
    ExecuteStringTask, ExecuteWrappedStringTask, SendMessageToBackendTask, SetTimeoutExtension, SetTimeoutTask,
    run_async_task, run_simple_async_task, run_sync_task,
};
use crate::test_::inspector::utils::{to_bytes, to_v8_string, to_v8_string_string, to_v8_string_u8, to_vector};

pub static TASK_RUNNERS: rt::Global<SmallVector<*mut TaskRunner, 2>> = rt::Global::zeroed();

pub unsafe fn start_task_runners() {
    <SmallVector<*mut TaskRunner, 2>>::construct_2(TASK_RUNNERS.p());
    rt::at_exit!(TASK_RUNNERS.p());
}

/// Sets global[@@toStringTag] to "global".
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalToStringTagExtension {
    pub base: SetupGlobalTask,
}

impl GlobalToStringTagExtension {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: SetupGlobalTask::new() };
        this.base.vptr = &raw const GLOBAL_TO_STRING_TAG_EXTENSION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SetupGlobalTask::destroy(this as *mut SetupGlobalTask); }

    #[inline]
    pub unsafe fn run(this: *mut Self, isolate: *mut Isolate, global: Local<ObjectTemplate>) {
        Template::set(
            Local::<ObjectTemplate>::arrow(&raw const global) as *mut Template,
            Local::<Name>::from_local_symbol(Symbol::get_to_string_tag(isolate)),
            Local::<Data>::from_local(String::new_from_utf8_literal_with_type::<7, 7>(
                isolate,
                rt::literal(b"global\0"),
                NewStringType::Normal,
            )),
            NONE,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalToStringTagExtensionVtable {
    pub destroy: unsafe fn(*mut GlobalToStringTagExtension),
    pub delete: unsafe fn(*mut GlobalToStringTagExtension),
    pub run: unsafe fn(*mut GlobalToStringTagExtension, *mut Isolate, usize),
}

pub static GLOBAL_TO_STRING_TAG_EXTENSION_VTABLE: rt::Const<(rt::VTable<GlobalToStringTagExtensionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GlobalToStringTagExtensionVtable {
            destroy: GlobalToStringTagExtension::destroy,
            delete: |p0| unsafe {
                GlobalToStringTagExtension::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0, p1, p2| unsafe { GlobalToStringTagExtension::run(p0, p1, rt::same_bytes(p2)) },
        },
    },));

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
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const utils) as *mut Template,
            isolate,
            c"print".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::print),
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
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const utils) as *mut Template,
            isolate,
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
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const utils) as *mut Template,
            isolate,
            c"setlocale".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::setlocale),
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
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const utils) as *mut Template,
            isolate,
            c"read".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::read),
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
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const utils) as *mut Template,
            isolate,
            c"load".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::load),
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
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const utils) as *mut Template,
            isolate,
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
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const utils) as *mut Template,
            isolate,
            c"compileAndRunWrapped".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::compile_and_run_wrapped),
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
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const utils) as *mut Template,
            isolate,
            c"setCurrentTimeMSForTest".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::set_current_time_ms_for_test),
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
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const utils) as *mut Template,
            isolate,
            c"setMemoryInfoForTest".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::set_memory_info_for_test),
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
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const utils) as *mut Template,
            isolate,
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
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const utils) as *mut Template,
            isolate,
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
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const utils) as *mut Template,
            isolate,
            c"stop".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::stop),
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
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const utils) as *mut Template,
            isolate,
            c"setLogConsoleApiMessageCalls".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::set_log_console_api_message_calls),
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
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const utils) as *mut Template,
            isolate,
            c"setAdditionalConsoleApi".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::set_additional_console_api),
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
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const utils) as *mut Template,
            isolate,
            c"setLogMaxAsyncCallStackDepthChanged".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::set_log_max_async_call_stack_depth_changed),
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
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const utils) as *mut Template,
            isolate,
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
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const utils) as *mut Template,
            isolate,
            c"createContext".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::create_context),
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
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const utils) as *mut Template,
            isolate,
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
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const utils) as *mut Template,
            isolate,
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
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const utils) as *mut Template,
            isolate,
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
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const utils) as *mut Template,
            isolate,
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
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const utils) as *mut Template,
            isolate,
            c"interruptForMessages".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::interrupt_for_messages),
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
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const utils) as *mut Template,
            isolate,
            c"waitForDebugger".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::wait_for_debugger),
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
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const global) as *mut Template,
            isolate,
            c"utils".as_ptr(),
            Local::<Data>::from_local_object_template(utils),
            NONE,
        );
    }

    #[inline]
    pub unsafe fn set_backend_task_runner(runner: *mut TaskRunner) { *BACKEND_RUNNER.p() = runner; }

    #[inline]
    pub unsafe fn print(info: *const FunctionCallbackInfo<Value>) {
        let mut i: i32 = 0;
        while i < FunctionCallbackInfo::<Value>::length(info) {
            {
                let _handle_scope = rt::scoped(HandleScope::new(FunctionCallbackInfo::<Value>::get_isolate(info)));
                if i != 0 {
                    rt::printf(c" ".as_ptr(), rt::va!());
                }
                // Explicitly catch potential exceptions in toString().
                rt::object!(try_catch = TryCatch::construct(FunctionCallbackInfo::<Value>::get_isolate(info)));
                let mut arg = FunctionCallbackInfo::<Value>::index(info, i);
                let mut str_obj = Local::<String>::new();
                if Value::is_symbol(Local::<Value>::arrow(&raw const arg)) {
                    arg = Symbol::description(
                        Local::<Symbol>::arrow(&Local::<Symbol>::cast(arg)),
                        FunctionCallbackInfo::<Value>::get_isolate(info),
                    );
                }
                if !MaybeLocal::<String>::to_local(
                    &Value::to_string(
                        Local::<Value>::arrow(&raw const arg),
                        Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info)),
                    ),
                    &raw mut str_obj,
                ) {
                    TryCatch::re_throw(try_catch);
                    return;
                }
                rt::object!(
                    str_ = Utf8Value::construct(
                        FunctionCallbackInfo::<Value>::get_isolate(info),
                        Local::<Value>::from_local(str_obj)
                    )
                );
                let n = fwrite(
                    Utf8Value::deref(str_) as *const rt::c_void,
                    size_of::<i8>(),
                    Utf8Value::length(str_),
                    *stdout.p(),
                );
                if n != Utf8Value::length(str_) {
                    fatal!(c"Error in fwrite\n");
                }
            }
            i += 1;
        }
        rt::printf(c"\n".as_ptr(), rt::va!());
        fflush(*stdout.p());
    }

    #[inline]
    pub unsafe fn quit(info: *const FunctionCallbackInfo<Value>) {
        fflush(*stdout.p());
        fflush(*stderr.p());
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
    pub unsafe fn setlocale(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 1
            || !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            fatal!(c"Internal error: setlocale get one string argument.");
        }
        rt::object!(
            str_ = Utf8Value::construct(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                FunctionCallbackInfo::<Value>::index(info, 1)
            )
        );
        setlocale(1, Utf8Value::deref(str_));
    }

    #[inline]
    pub unsafe fn read_file(isolate: *mut Isolate, name: Local<Value>, chars: *mut basic_string<i8>) -> bool {
        rt::object!(str_ = Utf8Value::construct(isolate, name));
        let mut exists = false;
        rt::object!(
            basic_string<i8>,
            filename = <basic_string<i8>>::construct_with_s_and_n(
                Utf8Value::deref(str_),
                Utf8Value::length(str_),
                rt::zeroed!(allocator<i8>)
            )
        );
        {
            rt::temp!(t, basic_string<i8>);
            read_file(t.p(), <basic_string<i8>>::c_str(filename), &raw mut exists, true);
            <basic_string<i8>>::assign_move(chars, t.live());
        }
        if !exists {
            Isolate::throw_error::<19, 19>(isolate, rt::literal(b"Error reading file\0"));
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn read(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 1
            || !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            fatal!(c"Internal error: read gets one string argument.");
        }
        rt::object!(basic_string<i8>, chars = <basic_string<i8>>::construct());
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        if Self::read_file(isolate, FunctionCallbackInfo::<Value>::index(info, 0), chars) {
            ReturnValue::<Value>::set_local::<String>(
                &mut FunctionCallbackInfo::<Value>::get_return_value(info),
                to_v8_string_string(isolate, chars),
            );
        }
    }

    #[inline]
    pub unsafe fn load(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 1
            || !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            fatal!(c"Internal error: load gets one string argument.");
        }
        rt::object!(basic_string<i8>, chars = <basic_string<i8>>::construct());
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let context = Isolate::get_current_context(isolate);
        let data = InspectorIsolateData::from_context(context);
        let context_group_id = InspectorIsolateData::get_context_group_id(data, context);
        if Self::read_file(isolate, FunctionCallbackInfo::<Value>::index(info, 0), chars) {
            {
                rt::temp!(t, ExecuteStringTask);
                ExecuteStringTask::construct(t.p(), chars, context_group_id);
                ExecuteStringTask::run(t.live(), data);
            }
        }
    }

    #[inline]
    pub unsafe fn compile_and_run_with_origin(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 7
            || !Value::is_int32(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
            || !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)))
            || !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 2)))
            || !Value::is_int32(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 3)))
            || !Value::is_int32(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 4)))
            || !Value::is_boolean(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 5)))
            || !Value::is_boolean(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 6)))
        {
            fatal!(c"Internal error: compileAndRunWithOrigin(context_group_id, source, name, line, column, is_module, evaluate).");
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
                    let p = t.live();
                    let a_3 = FunctionCallbackInfo::<Value>::index(info, 2).as_string();
                    let a_4 = FunctionCallbackInfo::<Value>::index(info, 3).as_int32();
                    let a_5 = FunctionCallbackInfo::<Value>::index(info, 4).as_int32();
                    let a_6 = FunctionCallbackInfo::<Value>::index(info, 5).as_boolean();
                    let a_7 = Boolean::value(Local::<Boolean>::arrow(
                        &FunctionCallbackInfo::<Value>::index(info, 6).as_boolean(),
                    ));
                    *t_2.p() = make_unique_isolate_execute_string_task_isolate(
                        a,
                        a_2,
                        p,
                        a_3,
                        Local::<Integer>::from_local_int32(a_4),
                        Local::<Integer>::from_local_int32(a_5),
                        a_6,
                        a_7,
                    );
                    t_2.live()
                }),
            );
        }
    }

    #[inline]
    pub unsafe fn compile_and_run_wrapped(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 3
            || !Value::is_int32(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
            || !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)))
            || !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 2)))
        {
            fatal!(c"Internal error: compileAndRunWrapped(context_group_id, source, url).");
        }
        {
            rt::temp!(t, VectorU16Allocator);
            rt::temp!(t_2, UniquePtrExecuteWrappedStringTask);
            TaskRunner::append(
                *BACKEND_RUNNER.p(),
                UniquePtrTaskRunnerTask::from_unique_ptr::<UniquePtrExecuteWrappedStringTask, ExecuteWrappedStringTask>(
                    {
                        let a = FunctionCallbackInfo::<Value>::get_isolate(info);
                        let a_2 = Int32::value(Local::<Int32>::arrow(
                            &FunctionCallbackInfo::<Value>::index(info, 0).as_int32(),
                        ));
                        to_vector(
                            t.p(),
                            FunctionCallbackInfo::<Value>::get_isolate(info),
                            FunctionCallbackInfo::<Value>::index(info, 1).as_string(),
                        );
                        *t_2.p() = make_unique_isolate_execute_wrapped_string_task(
                            a,
                            a_2,
                            t.live(),
                            FunctionCallbackInfo::<Value>::index(info, 2).as_string(),
                        );
                        t_2.live()
                    },
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn set_current_time_ms_for_test(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 1
            || !Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            fatal!(c"Internal error: setCurrentTimeMSForTest(time).");
        }
        InspectorIsolateData::set_current_time_ms(
            TaskRunner::data(*BACKEND_RUNNER.p()),
            Number::value(Local::<Number>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0).as_number())),
        );
    }

    #[inline]
    pub unsafe fn set_memory_info_for_test(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 1 {
            fatal!(c"Internal error: setMemoryInfoForTest(value).");
        }
        InspectorIsolateData::set_memory_info(
            TaskRunner::data(*BACKEND_RUNNER.p()),
            FunctionCallbackInfo::<Value>::index(info, 0),
        );
    }

    #[inline]
    pub unsafe fn schedule_pause_on_next_statement(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 3
            || !Value::is_int32(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
            || !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)))
            || !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 2)))
        {
            fatal!(c"Internal error: schedulePauseOnNextStatement(context_group_id, 'reason', 'details').");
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
            fatal!(c"Internal error: cancelPauseOnNextStatement(context_group_id).");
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
    pub unsafe fn stop(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 1
            || !Value::is_int32(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            fatal!(c"Internal error: stop(session_id).");
        }
        let mut session_id =
            Int32::value(Local::<Int32>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0).as_int32()));
        {
            rt::temp!(t, function<*const __policy_storage, *mut InspectorIsolateData>);
            run_sync_task(*BACKEND_RUNNER.p(), {
                function::<*const __policy_storage, *mut InspectorIsolateData>::construct::<StopClosure>(
                    t.p(),
                    StopClosure { session_id: &raw mut session_id },
                );
                t.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StopClosure {
    pub session_id: *mut i32,
}

impl StopClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        InspectorIsolateData::stop(data, *(*this).session_id);
    }
}

impl UtilsExtension {
    #[inline]
    pub unsafe fn set_log_console_api_message_calls(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 1
            || !Value::is_boolean(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            fatal!(c"Internal error: setLogConsoleApiMessageCalls(bool).");
        }
        InspectorIsolateData::set_log_console_api_message_calls(
            TaskRunner::data(*BACKEND_RUNNER.p()),
            Boolean::value(Local::<Boolean>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0).as_boolean())),
        );
    }

    #[inline]
    pub unsafe fn set_log_max_async_call_stack_depth_changed(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 1
            || !Value::is_boolean(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            fatal!(c"Internal error: setLogMaxAsyncCallStackDepthChanged(bool).");
        }
        InspectorIsolateData::set_log_max_async_call_stack_depth_changed(
            TaskRunner::data(*BACKEND_RUNNER.p()),
            Boolean::value(Local::<Boolean>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0).as_boolean())),
        );
    }

    #[inline]
    pub unsafe fn set_additional_console_api(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 1
            || !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            fatal!(c"Internal error: SetAdditionalConsoleApi(string).");
        }
        rt::object!(
            VectorU16Allocator,
            script = to_vector(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                FunctionCallbackInfo::<Value>::index(info, 0).as_string()
            )
        );
        {
            rt::temp!(t, function<*const __policy_storage, *mut InspectorIsolateData>);
            run_sync_task(*BACKEND_RUNNER.p(), {
                function::<*const __policy_storage, *mut InspectorIsolateData>::construct::<
                    SetAdditionalConsoleApiClosure,
                >(t.p(), SetAdditionalConsoleApiClosure { script });
                t.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetAdditionalConsoleApiClosure {
    pub script: *mut VectorU16Allocator,
}

impl SetAdditionalConsoleApiClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        InspectorIsolateData::set_additional_console_api(
            data,
            StringView::with_characters_u16(
                VectorU16Allocator::data((*this).script),
                VectorU16Allocator::size((*this).script),
            ),
        );
    }
}

impl UtilsExtension {
    #[inline]
    pub unsafe fn create_context_group(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 0 {
            fatal!(c"Internal error: createContextGroup().");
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
    pub unsafe fn create_context(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 2 {
            fatal!(c"Internal error: createContext(context, name).");
        }
        let mut context_group_id =
            Int32::value(Local::<Int32>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0).as_int32()));
        rt::object!(
            VectorU16Allocator,
            name = to_vector(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                FunctionCallbackInfo::<Value>::index(info, 1).as_string()
            )
        );
        {
            rt::temp!(t, CreateContextClosure);
            rt::temp!(t_2, function<*const __policy_storage, *mut InspectorIsolateData>);
            run_sync_task(*BACKEND_RUNNER.p(), {
                function::<*const __policy_storage, *mut InspectorIsolateData>::construct_2::<
                    *mut CreateContextClosure,
                    CreateContextClosure,
                >(t_2.p(), {
                    let v = t.p();
                    (*v).context_group_id = &raw mut context_group_id;
                    VectorU16Allocator::construct_copy(&raw mut (*v).name, name);
                    t.live()
                });
                t_2.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateContextClosure {
    pub context_group_id: *mut i32,
    pub name: VectorU16Allocator,
}

impl CreateContextClosure {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self { context_group_id: (*p1).context_group_id, name: VectorU16Allocator::new_move(&raw mut (*p1).name) }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).context_group_id = (*p1).context_group_id;
        VectorU16Allocator::construct_copy(&raw mut (*this).name, &raw const (*p1).name);
    }

    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        check!(
            InspectorIsolateData::create_context(
                data,
                *(*this).context_group_id,
                StringView::with_characters_u16(
                    VectorU16Allocator::data_const(&raw const (*this).name),
                    VectorU16Allocator::size(&raw const (*this).name)
                )
            ),
            c"data->CreateContext( context_group_id, v8_inspector::StringView(name.data(), name.size()))"
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorU16Allocator::destroy(&raw mut (*this).name); }
}

impl rt::Destroy for CreateContextClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateContextClosure) { CreateContextClosure::destroy(this) }
}

impl UtilsExtension {
    #[inline]
    pub unsafe fn reset_context_group(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 1
            || !Value::is_int32(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            fatal!(c"Internal error: resetContextGroup(context_group_id).");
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
        if FunctionCallbackInfo::<Value>::length(info) < 3 || FunctionCallbackInfo::<Value>::length(info) > 5 {
            return false;
        }
        if !Value::is_int32(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
            || !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)))
            || !Value::is_function(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 2)))
        {
            return false;
        }
        if FunctionCallbackInfo::<Value>::length(info) >= 4
            && !Value::is_boolean(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 3)))
            && !Value::is_undefined(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 3)))
        {
            return false;
        }
        if FunctionCallbackInfo::<Value>::length(info) >= 5
            && !Value::is_object(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 4)))
            && !Value::is_undefined(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 4)))
        {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn connect_session(info: *const FunctionCallbackInfo<Value>) {
        if !Self::is_valid_connect_session_args(info) {
            fatal!(c"Internal error: connectionSession(context_group_id, state, dispatch, is_fully_trusted, embedder_state).");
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
        let mut is_fully_trusted = true;
        if FunctionCallbackInfo::<Value>::length(info) >= 4
            && Value::is_boolean(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 3)))
        {
            is_fully_trusted =
                Boolean::value(Local::<Boolean>::arrow(&FunctionCallbackInfo::<Value>::index(info, 3).as_boolean()));
        }
        rt::scoped!(V8EmbedderState, embedder_state = V8EmbedderState::new());
        rt::object!(string_storage = ListU16::construct());
        let get_string_view = UtilsExtensionConnectSessionClosure_2 { string_storage, info };
        if FunctionCallbackInfo::<Value>::length(info) >= 5
            && Value::is_object(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 4)))
        {
            let embedder_state_obj = FunctionCallbackInfo::<Value>::index(info, 4).as_();
            let mut url_bps_val = Local::<Value>::new();
            if MaybeLocal::<Value>::to_local(
                &Object::get(
                    Local::<Object>::arrow(&raw const embedder_state_obj),
                    context,
                    Local::<Value>::from_local(to_v8_string(
                        FunctionCallbackInfo::<Value>::get_isolate(info),
                        c"urlBreakpoints".as_ptr(),
                    )),
                ),
                &raw mut url_bps_val,
            ) && Value::is_array(Local::<Value>::arrow(&raw const url_bps_val))
            {
                let bp_array = url_bps_val.as_array();
                let length = Array::length(Local::<Array>::arrow(&raw const bp_array));
                for i in 0..length {
                    let mut element = Local::<Value>::new();
                    if !MaybeLocal::<Value>::to_local(
                        &Object::get_u32(Local::<Array>::arrow(&raw const bp_array) as *mut Object, context, i),
                        &raw mut element,
                    ) || !Value::is_object(Local::<Value>::arrow(&raw const element))
                    {
                        fatal!(c"Internal error: connectSession urlBreakpoints elements must be objects.");
                    }
                    let bp_obj = element.as_();
                    let mut id_val = Local::<Value>::new();
                    let mut line_val = Local::<Value>::new();
                    let mut col_val = Local::<Value>::new();
                    let mut type_val = Local::<Value>::new();
                    let mut sel_val = Local::<Value>::new();
                    let mut cond_val = Local::<Value>::new();
                    let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
                    if !MaybeLocal::<Value>::to_local(
                        &Object::get(
                            Local::<Object>::arrow(&raw const bp_obj),
                            context,
                            Local::<Value>::from_local(to_v8_string(isolate, c"breakpointId".as_ptr())),
                        ),
                        &raw mut id_val,
                    ) || !MaybeLocal::<Value>::to_local(
                        &Object::get(
                            Local::<Object>::arrow(&raw const bp_obj),
                            context,
                            Local::<Value>::from_local(to_v8_string(isolate, c"lineNumber".as_ptr())),
                        ),
                        &raw mut line_val,
                    ) || !MaybeLocal::<Value>::to_local(
                        &Object::get(
                            Local::<Object>::arrow(&raw const bp_obj),
                            context,
                            Local::<Value>::from_local(to_v8_string(isolate, c"columnNumber".as_ptr())),
                        ),
                        &raw mut col_val,
                    ) || !MaybeLocal::<Value>::to_local(
                        &Object::get(
                            Local::<Object>::arrow(&raw const bp_obj),
                            context,
                            Local::<Value>::from_local(to_v8_string(isolate, c"selectorType".as_ptr())),
                        ),
                        &raw mut type_val,
                    ) || !MaybeLocal::<Value>::to_local(
                        &Object::get(
                            Local::<Object>::arrow(&raw const bp_obj),
                            context,
                            Local::<Value>::from_local(to_v8_string(isolate, c"selector".as_ptr())),
                        ),
                        &raw mut sel_val,
                    ) || !MaybeLocal::<Value>::to_local(
                        &Object::get(
                            Local::<Object>::arrow(&raw const bp_obj),
                            context,
                            Local::<Value>::from_local(to_v8_string(isolate, c"condition".as_ptr())),
                        ),
                        &raw mut cond_val,
                    ) {
                        fatal!(c"Internal error: failed to get breakpoint properties.");
                    }
                    if !Value::is_string(Local::<Value>::arrow(&raw const id_val))
                        || !Value::is_int32(Local::<Value>::arrow(&raw const line_val))
                        || !Value::is_int32(Local::<Value>::arrow(&raw const type_val))
                        || !Value::is_string(Local::<Value>::arrow(&raw const sel_val))
                    {
                        fatal!(c"Internal error: invalid breakpoint properties.");
                    }
                    let mut bp = V8URLBreakpoint::new();
                    bp.breakpoint_id = UtilsExtensionConnectSessionClosure_2::call(&raw const get_string_view, id_val);
                    bp.line_number = Int32::value(Local::<Int32>::arrow(&line_val.as_int32()));
                    if !col_val.base.base.is_empty() && Value::is_int32(Local::<Value>::arrow(&raw const col_val)) {
                        bp.column_number =
                            optional::<i32>::from_v(Int32::value(Local::<Int32>::arrow(&col_val.as_int32())));
                    }
                    let type_int = Int32::value(Local::<Int32>::arrow(&type_val.as_int32()));
                    if type_int == SelectorType::Url as i32 {
                        bp.selector_type = SelectorType::Url;
                    } else if type_int == SelectorType::UrlRegex as i32 {
                        bp.selector_type = SelectorType::UrlRegex;
                    } else if type_int == SelectorType::ScriptHash as i32 {
                        bp.selector_type = SelectorType::ScriptHash;
                    } else {
                        fatal!(c"Internal error: invalid selectorType.");
                    }
                    bp.selector = UtilsExtensionConnectSessionClosure_2::call(&raw const get_string_view, sel_val);
                    bp.condition = UtilsExtensionConnectSessionClosure_2::call(&raw const get_string_view, cond_val);
                    VectorV8URLBreakpoint::push_back_5(&raw mut embedder_state.url_breakpoints, &raw const bp);
                }
            }
        }
        let mut session_id = optional::<i32>::new_2();
        {
            rt::temp!(t, UtilsExtensionConnectSessionClosure);
            rt::temp!(t_2, function<*const __policy_storage, *mut InspectorIsolateData>);
            run_sync_task(*BACKEND_RUNNER.p(), {
                function::<*const __policy_storage, *mut InspectorIsolateData>::construct_2::<
                    *mut UtilsExtensionConnectSessionClosure,
                    UtilsExtensionConnectSessionClosure,
                >(t_2.p(), {
                    *t.p() = UtilsExtensionConnectSessionClosure {
                        context_group_id,
                        session_id: &raw mut session_id,
                        channel: &raw mut channel,
                        state,
                        is_fully_trusted,
                        embedder_state: V8EmbedderState::new_move(&raw mut embedder_state),
                    };
                    t.live()
                });
                t_2.live()
            });
        }
        check!(session_id.base.base.base.base.base.has_value(), c"session_id.has_value()");
        ReturnValue::<Value>::set_local::<Integer>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            Integer::make(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                *optional::<i32>::deref_mut(&raw mut session_id),
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsExtensionConnectSessionClosure_2 {
    pub string_storage: *mut ListU16,
    pub info: *const FunctionCallbackInfo<Value>,
}

impl UtilsExtensionConnectSessionClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, val: Local<Value>) -> StringView {
        if !val.base.base.is_empty() && Value::is_string(Local::<Value>::arrow(&raw const val)) {
            {
                rt::temp!(t, VectorU16Allocator);
                ListU16::push_back_move((*this).string_storage, {
                    to_vector(t.p(), FunctionCallbackInfo::<Value>::get_isolate((*this).info), val.as_string());
                    t.live()
                });
            }
            return StringView::with_characters_u16(
                VectorU16Allocator::data(ListU16::back((*this).string_storage)),
                VectorU16Allocator::size(ListU16::back((*this).string_storage)),
            );
        }
        StringView::new()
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
    pub embedder_state: V8EmbedderState,
}

impl UtilsExtensionConnectSessionClosure {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            context_group_id: (*p1).context_group_id,
            session_id: (*p1).session_id,
            channel: (*p1).channel,
            state: (*p1).state,
            is_fully_trusted: (*p1).is_fully_trusted,
            embedder_state: V8EmbedderState::new_move(&raw mut (*p1).embedder_state),
        }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).context_group_id = (*p1).context_group_id;
        (*this).session_id = (*p1).session_id;
        (*this).channel = (*p1).channel;
        (*this).state = (*p1).state;
        (*this).is_fully_trusted = (*p1).is_fully_trusted;
        V8EmbedderState::construct_copy(&raw mut (*this).embedder_state, &raw const (*p1).embedder_state);
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, data: *mut InspectorIsolateData) {
        *(*this).session_id = InspectorIsolateData::connect_session(
            data,
            (*this).context_group_id,
            &StringView::with_characters(VectorWasmType::data((*this).state), VectorWasmType::size((*this).state)),
            <shared_ptr<V8InspectorChannel>>::from_shared_ptr_move_2::<FrontendChannelImpl>((*this).channel),
            (*this).is_fully_trusted,
            &mut rt::scoped(V8EmbedderState::new_move(&raw mut (*this).embedder_state)).0,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { V8EmbedderState::destroy(&raw mut (*this).embedder_state); }
}

impl rt::Destroy for UtilsExtensionConnectSessionClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut UtilsExtensionConnectSessionClosure) {
        UtilsExtensionConnectSessionClosure::destroy(this)
    }
}

impl UtilsExtension {
    #[inline]
    pub unsafe fn disconnect_session(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 1
            || !Value::is_int32(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            fatal!(c"Internal error: disconnectionSession(session_id).");
        }
        let context = Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info));
        let mut context_task_runner = InspectorIsolateData::task_runner(InspectorIsolateData::from_context(context));
        let mut session_id =
            Int32::value(Local::<Int32>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0).as_int32()));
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
            fatal!(c"Internal error: sendMessageToBackend(session_id, message).");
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

    #[inline]
    pub unsafe fn interrupt_for_messages(info: *const FunctionCallbackInfo<Value>) {
        TaskRunner::interrupt_for_messages(*BACKEND_RUNNER.p());
    }

    #[inline]
    pub unsafe fn wait_for_debugger(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 2
            || !Value::is_int32(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
            || !Value::is_function(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)))
        {
            fatal!(c"Internal error: waitForDebugger(context_group_id, callback).");
        }
        let context_group_id =
            Int32::value(Local::<Int32>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0).as_int32()));
        {
            rt::temp!(t, function<*const __policy_storage, *mut InspectorIsolateData>);
            run_simple_async_task(
                *BACKEND_RUNNER.p(),
                {
                    function::<*const __policy_storage, *mut InspectorIsolateData>::construct::<WaitForDebuggerClosure>(
                        t.p(),
                        WaitForDebuggerClosure { context_group_id },
                    );
                    t.live()
                },
                FunctionCallbackInfo::<Value>::index(info, 1).as_function(),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WaitForDebuggerClosure {
    pub context_group_id: i32,
}

impl WaitForDebuggerClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        InspectorIsolateData::wait_for_debugger(data, (*this).context_group_id);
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

impl Call<*mut InspectorIsolateData, ()> for StopClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) { StopClosure::call(this, data) }
}

impl Call<*mut InspectorIsolateData, ()> for SetAdditionalConsoleApiClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        SetAdditionalConsoleApiClosure::call(this, data)
    }
}

impl Call<*mut InspectorIsolateData, ()> for UtilsExtensionCreateContextGroupClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        UtilsExtensionCreateContextGroupClosure::call(this, data)
    }
}

impl ConstructCopy for CreateContextClosure {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { CreateContextClosure::construct_copy(this, p1) }
}

impl Call<*mut InspectorIsolateData, ()> for CreateContextClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) { CreateContextClosure::call(this, data) }
}

impl Destroy<(), (), (), 0, 0, 0> for CreateContextClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CreateContextClosure::destroy(this) }
}

impl Call<*mut InspectorIsolateData, ()> for UtilsExtensionResetContextGroupClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        UtilsExtensionResetContextGroupClosure::call(this, data)
    }
}

impl ConstructCopy for UtilsExtensionConnectSessionClosure {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        UtilsExtensionConnectSessionClosure::construct_copy(this, p1)
    }
}

impl Destroy<(), (), (), 0, 0, 0> for UtilsExtensionConnectSessionClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { UtilsExtensionConnectSessionClosure::destroy(this) }
}

impl Call<*mut InspectorIsolateData, ()> for UtilsExtensionDisconnectSessionClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        UtilsExtensionDisconnectSessionClosure::call(this, data)
    }
}

impl Call<*mut InspectorIsolateData, ()> for WaitForDebuggerClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) { WaitForDebuggerClosure::call(this, data) }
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
pub struct ConsoleExtension {
    pub base: SetupGlobalTask,
}

impl ConsoleExtension {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: SetupGlobalTask::new() };
        this.base.vptr = &raw const CONSOLE_EXTENSION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SetupGlobalTask::destroy(this as *mut SetupGlobalTask); }

    #[inline]
    pub unsafe fn run(this: *mut Self, isolate: *mut Isolate, global: Local<ObjectTemplate>) {
        let name =
            String::new_from_utf8_literal_with_type::<8, 8>(isolate, rt::literal(b"console\0"), NewStringType::Normal);
        Template::set_native_data_property(
            Local::<ObjectTemplate>::arrow(&raw const global) as *mut Template,
            Local::<Name>::from_local(name),
            Some(Self::console_getter_callback_plain),
            None,
            Local::<Data>::new(),
            DONT_ENUM,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
    }

    #[inline]
    pub unsafe fn console_getter_callback(p1: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        let isolate = PropertyCallbackInfo::<Value>::get_isolate(info);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let context = Isolate::get_current_context(isolate);
        let name =
            String::new_from_utf8_literal_with_type::<8, 8>(isolate, rt::literal(b"console\0"), NewStringType::Normal);
        let console = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&Context::get_extras_binding_object(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(name),
        ))
        .as_();
        ReturnValue::<Value>::set_local::<Object>(&mut PropertyCallbackInfo::<Value>::get_return_value(info), console);
    }

    pub unsafe fn console_getter_callback_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::console_getter_callback(rt::same_bytes(p0), p1)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleExtensionVtable {
    pub destroy: unsafe fn(*mut ConsoleExtension),
    pub delete: unsafe fn(*mut ConsoleExtension),
    pub run: unsafe fn(*mut ConsoleExtension, *mut Isolate, usize),
}

pub static CONSOLE_EXTENSION_VTABLE: rt::Const<(rt::VTable<ConsoleExtensionVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConsoleExtensionVtable {
        destroy: ConsoleExtension::destroy,
        delete: |p0| unsafe {
            ConsoleExtension::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: |p0, p1, p2| unsafe { ConsoleExtension::run(p0, p1, rt::same_bytes(p2)) },
    },
},));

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
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            isolate,
            c"fireContextCreated".as_ptr(),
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
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            isolate,
            c"fireContextDestroyed".as_ptr(),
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
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            isolate,
            c"freeContext".as_ptr(),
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
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            isolate,
            c"addInspectedObject".as_ptr(),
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
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            isolate,
            c"setMaxAsyncTaskStacks".as_ptr(),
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
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            isolate,
            c"dumpAsyncTaskStacksStateForTest".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::dump_async_task_stacks_state_for_test),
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
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            isolate,
            c"breakProgram".as_ptr(),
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
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            isolate,
            c"createObjectWithStrictCheck".as_ptr(),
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
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            isolate,
            c"callWithScheduledBreak".as_ptr(),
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
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            isolate,
            c"markObjectAsNotInspectable".as_ptr(),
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
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            isolate,
            c"createObjectWithNativeDataProperty".as_ptr(),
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
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            isolate,
            c"storeCurrentStackTrace".as_ptr(),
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
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            isolate,
            c"externalAsyncTaskStarted".as_ptr(),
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
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            isolate,
            c"externalAsyncTaskFinished".as_ptr(),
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
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            isolate,
            c"scheduleWithAsyncStack".as_ptr(),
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
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            isolate,
            c"setAllowCodeGenerationFromStrings".as_ptr(),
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
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            isolate,
            c"setResourceNamePrefix".as_ptr(),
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
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            isolate,
            c"newExceptionWithMetaData".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::new_exception_with_meta_data),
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
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            isolate,
            c"callbackForTests".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::callback_for_tests),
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
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            isolate,
            c"runNestedMessageLoop".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::run_nested_message_loop),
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
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const inspector) as *mut Template,
            isolate,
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
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const global) as *mut Template,
            isolate,
            c"inspector".as_ptr(),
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
            fatal!(c"Internal error: addInspectedObject(session_id, object).");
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
            fatal!(c"Internal error: setMaxAsyncTaskStacks(max).");
        }
        InspectorIsolateData::set_max_async_task_stacks_for_test(
            InspectorIsolateData::from_context(Isolate::get_current_context(
                FunctionCallbackInfo::<Value>::get_isolate(info),
            )),
            Int32::value(Local::<Int32>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0).as_int32())),
        );
    }

    #[inline]
    pub unsafe fn dump_async_task_stacks_state_for_test(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 0 {
            fatal!(c"Internal error: dumpAsyncTaskStacksStateForTest().");
        }
        InspectorIsolateData::dump_async_task_stacks_state_for_test(InspectorIsolateData::from_context(
            Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info)),
        ));
    }

    #[inline]
    pub unsafe fn break_program(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 2
            || !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
            || !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)))
        {
            fatal!(c"Internal error: breakProgram('reason', 'details').");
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
            fatal!(c"Internal error: createObjectWithStrictCheck().");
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
            fatal!(c"Internal error: callWithScheduledBreak('reason', 'details').");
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
            fatal!(c"Internal error: markObjectAsNotInspectable(object).");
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
            fatal!(c"Internal error: createObjectWithNativeDataProperty('accessor name', hasSetter)\n");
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
            fatal!(c"Internal error: storeCurrentStackTrace('description')\n");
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
            fatal!(c"Internal error: externalAsyncTaskStarted(id)\n");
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
            fatal!(c"Internal error: externalAsyncTaskFinished(id)\n");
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
            fatal!(c"Internal error: scheduleWithAsyncStack(function, 'task-name', with_empty_stack).");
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
            fatal!(c"Internal error: setAllowCodeGenerationFromStrings(allow).");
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
            fatal!(c"Internal error: setResourceNamePrefix('prefix').");
        }
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let context = Isolate::get_current_context(isolate);
        let data = InspectorIsolateData::from_context(context);
        InspectorIsolateData::set_resource_name_prefix(
            data,
            Local::<String>::cast(FunctionCallbackInfo::<Value>::index(info, 0)),
        );
    }

    #[inline]
    pub unsafe fn new_exception_with_meta_data(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 3
            || !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
            || !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)))
            || !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 2)))
        {
            fatal!(c"Internal error: newExceptionWithMetaData('message', 'key', 'value').");
        }
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let context = Isolate::get_current_context(isolate);
        let data = InspectorIsolateData::from_context(context);
        let error = Exception::error(FunctionCallbackInfo::<Value>::index(info, 0).as_string(), Local::<Value>::new());
        check!(
            InspectorIsolateData::associate_exception_data(
                data,
                error,
                Local::<Name>::from_local(FunctionCallbackInfo::<Value>::index(info, 1).as_string()),
                Local::<Value>::from_local(FunctionCallbackInfo::<Value>::index(info, 2).as_string())
            ),
            c"data->AssociateExceptionData(error, info[1].As<v8::String>(), info[2].As<v8::String>())"
        );
        ReturnValue::<Value>::set_local::<Value>(&mut FunctionCallbackInfo::<Value>::get_return_value(info), error);
    }

    #[inline]
    pub unsafe fn callback_for_tests(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 1
            || !Value::is_function(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            fatal!(c"Internal error: callbackForTests(function).");
        }
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let context = Isolate::get_current_context(isolate);
        let callback = Local::<Function>::cast(FunctionCallbackInfo::<Value>::index(info, 0));
        let mut result = Local::<Value>::new();
        if MaybeLocal::<Value>::to_local(
            &Function::call(
                Local::<Function>::arrow(&raw const callback),
                context,
                Local::<Value>::from_local_primitive(undefined(isolate)),
                0,
                std::ptr::null_mut::<Local<Value>>(),
            ),
            &raw mut result,
        ) {
            ReturnValue::<Value>::set_local::<Value>(
                &mut FunctionCallbackInfo::<Value>::get_return_value(info),
                result,
            );
        }
    }

    #[inline]
    pub unsafe fn run_nested_message_loop(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let context = Isolate::get_current_context(isolate);
        let data = InspectorIsolateData::from_context(context);
        TaskRunner::run_message_loop(InspectorIsolateData::task_runner(data), true);
    }

    #[inline]
    pub unsafe fn disconnect_session(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 1
            || !Value::is_int32(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            fatal!(c"Internal error: disconnectSession(session_id).");
        }
        let context = Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info));
        let data = InspectorIsolateData::from_context(context);
        {
            let mut t = rt::room!(Local<Int32>);
            rt::temp!(t_2, VectorWasmType);
            InspectorIsolateData::disconnect_session(
                t_2.p(),
                data,
                Int32::value(Local::<Int32>::arrow({
                    t = FunctionCallbackInfo::<Value>::index(info, 0).as_int32();
                    &raw const t
                })),
                InspectorIsolateData::task_runner(data),
            );
            t_2.live();
        }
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

pub unsafe fn inspector_test_main(mut argc: i32, argv: *mut *mut i8) -> i32 {
    check!(
        V8::initialize_icu_default_location(*argv.add(0), std::ptr::null::<i8>()),
        c"v8::V8::InitializeICUDefaultLocation(argv[0])"
    );
    rt::scoped!(
        UniquePtrPlatform,
        platform = new_default_platform(
            0,
            IdleTaskSupport::Disabled,
            InProcessStackDumping::Disabled,
            UniquePtrTracingController::new(),
            PriorityMode::DontApply
        )
    );
    V8::initialize_platform(platform.get());
    FlagValue::<*const i8>::overwrite(&raw mut (*V8_FLAGS.p()).flag_processing_mode, c"abort-on-error".as_ptr());
    V8::set_flags_from_command_line(&raw mut argc, argv, true);
    V8::initialize_external_startup_data(*argv.add(0));
    V8::initialize();
    let mut enable_wasm_trap_handler = true;
    let mut i: i32 = 1;
    while i < argc {
        'next: {
            if (*argv.offset(i as isize)).is_null() {
                break 'next;
            }
            if strcmp(*argv.offset(i as isize), c"--wasm-trap-handler".as_ptr()) == 0 {
                enable_wasm_trap_handler = true;
                *argv.offset(i as isize) = std::ptr::null_mut::<i8>();
            } else if strcmp(*argv.offset(i as isize), c"--no-wasm-trap-handler".as_ptr()) == 0 {
                enable_wasm_trap_handler = false;
                *argv.offset(i as isize) = std::ptr::null_mut::<i8>();
            }
        }
        i += 1;
    }
    if enable_wasm_trap_handler {
        // Enable the WebAssembly trap handler in inspector-test to match d8/Chrome.
        V8::enable_web_assembly_trap_handler(true);
    }
    disable_embedded_blob_refcounting();
    rt::object!(ready_semaphore = Semaphore::construct(0));
    let mut startup_data = StartupData { data: std::ptr::null::<i8>(), raw_size: 0 };
    let mut i: i32 = 1;
    while i < argc {
        'next: {
            if (*argv.offset(i as isize)).is_null() {
                break 'next;
            }
            if strcmp(*argv.offset(i as isize), c"--embed".as_ptr()) == 0 {
                let v = i;
                i += 1;
                *argv.offset(v as isize) = std::ptr::null_mut::<i8>();
                rt::printf(c"Embedding script '%s'\n".as_ptr(), rt::va!(*argv.offset(i as isize)));
                startup_data = create_snapshot_data_blob_internal_for_inspector_test(
                    FunctionCodeHandling::Clear,
                    *argv.offset(i as isize),
                );
                *argv.offset(i as isize) = std::ptr::null_mut::<i8>();
            }
        }
        i = i.wrapping_add(1);
    }
    {
        rt::scoped!(VectorSetupGlobalTask, frontend_extensions = VectorSetupGlobalTask::new());
        VectorSetupGlobalTask::emplace_back_ptr::<GlobalToStringTagExtension>(
            &raw mut frontend_extensions,
            &mut rt::new_at(
                rt::operator_new(size_of::<GlobalToStringTagExtension>()) as *mut GlobalToStringTagExtension,
                GlobalToStringTagExtension::new(),
            ),
        );
        VectorSetupGlobalTask::emplace_back_ptr::<UtilsExtension>(
            &raw mut frontend_extensions,
            &mut rt::new_at(
                rt::operator_new(size_of::<UtilsExtension>()) as *mut UtilsExtension,
                UtilsExtension::new(),
            ),
        );
        VectorSetupGlobalTask::emplace_back_ptr::<ConsoleExtension>(
            &raw mut frontend_extensions,
            &mut rt::new_at(
                rt::operator_new(size_of::<ConsoleExtension>()) as *mut ConsoleExtension,
                ConsoleExtension::new(),
            ),
        );
        rt::object!(
            frontend_runner = TaskRunner::construct(
                &mut rt::scoped(VectorSetupGlobalTask::new_move(&raw mut frontend_extensions)).0,
                CatchExceptions::FailOnUncaughtExceptions,
                ready_semaphore,
                if !startup_data.data.is_null() { &raw mut startup_data } else { std::ptr::null_mut::<StartupData>() },
                WithInspector::NoInspector
            )
        );
        Semaphore::wait(ready_semaphore);
        let mut frontend_context_group_id: i32 = 0;
        {
            rt::temp!(t, function<*const __policy_storage, *mut InspectorIsolateData>);
            function::<*const __policy_storage, *mut InspectorIsolateData>::construct::<InspectorTestMainClosure>(
                t.p(),
                InspectorTestMainClosure { frontend_context_group_id: &raw mut frontend_context_group_id },
            );
            run_sync_task(frontend_runner, t.live());
        }
        rt::scoped!(VectorSetupGlobalTask, backend_extensions = VectorSetupGlobalTask::new());
        VectorSetupGlobalTask::emplace_back_ptr::<GlobalToStringTagExtension>(
            &raw mut backend_extensions,
            &mut rt::new_at(
                rt::operator_new(size_of::<GlobalToStringTagExtension>()) as *mut GlobalToStringTagExtension,
                GlobalToStringTagExtension::new(),
            ),
        );
        VectorSetupGlobalTask::emplace_back_ptr::<SetTimeoutExtension>(
            &raw mut backend_extensions,
            &mut rt::new_at(
                rt::operator_new(size_of::<SetTimeoutExtension>()) as *mut SetTimeoutExtension,
                SetTimeoutExtension::new(),
            ),
        );
        VectorSetupGlobalTask::emplace_back_ptr::<ConsoleExtension>(
            &raw mut backend_extensions,
            &mut rt::new_at(
                rt::operator_new(size_of::<ConsoleExtension>()) as *mut ConsoleExtension,
                ConsoleExtension::new(),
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
                CatchExceptions::StandardPropagateUncaughtExceptions,
                ready_semaphore,
                if !startup_data.data.is_null() { &raw mut startup_data } else { std::ptr::null_mut::<StartupData>() },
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
        let mut i: i32 = 1;
        while i < argc {
            'next: {
                // Ignore unknown flags.
                if (*argv.offset(i as isize)).is_null() || *(*argv.offset(i as isize)).add(0) as u8 == b'-' {
                    break 'next;
                }
                let mut exists = false;
                rt::object!(basic_string<i8>, chars = read_file(*argv.offset(i as isize), &raw mut exists, true));
                if !exists {
                    fatal!(c"Internal error: script file doesn't exists: %s\n".as_ptr(), *argv.offset(i as isize));
                }
                TaskRunner::append(
                    frontend_runner,
                    UniquePtrTaskRunnerTask::from_unique_ptr::<UniquePtrExecuteStringTask, ExecuteStringTask>(
                        &mut rt::scoped(make_unique_isolate_execute_string_task_string(
                            chars,
                            frontend_context_group_id,
                        ))
                        .0,
                    ),
                );
            }
            i += 1;
        }
        Thread::join(frontend_runner as *mut Thread);
        Thread::join(backend_runner as *mut Thread);
        if !(startup_data.data as *mut i8).is_null() {
            rt::operator_delete(startup_data.data as *mut rt::c_void);
        }
        // TaskRunners go out of scope here, which causes Isolate teardown and all
        // running background tasks to be properly joined.
    }
    free_current_embedded_blob();
    0
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestMainClosure {
    pub frontend_context_group_id: *mut i32,
}

impl InspectorTestMainClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        *(*this).frontend_context_group_id = InspectorIsolateData::create_context_group(data);
    }
}

impl Call<*mut InspectorIsolateData, ()> for InspectorTestMainClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) { InspectorTestMainClosure::call(this, data) }
}

pub unsafe fn main_(argc: i32, argv: *mut *mut i8) -> i32 { inspector_test_main(argc, argv) }
