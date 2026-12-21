// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/inspector/inspector-test.cc

use std::ptr;
use crate::imports::{fflush, fwrite, setlocale, stderr, stdout, strcmp};
use crate::include::libplatform::libplatform::{IdleTaskSupport, InProcessStackDumping, PriorityMode};
use crate::include::v8_array_buffer::{ArrayBuffer, BackingStoreInitializationMode};
use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_exception::{Exception, TryCatch};
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo};
use crate::include::v8_initialization::V8;
use crate::include::v8_inspector::{SelectorType, StringView, V8EmbedderState, V8StackTraceId, V8URLBreakpoint};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_object::{DONT_ENUM, NONE, Object, Private, SideEffectType};
use crate::include::v8_platform::Platform;
use crate::include::v8_primitive::{Boolean, Integer, Name, NewStringType, String, Symbol, Utf8Value, true_, undefined};
use crate::include::v8_snapshot::{FunctionCodeHandling, StartupData};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate};
use crate::include::v8_value::Value;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::initializer_list::initializer_list;
use crate::lib::list::ListU16;
use crate::lib::memory::{allocator, default_delete, make_shared_2, make_unique, shared_ptr, unique_ptr};
use crate::lib::optional::optional_2;
use crate::lib::string::string;
use crate::lib::vector::{VectorSetupGlobalTask, vector};
use crate::src::base::logging::{check, fatal};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::small_vector::SmallVector;
use crate::src::copies::base::small_vector::INLINE_SIZE_2;
use crate::src::execution::isolate::{disable_embedded_blob_refcounting, free_current_embedded_blob};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::libplatform::default_platform::new_default_platform;
use crate::src::snapshot::snapshot::create_snapshot_data_blob_internal_for_inspector_test;
use crate::src::utils::utils::read_file;
use crate::test_::inspector::frontend_channel::FrontendChannelImpl;
use crate::test_::inspector::isolate_data::{InspectorIsolateData, SetupGlobalTask, WithInspector};
use crate::test_::inspector::task_runner::{CatchExceptions, TaskRunner, TaskRunnerTask};
use crate::test_::inspector::tasks::{
    ExecuteStringTask, ExecuteWrappedStringTask, SendMessageToBackendTask, SetTimeoutExtension, SetTimeoutTask,
    run_async_task, run_simple_async_task, run_sync_task,
};
use crate::test_::inspector::utils::{to_bytes, to_v8_string, to_v8_string_string, to_v8_string_u8, to_vector};
use rt::{Place as _, Ptr, Text as _};

pub static TASK_RUNNERS: rt::Global<SmallVector<Ptr<TaskRunner>, 2>> = rt::Global::zeroed();

pub unsafe fn start_task_runners() {
    TASK_RUNNERS.p().construct();
    rt::at_exit!(TASK_RUNNERS.p());
}

/// Sets global[@@toStringTag] to "global".
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalToStringTagExtension {
    pub base: SetupGlobalTask,
}

rt::derives!(GlobalToStringTagExtension, base: SetupGlobalTask);

impl GlobalToStringTagExtension {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: SetupGlobalTask::new() };
        this.vptr = Ptr::new(rt::table!(GLOBAL_TO_STRING_TAG_EXTENSION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { SetupGlobalTask::destroy(self); }

    #[inline]
    pub unsafe fn run(&self, isolate: Ptr<Isolate>, global: Local<ObjectTemplate>) {
        global.set(
            Local::from_local_symbol(Symbol::get_to_string_tag(isolate)),
            Local::from_local(String::new_from_utf8_literal_with_type::<7, 7>(
                isolate,
                Ptr::new(rt::literal(b"global\0")),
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
        type_info: ptr::null(),
        slots: GlobalToStringTagExtensionVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0, p1, p2| unsafe { (*p0).run(Ptr::new(p1), rt::same_bytes(p2)) },
        },
    },));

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
        utils.set_isolate(
            isolate,
            c"print".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::print_plain),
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
        utils.set_isolate(
            isolate,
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
            NONE,
        );
        utils.set_isolate(
            isolate,
            c"setlocale".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::setlocale_plain),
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
        utils.set_isolate(
            isolate,
            c"read".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::read_plain),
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
        utils.set_isolate(
            isolate,
            c"load".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::load_plain),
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
        utils.set_isolate(
            isolate,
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
            NONE,
        );
        utils.set_isolate(
            isolate,
            c"compileAndRunWrapped".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::compile_and_run_wrapped_plain),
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
        utils.set_isolate(
            isolate,
            c"setCurrentTimeMSForTest".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::set_current_time_ms_for_test_plain),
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
        utils.set_isolate(
            isolate,
            c"setMemoryInfoForTest".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::set_memory_info_for_test_plain),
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
        utils.set_isolate(
            isolate,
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
            NONE,
        );
        utils.set_isolate(
            isolate,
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
            NONE,
        );
        utils.set_isolate(
            isolate,
            c"stop".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::stop_plain),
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
        utils.set_isolate(
            isolate,
            c"setLogConsoleApiMessageCalls".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::set_log_console_api_message_calls_plain),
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
        utils.set_isolate(
            isolate,
            c"setAdditionalConsoleApi".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::set_additional_console_api_plain),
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
        utils.set_isolate(
            isolate,
            c"setLogMaxAsyncCallStackDepthChanged".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::set_log_max_async_call_stack_depth_changed_plain),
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
        utils.set_isolate(
            isolate,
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
            NONE,
        );
        utils.set_isolate(
            isolate,
            c"createContext".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::create_context_plain),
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
        utils.set_isolate(
            isolate,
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
            NONE,
        );
        utils.set_isolate(
            isolate,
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
            NONE,
        );
        utils.set_isolate(
            isolate,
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
            NONE,
        );
        utils.set_isolate(
            isolate,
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
            NONE,
        );
        utils.set_isolate(
            isolate,
            c"interruptForMessages".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::interrupt_for_messages_plain),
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
        utils.set_isolate(
            isolate,
            c"waitForDebugger".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::wait_for_debugger_plain),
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
        global.set_isolate(isolate, c"utils".p(), Local::from_local_object_template(utils), NONE);
    }

    #[inline]
    pub unsafe fn set_backend_task_runner(runner: Ptr<TaskRunner>) { *BACKEND_RUNNER.p().m() = runner; }

    #[inline]
    pub unsafe fn print(info: Ptr<FunctionCallbackInfo<Value>>) {
        let mut i: i32 = 0;
        while i < info.length() {
            {
                let _handle_scope = rt::scoped(HandleScope::new(info.get_isolate()));
                if i != 0 {
                    rt::printf(c" ".p(), rt::va!());
                }
                // Explicitly catch potential exceptions in toString().
                rt::object!(try_catch = TryCatch::construct(info.get_isolate()));
                let mut arg = info.index(i);
                let mut str_obj = Local::<String>::new();
                if arg.is_symbol() {
                    arg = Local::<Symbol>::cast(arg).description(info.get_isolate());
                }
                if !arg.to_string(info.get_isolate().get_current_context()).to_local(str_obj.p()) {
                    try_catch.re_throw();
                    return;
                }
                rt::object!(str_ = Utf8Value::construct(info.get_isolate(), Local::from_local(str_obj)));
                let n = fwrite(
                    (*str_).deref_mut().raw() as *const rt::c_void,
                    size_of::<i8>(),
                    str_.length(),
                    (*stdout.p()).raw(),
                );
                if n != str_.length() {
                    fatal!(c"Error in fwrite\n");
                }
            }
            i += 1;
        }
        rt::printf(c"\n".p(), rt::va!());
        fflush((*stdout.p()).raw());
    }

    pub unsafe fn print_plain(p0: *const FunctionCallbackInfo<Value>) { Self::print(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn quit(info: Ptr<FunctionCallbackInfo<Value>>) {
        fflush((*stdout.p()).raw());
        fflush((*stderr.p()).raw());
        // Only terminate, so not join the threads here, since joining concurrently
        // from multiple threads can be undefined behaviour (see pthread_join).
        for task_runner in rt::values(TASK_RUNNERS.p().begin_mut(), TASK_RUNNERS.p().end_mut()) {
            task_runner.terminate();
        }
    }

    pub unsafe fn quit_plain(p0: *const FunctionCallbackInfo<Value>) { Self::quit(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn setlocale(info: Ptr<FunctionCallbackInfo<Value>>) {
        if info.length() != 1 || !info.index(0).is_string() {
            fatal!(c"Internal error: setlocale get one string argument.");
        }
        rt::object!(str_ = Utf8Value::construct(info.get_isolate(), info.index(1)));
        setlocale(1, (*str_).deref_mut().raw());
    }

    pub unsafe fn setlocale_plain(p0: *const FunctionCallbackInfo<Value>) { Self::setlocale(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn read_file(isolate: Ptr<Isolate>, name: Local<Value>, chars: Ptr<string>) -> bool {
        rt::object!(str_ = Utf8Value::construct(isolate, name));
        let mut exists = false;
        rt::scoped!(
            string,
            filename = string::with_value_and_n((*str_).deref_mut(), str_.length(), rt::zeroed!(allocator<i8>))
        );
        {
            rt::object!(string, t = read_file(filename.c_str(), exists.p(), true));
            chars.assign_move(t);
        }
        if !exists {
            isolate.throw_error::<19, 19>(Ptr::new(rt::literal(b"Error reading file\0")));
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn read(info: Ptr<FunctionCallbackInfo<Value>>) {
        if info.length() != 1 || !info.index(0).is_string() {
            fatal!(c"Internal error: read gets one string argument.");
        }
        rt::scoped!(string, chars = string::new());
        let isolate = info.get_isolate();
        if Self::read_file(isolate, info.index(0), chars.p()) {
            Ptr::to(&mut info.get_return_value()).set_local(to_v8_string_string(isolate, chars.p()));
        }
    }

    pub unsafe fn read_plain(p0: *const FunctionCallbackInfo<Value>) { Self::read(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn load(info: Ptr<FunctionCallbackInfo<Value>>) {
        if info.length() != 1 || !info.index(0).is_string() {
            fatal!(c"Internal error: load gets one string argument.");
        }
        rt::scoped!(string, chars = string::new());
        let isolate = info.get_isolate();
        let context = isolate.get_current_context();
        let data = InspectorIsolateData::from_context(context);
        let context_group_id = data.get_context_group_id(context);
        if Self::read_file(isolate, info.index(0), chars.p()) {
            Ptr::to(&mut rt::scoped(ExecuteStringTask::new(chars.p(), context_group_id)).0).run(data);
        }
    }

    pub unsafe fn load_plain(p0: *const FunctionCallbackInfo<Value>) { Self::load(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn compile_and_run_with_origin(info: Ptr<FunctionCallbackInfo<Value>>) {
        if info.length() != 7
            || !info.index(0).is_int32()
            || !info.index(1).is_string()
            || !info.index(2).is_string()
            || !info.index(3).is_int32()
            || !info.index(4).is_int32()
            || !info.index(5).is_boolean()
            || !info.index(6).is_boolean()
        {
            fatal!(c"Internal error: compileAndRunWithOrigin(context_group_id, source, name, line, column, is_module, evaluate).");
        }
        rt::temp!(t, vector<u16, allocator<u16>>);
        rt::temp!(t_2, unique_ptr<ExecuteStringTask, default_delete<ExecuteStringTask>>);
        (*BACKEND_RUNNER.p()).append(unique_ptr::<TaskRunnerTask, default_delete<TaskRunnerTask>>::from_unique_ptr::<
            ExecuteStringTask,
        >({
            let a = info.get_isolate();
            let a_2 = info.index(0).as_int32().value();
            to_vector(t.p(), info.get_isolate(), info.index(1).as_string());
            let p = t.live();
            let a_3 = info.index(2).as_string();
            let a_4 = info.index(3).as_int32();
            let a_5 = info.index(4).as_int32();
            let a_6 = info.index(5).as_boolean();
            let a_7 = info.index(6).as_boolean().value();
            *t_2.p().m() = make_unique(ExecuteStringTask::with_isolate(
                a,
                a_2,
                p,
                a_3,
                Local::<Integer>::from_local_int32(a_4),
                Local::<Integer>::from_local_int32(a_5),
                a_6,
                a_7,
            ));
            t_2.live()
        }));
    }

    pub unsafe fn compile_and_run_with_origin_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::compile_and_run_with_origin(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn compile_and_run_wrapped(info: Ptr<FunctionCallbackInfo<Value>>) {
        if info.length() != 3 || !info.index(0).is_int32() || !info.index(1).is_string() || !info.index(2).is_string() {
            fatal!(c"Internal error: compileAndRunWrapped(context_group_id, source, url).");
        }
        rt::temp!(t, vector<u16, allocator<u16>>);
        rt::temp!(t_2, unique_ptr<ExecuteWrappedStringTask, default_delete<ExecuteWrappedStringTask>>);
        (*BACKEND_RUNNER.p()).append(unique_ptr::<TaskRunnerTask, default_delete<TaskRunnerTask>>::from_unique_ptr::<
            ExecuteWrappedStringTask,
        >({
            let a = info.get_isolate();
            let a_2 = info.index(0).as_int32().value();
            to_vector(t.p(), info.get_isolate(), info.index(1).as_string());
            *t_2.p().m() = make_unique(ExecuteWrappedStringTask::new(a, a_2, t.live(), info.index(2).as_string()));
            t_2.live()
        }));
    }

    pub unsafe fn compile_and_run_wrapped_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::compile_and_run_wrapped(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn set_current_time_ms_for_test(info: Ptr<FunctionCallbackInfo<Value>>) {
        if info.length() != 1 || !info.index(0).is_number() {
            fatal!(c"Internal error: setCurrentTimeMSForTest(time).");
        }
        (*BACKEND_RUNNER.p()).data().set_current_time_ms(info.index(0).as_number().value());
    }

    pub unsafe fn set_current_time_ms_for_test_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::set_current_time_ms_for_test(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn set_memory_info_for_test(info: Ptr<FunctionCallbackInfo<Value>>) {
        if info.length() != 1 {
            fatal!(c"Internal error: setMemoryInfoForTest(value).");
        }
        (*BACKEND_RUNNER.p()).data().set_memory_info(info.index(0));
    }

    pub unsafe fn set_memory_info_for_test_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::set_memory_info_for_test(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn schedule_pause_on_next_statement(info: Ptr<FunctionCallbackInfo<Value>>) {
        if info.length() != 3 || !info.index(0).is_int32() || !info.index(1).is_string() || !info.index(2).is_string() {
            fatal!(c"Internal error: schedulePauseOnNextStatement(context_group_id, 'reason', 'details').");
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
        if info.length() != 1 || !info.index(0).is_int32() {
            fatal!(c"Internal error: cancelPauseOnNextStatement(context_group_id).");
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
    pub unsafe fn stop(info: Ptr<FunctionCallbackInfo<Value>>) {
        if info.length() != 1 || !info.index(0).is_int32() {
            fatal!(c"Internal error: stop(session_id).");
        }
        let session_id = info.index(0).as_int32().value();
        run_sync_task(
            *BACKEND_RUNNER.p(),
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut InspectorIsolateData>>(rt::function!(
                    move |data: Ptr<InspectorIsolateData>| {
                        data.stop(session_id);
                    }
                ))
                .0,
            ),
        );
    }

    pub unsafe fn stop_plain(p0: *const FunctionCallbackInfo<Value>) { Self::stop(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn set_log_console_api_message_calls(info: Ptr<FunctionCallbackInfo<Value>>) {
        if info.length() != 1 || !info.index(0).is_boolean() {
            fatal!(c"Internal error: setLogConsoleApiMessageCalls(bool).");
        }
        (*BACKEND_RUNNER.p()).data().set_log_console_api_message_calls(info.index(0).as_boolean().value());
    }

    pub unsafe fn set_log_console_api_message_calls_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::set_log_console_api_message_calls(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn set_log_max_async_call_stack_depth_changed(info: Ptr<FunctionCallbackInfo<Value>>) {
        if info.length() != 1 || !info.index(0).is_boolean() {
            fatal!(c"Internal error: setLogMaxAsyncCallStackDepthChanged(bool).");
        }
        (*BACKEND_RUNNER.p()).data().set_log_max_async_call_stack_depth_changed(info.index(0).as_boolean().value());
    }

    pub unsafe fn set_log_max_async_call_stack_depth_changed_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::set_log_max_async_call_stack_depth_changed(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn set_additional_console_api(info: Ptr<FunctionCallbackInfo<Value>>) {
        if info.length() != 1 || !info.index(0).is_string() {
            fatal!(c"Internal error: SetAdditionalConsoleApi(string).");
        }
        rt::object!(vector<u16, allocator<u16>>, script = to_vector(info.get_isolate(), info.index(0).as_string()));
        run_sync_task(
            *BACKEND_RUNNER.p(),
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut InspectorIsolateData>>(rt::function!(
                    move |data: Ptr<InspectorIsolateData>| {
                        data.set_additional_console_api(StringView::with_characters_u16(
                            script.data_mut(),
                            script.size(),
                        ));
                    }
                ))
                .0,
            ),
        );
    }

    pub unsafe fn set_additional_console_api_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::set_additional_console_api(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn create_context_group(info: Ptr<FunctionCallbackInfo<Value>>) {
        if info.length() != 0 {
            fatal!(c"Internal error: createContextGroup().");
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
    pub unsafe fn create_context(info: Ptr<FunctionCallbackInfo<Value>>) {
        if info.length() != 2 {
            fatal!(c"Internal error: createContext(context, name).");
        }
        let mut context_group_id = info.index(0).as_int32().value();
        rt::object!(vector<u16, allocator<u16>>, name = to_vector(info.get_isolate(), info.index(1).as_string()));
        let a = *BACKEND_RUNNER.p();
        rt::scoped!(
            CreateContextClosure,
            t = CreateContextClosure { context_group_id: context_group_id.p(), name: vector::new_copy(name) }
        );
        rt::object!(
            function<*const __policy_storage, *mut InspectorIsolateData>,
            t_2 = function::<*const __policy_storage, *mut InspectorIsolateData>::construct_2::<
                CreateContextClosure,
                Ptr<CreateContextClosure>,
            >(t.p())
        );
        run_sync_task(a, t_2);
    }

    pub unsafe fn create_context_plain(p0: *const FunctionCallbackInfo<Value>) { Self::create_context(Ptr::new(p0)) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateContextClosure {
    pub context_group_id: Ptr<i32>,
    pub name: vector<u16, allocator<u16>>,
}

impl CreateContextClosure {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { context_group_id: other.context_group_id, name: vector::new_copy(other.name.p()) }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { context_group_id: other.context_group_id, name: vector::new_move(other.name.p()) }
    }

    #[inline]
    pub unsafe fn call(&self, data: Ptr<InspectorIsolateData>) {
        check!(
            data.create_context(
                *self.context_group_id,
                StringView::with_characters_u16(self.name.data(), self.name.size())
            ),
            c"data->CreateContext( context_group_id, v8_inspector::StringView(name.data(), name.size()))"
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.name.destroy(); }
}

impl rt::Destroy for CreateContextClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateContextClosure) { CreateContextClosure::destroy(&*this) }
}

impl UtilsExtension {
    #[inline]
    pub unsafe fn reset_context_group(info: Ptr<FunctionCallbackInfo<Value>>) {
        if info.length() != 1 || !info.index(0).is_int32() {
            fatal!(c"Internal error: resetContextGroup(context_group_id).");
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
        if info.length() < 3 || info.length() > 5 {
            return false;
        }
        if !info.index(0).is_int32() || !info.index(1).is_string() || !info.index(2).is_function() {
            return false;
        }
        if info.length() >= 4 && !info.index(3).is_boolean() && !info.index(3).is_undefined() {
            return false;
        }
        if info.length() >= 5 && !info.index(4).is_object() && !info.index(4).is_undefined() {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn connect_session(info: Ptr<FunctionCallbackInfo<Value>>) {
        if !Self::is_valid_connect_session_args(info) {
            fatal!(c"Internal error: connectionSession(context_group_id, state, dispatch, is_fully_trusted, embedder_state).");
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
        let mut is_fully_trusted = true;
        if info.length() >= 4 && info.index(3).is_boolean() {
            is_fully_trusted = info.index(3).as_boolean().value();
        }
        rt::scoped!(V8EmbedderState, embedder_state = V8EmbedderState::new());
        rt::object!(string_storage = ListU16::construct());
        let get_string_view = move |val: Local<Value>| -> StringView {
            if !val.base.is_empty() && val.is_string() {
                {
                    rt::object!(vector<u16, allocator<u16>>, t = to_vector(info.get_isolate(), val.as_string()));
                    string_storage.push_back(t);
                }
                return StringView::with_characters_u16(
                    string_storage.back_mut().data_mut(),
                    string_storage.back_mut().size(),
                );
            }
            StringView::new()
        };
        if info.length() >= 5 && info.index(4).is_object() {
            let embedder_state_obj = info.index(4).as_();
            let mut url_bps_val = Local::<Value>::new();
            if embedder_state_obj
                .get(context, Local::from_local(to_v8_string(info.get_isolate(), c"urlBreakpoints".p())))
                .to_local(url_bps_val.p())
                && url_bps_val.is_array()
            {
                let bp_array = url_bps_val.as_array_();
                let length = bp_array.length();
                for i in 0..length {
                    let mut element = Local::<Value>::new();
                    if !bp_array.get_u32(context, i).to_local(element.p()) || !element.is_object() {
                        fatal!(c"Internal error: connectSession urlBreakpoints elements must be objects.");
                    }
                    let bp_obj = element.as_();
                    let mut id_val = Local::<Value>::new();
                    let mut line_val = Local::<Value>::new();
                    let mut col_val = Local::<Value>::new();
                    let mut type_val = Local::<Value>::new();
                    let mut sel_val = Local::<Value>::new();
                    let mut cond_val = Local::<Value>::new();
                    let isolate = info.get_isolate();
                    if !bp_obj
                        .get(context, Local::from_local(to_v8_string(isolate, c"breakpointId".p())))
                        .to_local(id_val.p())
                        || !bp_obj
                            .get(context, Local::from_local(to_v8_string(isolate, c"lineNumber".p())))
                            .to_local(line_val.p())
                        || !bp_obj
                            .get(context, Local::from_local(to_v8_string(isolate, c"columnNumber".p())))
                            .to_local(col_val.p())
                        || !bp_obj
                            .get(context, Local::from_local(to_v8_string(isolate, c"selectorType".p())))
                            .to_local(type_val.p())
                        || !bp_obj
                            .get(context, Local::from_local(to_v8_string(isolate, c"selector".p())))
                            .to_local(sel_val.p())
                        || !bp_obj
                            .get(context, Local::from_local(to_v8_string(isolate, c"condition".p())))
                            .to_local(cond_val.p())
                    {
                        fatal!(c"Internal error: failed to get breakpoint properties.");
                    }
                    if !id_val.is_string() || !line_val.is_int32() || !type_val.is_int32() || !sel_val.is_string() {
                        fatal!(c"Internal error: invalid breakpoint properties.");
                    }
                    let mut bp = V8URLBreakpoint::new();
                    bp.breakpoint_id = get_string_view(id_val);
                    bp.line_number = line_val.as_int32().value();
                    if !col_val.base.is_empty() && col_val.is_int32() {
                        bp.column_number = optional_2::from_value(col_val.as_int32().value());
                    }
                    let type_int = type_val.as_int32().value();
                    if type_int == SelectorType::Url as i32 {
                        bp.selector_type = SelectorType::Url;
                    } else if type_int == SelectorType::UrlRegex as i32 {
                        bp.selector_type = SelectorType::UrlRegex;
                    } else if type_int == SelectorType::ScriptHash as i32 {
                        bp.selector_type = SelectorType::ScriptHash;
                    } else {
                        fatal!(c"Internal error: invalid selectorType.");
                    }
                    bp.selector = get_string_view(sel_val);
                    bp.condition = get_string_view(cond_val);
                    embedder_state.url_breakpoints.push_back_copy_3(bp.p());
                }
            }
        }
        let mut session_id = optional_2::<i32>::new();
        {
            let a = *BACKEND_RUNNER.p();
            rt::scoped!(
                ConnectSessionClosure,
                t = ConnectSessionClosure {
                    context_group_id,
                    session_id: session_id.p(),
                    channel: channel.p(),
                    state,
                    is_fully_trusted,
                    embedder_state: V8EmbedderState::new_move(embedder_state.p())
                }
            );
            rt::object!(
                function<*const __policy_storage, *mut InspectorIsolateData>,
                t_2 = function::<*const __policy_storage, *mut InspectorIsolateData>::construct_2::<
                    ConnectSessionClosure,
                    Ptr<ConnectSessionClosure>,
                >(t.p())
            );
            run_sync_task(a, t_2);
        }
        check!(session_id.has_value(), c"session_id.has_value()");
        Ptr::to(&mut info.get_return_value()).set_local(Integer::make(info.get_isolate(), *session_id.deref_mut()));
    }

    pub unsafe fn connect_session_plain(p0: *const FunctionCallbackInfo<Value>) { Self::connect_session(Ptr::new(p0)) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConnectSessionClosure {
    pub context_group_id: i32,
    pub session_id: Ptr<optional_2<i32>>,
    pub channel: Ptr<shared_ptr<FrontendChannelImpl>>,
    pub state: Ptr<vector<u8, allocator<u8>>>,
    pub is_fully_trusted: bool,
    pub embedder_state: V8EmbedderState,
}

impl ConnectSessionClosure {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            context_group_id: other.context_group_id,
            session_id: other.session_id,
            channel: other.channel,
            state: other.state,
            is_fully_trusted: other.is_fully_trusted,
            embedder_state: V8EmbedderState::new_move(other.embedder_state.p()),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            context_group_id: other.context_group_id,
            session_id: other.session_id,
            channel: other.channel,
            state: other.state,
            is_fully_trusted: other.is_fully_trusted,
            embedder_state: V8EmbedderState::new_copy(other.embedder_state.p()),
        }
    }

    #[inline]
    pub unsafe fn call(&self, data: Ptr<InspectorIsolateData>) {
        *self.session_id.m() = data.connect_session(
            self.context_group_id,
            Ptr::to(&mut StringView::with_characters(self.state.data_mut(), self.state.size())),
            shared_ptr::from_shared_ptr(self.channel),
            self.is_fully_trusted,
            Ptr::to(&mut rt::scoped(V8EmbedderState::new_move(self.embedder_state.p())).0),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.embedder_state.destroy(); }
}

impl rt::Destroy for ConnectSessionClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConnectSessionClosure) { ConnectSessionClosure::destroy(&*this) }
}

impl UtilsExtension {
    #[inline]
    pub unsafe fn disconnect_session(info: Ptr<FunctionCallbackInfo<Value>>) {
        if info.length() != 1 || !info.index(0).is_int32() {
            fatal!(c"Internal error: disconnectionSession(session_id).");
        }
        let context = info.get_isolate().get_current_context();
        let context_task_runner = InspectorIsolateData::from_context(context).task_runner();
        let session_id = info.index(0).as_int32().value();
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
        if info.length() != 2 || !info.index(0).is_int32() || !info.index(1).is_string() {
            fatal!(c"Internal error: sendMessageToBackend(session_id, message).");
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

    #[inline]
    pub unsafe fn interrupt_for_messages(info: Ptr<FunctionCallbackInfo<Value>>) {
        (*BACKEND_RUNNER.p()).interrupt_for_messages();
    }

    pub unsafe fn interrupt_for_messages_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::interrupt_for_messages(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn wait_for_debugger(info: Ptr<FunctionCallbackInfo<Value>>) {
        if info.length() != 2 || !info.index(0).is_int32() || !info.index(1).is_function() {
            fatal!(c"Internal error: waitForDebugger(context_group_id, callback).");
        }
        let context_group_id = info.index(0).as_int32().value();
        run_simple_async_task(
            *BACKEND_RUNNER.p(),
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut InspectorIsolateData>>(rt::function!(
                    move |data: Ptr<InspectorIsolateData>| {
                        data.wait_for_debugger(context_group_id);
                    }
                ))
                .0,
            ),
            info.index(1).as_function(),
        );
    }

    pub unsafe fn wait_for_debugger_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::wait_for_debugger(Ptr::new(p0))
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

rt::forward!(CreateContextClosure as NewWithZone<Ptr<CreateContextClosure>, false, (), (), (), false>: new(other: Ptr<CreateContextClosure>) -> Self = Self::new_copy);
rt::forward!(ConnectSessionClosure as NewWithZone<Ptr<ConnectSessionClosure>, false, (), (), (), false>: new(other: Ptr<ConnectSessionClosure>) -> Self = Self::new_copy);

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
pub struct ConsoleExtension {
    pub base: SetupGlobalTask,
}

rt::derives!(ConsoleExtension, base: SetupGlobalTask);

impl ConsoleExtension {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: SetupGlobalTask::new() };
        this.vptr = Ptr::new(rt::table!(CONSOLE_EXTENSION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { SetupGlobalTask::destroy(self); }

    #[inline]
    pub unsafe fn run(&self, isolate: Ptr<Isolate>, global: Local<ObjectTemplate>) {
        let name = String::new_from_utf8_literal_with_type::<8, 8>(
            isolate,
            Ptr::new(rt::literal(b"console\0")),
            NewStringType::Normal,
        );
        global.set_native_data_property(
            Local::from_local(name),
            Some(Self::console_getter_callback_plain),
            None,
            Local::new(),
            DONT_ENUM,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
    }

    #[inline]
    pub unsafe fn console_getter_callback(p1: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
        let isolate = info.get_isolate();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let context = isolate.get_current_context();
        let name = String::new_from_utf8_literal_with_type::<8, 8>(
            isolate,
            Ptr::new(rt::literal(b"console\0")),
            NewStringType::Normal,
        );
        let console = Ptr::to(&mut context.get_extras_binding_object().get(context, Local::from_local(name)))
            .to_local_checked()
            .as_();
        Ptr::to(&mut info.get_return_value()).set_local(console);
    }

    pub unsafe fn console_getter_callback_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::console_getter_callback(rt::same_bytes(p0), Ptr::new(p1))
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
    type_info: ptr::null(),
    slots: ConsoleExtensionVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1, p2| unsafe { (*p0).run(Ptr::new(p1), rt::same_bytes(p2)) },
    },
},));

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
        inspector.set_isolate(
            isolate,
            c"fireContextCreated".p(),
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
        inspector.set_isolate(
            isolate,
            c"fireContextDestroyed".p(),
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
        inspector.set_isolate(
            isolate,
            c"freeContext".p(),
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
        inspector.set_isolate(
            isolate,
            c"addInspectedObject".p(),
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
        inspector.set_isolate(
            isolate,
            c"setMaxAsyncTaskStacks".p(),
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
        inspector.set_isolate(
            isolate,
            c"dumpAsyncTaskStacksStateForTest".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::dump_async_task_stacks_state_for_test_plain),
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
        inspector.set_isolate(
            isolate,
            c"breakProgram".p(),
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
        inspector.set_isolate(
            isolate,
            c"createObjectWithStrictCheck".p(),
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
        inspector.set_isolate(
            isolate,
            c"callWithScheduledBreak".p(),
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
        inspector.set_isolate(
            isolate,
            c"markObjectAsNotInspectable".p(),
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
        inspector.set_isolate(
            isolate,
            c"createObjectWithNativeDataProperty".p(),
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
        inspector.set_isolate(
            isolate,
            c"storeCurrentStackTrace".p(),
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
        inspector.set_isolate(
            isolate,
            c"externalAsyncTaskStarted".p(),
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
        inspector.set_isolate(
            isolate,
            c"externalAsyncTaskFinished".p(),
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
        inspector.set_isolate(
            isolate,
            c"scheduleWithAsyncStack".p(),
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
        inspector.set_isolate(
            isolate,
            c"setAllowCodeGenerationFromStrings".p(),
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
        inspector.set_isolate(
            isolate,
            c"setResourceNamePrefix".p(),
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
        inspector.set_isolate(
            isolate,
            c"newExceptionWithMetaData".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::new_exception_with_meta_data_plain),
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
        inspector.set_isolate(
            isolate,
            c"callbackForTests".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::callback_for_tests_plain),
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
        inspector.set_isolate(
            isolate,
            c"runNestedMessageLoop".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::run_nested_message_loop_plain),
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
        inspector.set_isolate(
            isolate,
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
            NONE,
        );
        global.set_isolate(isolate, c"inspector".p(), Local::from_local_object_template(inspector), NONE);
    }

    #[inline]
    pub unsafe fn fire_context_created(info: Ptr<FunctionCallbackInfo<Value>>) {
        let context = info.get_isolate().get_current_context();
        let data = InspectorIsolateData::from_context(context);
        data.fire_context_created(context, data.get_context_group_id(context), StringView::new());
    }

    pub unsafe fn fire_context_created_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::fire_context_created(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn fire_context_destroyed(info: Ptr<FunctionCallbackInfo<Value>>) {
        let context = info.get_isolate().get_current_context();
        let data = InspectorIsolateData::from_context(context);
        data.fire_context_destroyed(context);
    }

    pub unsafe fn fire_context_destroyed_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::fire_context_destroyed(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn free_context(info: Ptr<FunctionCallbackInfo<Value>>) {
        let context = info.get_isolate().get_current_context();
        let data = InspectorIsolateData::from_context(context);
        data.free_context(context);
    }

    pub unsafe fn free_context_plain(p0: *const FunctionCallbackInfo<Value>) { Self::free_context(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn add_inspected_object(info: Ptr<FunctionCallbackInfo<Value>>) {
        if info.length() != 2 || !info.index(0).is_int32() {
            fatal!(c"Internal error: addInspectedObject(session_id, object).");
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
        if info.length() != 1 || !info.index(0).is_int32() {
            fatal!(c"Internal error: setMaxAsyncTaskStacks(max).");
        }
        InspectorIsolateData::from_context(info.get_isolate().get_current_context())
            .set_max_async_task_stacks_for_test(info.index(0).as_int32().value());
    }

    pub unsafe fn set_max_async_task_stacks_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::set_max_async_task_stacks(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn dump_async_task_stacks_state_for_test(info: Ptr<FunctionCallbackInfo<Value>>) {
        if info.length() != 0 {
            fatal!(c"Internal error: dumpAsyncTaskStacksStateForTest().");
        }
        InspectorIsolateData::from_context(info.get_isolate().get_current_context())
            .dump_async_task_stacks_state_for_test();
    }

    pub unsafe fn dump_async_task_stacks_state_for_test_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::dump_async_task_stacks_state_for_test(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn break_program(info: Ptr<FunctionCallbackInfo<Value>>) {
        if info.length() != 2 || !info.index(0).is_string() || !info.index(1).is_string() {
            fatal!(c"Internal error: breakProgram('reason', 'details').");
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
        if info.length() != 0 {
            fatal!(c"Internal error: createObjectWithStrictCheck().");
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
        if info.length() != 3
            || !info.index(0).is_function()
            || !info.index(1).is_string()
            || !info.index(2).is_string()
        {
            fatal!(c"Internal error: callWithScheduledBreak('reason', 'details').");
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
        if info.length() != 1 || !info.index(0).is_object() {
            fatal!(c"Internal error: markObjectAsNotInspectable(object).");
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
        if info.length() != 2 || !info.index(0).is_string() || !info.index(1).is_boolean() {
            fatal!(c"Internal error: createObjectWithNativeDataProperty('accessor name', hasSetter)\n");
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
        if info.length() != 1 || !info.index(0).is_string() {
            fatal!(c"Internal error: storeCurrentStackTrace('description')\n");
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
        if info.length() != 1 || !info.index(0).is_array_buffer() {
            fatal!(c"Internal error: externalAsyncTaskStarted(id)\n");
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
        if info.length() != 1 || !info.index(0).is_array_buffer() {
            fatal!(c"Internal error: externalAsyncTaskFinished(id)\n");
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
        if info.length() != 3
            || !info.index(0).is_function()
            || !info.index(1).is_string()
            || !info.index(2).is_boolean()
        {
            fatal!(c"Internal error: scheduleWithAsyncStack(function, 'task-name', with_empty_stack).");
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
            fatal!(c"Internal error: setAllowCodeGenerationFromStrings(allow).");
        }
        info.get_isolate().get_current_context().allow_code_generation_from_strings(info.index(0).as_boolean().value());
    }

    pub unsafe fn set_allow_code_generation_from_strings_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::set_allow_code_generation_from_strings(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn set_resource_name_prefix(info: Ptr<FunctionCallbackInfo<Value>>) {
        if info.length() != 1 || !info.index(0).is_string() {
            fatal!(c"Internal error: setResourceNamePrefix('prefix').");
        }
        let isolate = info.get_isolate();
        let context = isolate.get_current_context();
        let data = InspectorIsolateData::from_context(context);
        data.set_resource_name_prefix(Local::cast(info.index(0)));
    }

    pub unsafe fn set_resource_name_prefix_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::set_resource_name_prefix(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn new_exception_with_meta_data(info: Ptr<FunctionCallbackInfo<Value>>) {
        if info.length() != 3 || !info.index(0).is_string() || !info.index(1).is_string() || !info.index(2).is_string()
        {
            fatal!(c"Internal error: newExceptionWithMetaData('message', 'key', 'value').");
        }
        let isolate = info.get_isolate();
        let context = isolate.get_current_context();
        let data = InspectorIsolateData::from_context(context);
        let error = Exception::error(info.index(0).as_string(), Local::new());
        check!(
            data.associate_exception_data(
                error,
                Local::from_local(info.index(1).as_string()),
                Local::from_local(info.index(2).as_string())
            ),
            c"data->AssociateExceptionData(error, info[1].As<v8::String>(), info[2].As<v8::String>())"
        );
        Ptr::to(&mut info.get_return_value()).set_local(error);
    }

    pub unsafe fn new_exception_with_meta_data_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::new_exception_with_meta_data(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn callback_for_tests(info: Ptr<FunctionCallbackInfo<Value>>) {
        if info.length() != 1 || !info.index(0).is_function() {
            fatal!(c"Internal error: callbackForTests(function).");
        }
        let isolate = info.get_isolate();
        let context = isolate.get_current_context();
        let callback = Local::<Function>::cast(info.index(0));
        let mut result = Local::<Value>::new();
        if callback.call(context, Local::from_local_primitive(undefined(isolate)), 0, Ptr::null()).to_local(result.p())
        {
            Ptr::to(&mut info.get_return_value()).set_local(result);
        }
    }

    pub unsafe fn callback_for_tests_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::callback_for_tests(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn run_nested_message_loop(info: Ptr<FunctionCallbackInfo<Value>>) {
        let isolate = info.get_isolate();
        let context = isolate.get_current_context();
        let data = InspectorIsolateData::from_context(context);
        data.task_runner().run_message_loop(true);
    }

    pub unsafe fn run_nested_message_loop_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::run_nested_message_loop(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn disconnect_session(info: Ptr<FunctionCallbackInfo<Value>>) {
        if info.length() != 1 || !info.index(0).is_int32() {
            fatal!(c"Internal error: disconnectSession(session_id).");
        }
        let context = info.get_isolate().get_current_context();
        let data = InspectorIsolateData::from_context(context);
        rt::object!(vector<u8, allocator<u8>>, t = data.disconnect_session(info.index(0).as_int32().value(), data.task_runner()));
    }

    pub unsafe fn disconnect_session_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::disconnect_session(Ptr::new(p0))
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

pub unsafe fn inspector_test_main(mut argc: i32, argv: Ptr<Ptr<i8>>) -> i32 {
    check!(
        V8::initialize_icu_default_location(*argv.add(0), Ptr::null()),
        c"v8::V8::InitializeICUDefaultLocation(argv[0])"
    );
    rt::scoped!(unique_ptr<Platform, default_delete<Platform>>, platform = new_default_platform(0, IdleTaskSupport::Disabled, InProcessStackDumping::Disabled, unique_ptr::new(), PriorityMode::DontApply));
    V8::initialize_platform(platform.get());
    V8_FLAGS.flag_processing_mode.overwrite(c"abort-on-error".p());
    V8::set_flags_from_command_line(argc.p(), argv, true);
    V8::initialize_external_startup_data(*argv.add(0));
    V8::initialize();
    let mut enable_wasm_trap_handler = true;
    let mut i: i32 = 1;
    while i < argc {
        'next: {
            if (*argv.offset(i as isize)).is_null() {
                break 'next;
            }
            if strcmp((*argv.offset(i as isize)).raw(), c"--wasm-trap-handler".as_ptr()) == 0 {
                enable_wasm_trap_handler = true;
                *argv.offset(i as isize).m() = Ptr::null();
            } else if strcmp((*argv.offset(i as isize)).raw(), c"--no-wasm-trap-handler".as_ptr()) == 0 {
                enable_wasm_trap_handler = false;
                *argv.offset(i as isize).m() = Ptr::null();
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
    let mut startup_data = StartupData { data: Ptr::null(), raw_size: 0 };
    let mut i: i32 = 1;
    while i < argc {
        'next: {
            if (*argv.offset(i as isize)).is_null() {
                break 'next;
            }
            if strcmp((*argv.offset(i as isize)).raw(), c"--embed".as_ptr()) == 0 {
                let v = i;
                i += 1;
                *argv.offset(v as isize).m() = Ptr::null();
                rt::printf(c"Embedding script '%s'\n".p(), rt::va!(*argv.offset(i as isize)));
                startup_data = create_snapshot_data_blob_internal_for_inspector_test(
                    FunctionCodeHandling::Clear,
                    *argv.offset(i as isize),
                );
                *argv.offset(i as isize).m() = Ptr::null();
            }
        }
        i = i.wrapping_add(1);
    }
    {
        rt::scoped!(VectorSetupGlobalTask, frontend_extensions = VectorSetupGlobalTask::new());
        frontend_extensions.emplace_back_with_arg_3::<Ptr<GlobalToStringTagExtension>, _>(Ptr::to(&mut rt::new_at(
            rt::operator_new(size_of::<GlobalToStringTagExtension>()).cast::<GlobalToStringTagExtension>(),
            GlobalToStringTagExtension::new(),
        )));
        frontend_extensions.emplace_back_with_arg_3::<Ptr<UtilsExtension>, _>(Ptr::to(&mut rt::new_at(
            rt::operator_new(size_of::<UtilsExtension>()).cast::<UtilsExtension>(),
            UtilsExtension::new(),
        )));
        frontend_extensions.emplace_back_with_arg_3::<Ptr<ConsoleExtension>, _>(Ptr::to(&mut rt::new_at(
            rt::operator_new(size_of::<ConsoleExtension>()).cast::<ConsoleExtension>(),
            ConsoleExtension::new(),
        )));
        rt::object!(
            frontend_runner = TaskRunner::construct(
                Ptr::to(&mut rt::scoped(VectorSetupGlobalTask::new_move(frontend_extensions.p())).0),
                CatchExceptions::FailOnUncaughtExceptions,
                ready_semaphore,
                if !startup_data.data.is_null() { startup_data.p() } else { Ptr::null() },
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
        backend_extensions.emplace_back_with_arg_3::<Ptr<GlobalToStringTagExtension>, _>(Ptr::to(&mut rt::new_at(
            rt::operator_new(size_of::<GlobalToStringTagExtension>()).cast::<GlobalToStringTagExtension>(),
            GlobalToStringTagExtension::new(),
        )));
        backend_extensions.emplace_back_with_arg_3::<Ptr<SetTimeoutExtension>, _>(Ptr::to(&mut rt::new_at(
            rt::operator_new(size_of::<SetTimeoutExtension>()).cast::<SetTimeoutExtension>(),
            SetTimeoutExtension::new(),
        )));
        backend_extensions.emplace_back_with_arg_3::<Ptr<ConsoleExtension>, _>(Ptr::to(&mut rt::new_at(
            rt::operator_new(size_of::<ConsoleExtension>()).cast::<ConsoleExtension>(),
            ConsoleExtension::new(),
        )));
        backend_extensions.emplace_back_with_arg_3::<Ptr<InspectorExtension>, _>(Ptr::to(&mut rt::new_at(
            rt::operator_new(size_of::<InspectorExtension>()).cast::<InspectorExtension>(),
            InspectorExtension::new(),
        )));
        rt::object!(
            backend_runner = TaskRunner::construct(
                Ptr::to(&mut rt::scoped(VectorSetupGlobalTask::new_move(backend_extensions.p())).0),
                CatchExceptions::StandardPropagateUncaughtExceptions,
                ready_semaphore,
                if !startup_data.data.is_null() { startup_data.p() } else { Ptr::null() },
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
        let mut i: i32 = 1;
        while i < argc {
            'next: {
                // Ignore unknown flags.
                if (*argv.offset(i as isize)).is_null() || *(*argv.offset(i as isize)).add(0) as u8 == b'-' {
                    break 'next;
                }
                let mut exists = false;
                rt::object!(string, chars = read_file(*argv.offset(i as isize), exists.p(), true));
                if !exists {
                    fatal!(c"Internal error: script file doesn't exists: %s\n".p(), *argv.offset(i as isize));
                }
                frontend_runner.append(unique_ptr::<TaskRunnerTask, default_delete<TaskRunnerTask>>::from_unique_ptr(
                    Ptr::to(
                        &mut rt::scoped(make_unique::<
                            _,
                            unique_ptr<ExecuteStringTask, default_delete<ExecuteStringTask>>,
                        >(ExecuteStringTask::new(
                            chars,
                            frontend_context_group_id,
                        )))
                        .0,
                    ),
                ));
            }
            i += 1;
        }
        frontend_runner.join();
        backend_runner.join();
        if !startup_data.data.is_null() {
            rt::operator_delete_array(startup_data.data.cast::<rt::c_void>());
        }
        // TaskRunners go out of scope here, which causes Isolate teardown and all
        // running background tasks to be properly joined.
    }
    free_current_embedded_blob();
    0
}

pub unsafe fn main_(argc: i32, argv: Ptr<Ptr<i8>>) -> i32 { inspector_test_main(argc, argv) }
