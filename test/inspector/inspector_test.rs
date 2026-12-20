// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/inspector/inspector-test.cc

use crate::imports::{fflush, fwrite, setlocale, stderr, stdout, strcmp};
use crate::include::libplatform::libplatform::{idle_task_support, in_process_stack_dumping, priority_mode};
use crate::include::v8_array_buffer::{ArrayBuffer, ArrayBufferBase, BackingStore, backing_store_initialization_mode};
use crate::include::v8_container::Array;
use crate::include::v8_context::Context;
use crate::include::v8_exception::{Exception, TryCatch};
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{
    FunctionCallbackInfo_Value, PropertyCallbackInfo_Boolean, PropertyCallbackInfo_Value, ReturnValue_Value,
};
use crate::include::v8_initialization::V8;
use crate::include::v8_inspector::{StringView, V8EmbedderState, V8StackTraceId, V8URLBreakpoint};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    HandleScope, Local_Array, Local_ArrayBuffer, Local_Boolean, Local_Context, Local_Data, Local_Function,
    Local_FunctionTemplate, Local_Int32, Local_Name, Local_Number, Local_Object, Local_ObjectTemplate, Local_Signature,
    Local_String_, Local_Symbol, Local_Value, MaybeLocal_Object, MaybeLocal_String_, MaybeLocal_Value,
};
use crate::include::v8_maybe::Maybe_bool;
use crate::include::v8_object::{DontEnum, None_, Object, Private, side_effect_type};
use crate::include::v8_primitive::{
    Boolean, Int32, Integer, Number, String_, String__Utf8Value, Symbol, True, Undefined, new_string_type,
};
use crate::include::v8_snapshot::{StartupData, snapshot_creator_function_code_handling};
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Template, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::optional::optional_i32;
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::platform::Thread;
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::copies::lib::__memory::unique_ptr::__Cr_unique_ptr_TracingController_f7ec3;
use crate::src::copies::lib::__vector::vector::{__Cr_vector_u16_afb8d, vector_V8URLBreakpoint, vector_u8};
use crate::src::execution::isolate::{DisableEmbeddedBlobRefcounting, FreeCurrentEmbeddedBlob};
use crate::src::flags::flags::{FlagValue_const_i8_ptr, v8_flags};
use crate::src::libplatform::default_platform::NewDefaultPlatform;
use crate::src::snapshot::snapshot::CreateSnapshotDataBlobInternalForInspectorTest;
use crate::src::utils::utils::ReadFile;
use crate::test_::common::copies::lib::__functional::function::function_fn;
use crate::test_::common::copies::lib::__memory::allocator::allocator_TaskRunner_ptr;
use crate::test_::common::copies::lib::__memory::shared_ptr::{
    make_shared_e741, shared_ptr_Channel, shared_ptr_FrontendChannelImpl,
};
use crate::test_::common::copies::lib::__memory::unique_ptr::{
    make_unique_03e3, make_unique_10bf, make_unique_145c, make_unique_2650, make_unique_SetTimeoutTask_7763,
    unique_ptr_ExecuteStringTask, unique_ptr_ExecuteWrappedStringTask, unique_ptr_SendMessageToBackendTask,
    unique_ptr_Task,
};
use crate::test_::common::copies::lib::__vector::vector::vector_unique_ptr_SetupGlobalTask;
use crate::test_::common::copies::lib::initializer_list::initializer_list_TaskRunner_ptr;
use crate::test_::common::copies::lib::list::list_vector_u16;
use crate::test_::common::copies::src::base::small_vector::SmallVector_TaskRunner_ptr_2;
use crate::test_::inspector::isolate_data::{
    InspectorIsolateData, InspectorIsolateData_SetupGlobalTask, kNoInspector, kWithInspector,
};
use crate::test_::inspector::task_runner::{TaskRunner, kFailOnUncaughtExceptions, kStandardPropagateUncaughtExceptions};
use crate::test_::inspector::tasks::{
    ExecuteStringTask, RunAsyncTask, RunSimpleAsyncTask, RunSyncTask, SetTimeoutExtension,
};
use crate::test_::inspector::utils::{ToBytes, ToV8String, ToV8String_string_ref, ToV8String_vector_u8_ref, ToVector};

pub static task_runners: rt::Global<SmallVector_TaskRunner_ptr_2> = rt::Global::zeroed();

pub unsafe fn start_task_runners() {
    SmallVector_TaskRunner_ptr_2::ctor(task_runners.p());
    rt::at_exit(task_runners.p());
}

// Sets global[@@toStringTag] to "global".
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalToStringTagExtension {
    pub base: InspectorIsolateData_SetupGlobalTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalToStringTagExtension_vtable {
    pub destroy: unsafe fn(*mut GlobalToStringTagExtension),
    pub delete: unsafe fn(*mut GlobalToStringTagExtension),
    pub Run: unsafe fn(*mut GlobalToStringTagExtension, *mut Isolate, usize),
}

pub static GlobalToStringTagExtension_VTABLE: rt::Const<(rt::VTable<GlobalToStringTagExtension_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GlobalToStringTagExtension_vtable {
            destroy: GlobalToStringTagExtension::dtor,
            delete: |p0| unsafe {
                GlobalToStringTagExtension::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0, p1, p2| unsafe { GlobalToStringTagExtension::Run(p0, p1, rt::same_bytes(p2)) },
        },
    },));

impl GlobalToStringTagExtension {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: InspectorIsolateData_SetupGlobalTask::new() };
        this.base.vptr = &raw const GlobalToStringTagExtension_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InspectorIsolateData_SetupGlobalTask::dtor(this as *mut InspectorIsolateData_SetupGlobalTask);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, isolate: *mut Isolate, global: Local_ObjectTemplate) {
        Template::Set(
            Local_ObjectTemplate::op_arrow(&raw const global) as *mut Template,
            Local_Name::new_Symbol(Symbol::GetToStringTag(isolate)),
            Local_Data::new_String_(String_::NewFromUtf8Literal_7(
                isolate,
                c"global".as_ptr() as *const [i8; 7],
                new_string_type::kNormal,
            )),
            None_,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsExtension {
    pub base: InspectorIsolateData_SetupGlobalTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsExtension_vtable {
    pub destroy: unsafe fn(*mut UtilsExtension),
    pub delete: unsafe fn(*mut UtilsExtension),
    pub Run: unsafe fn(*mut UtilsExtension, *mut Isolate, usize),
}

pub static UtilsExtension_VTABLE: rt::Const<(rt::VTable<UtilsExtension_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsExtension_vtable {
        destroy: UtilsExtension::dtor,
        delete: |p0| unsafe {
            UtilsExtension::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: |p0, p1, p2| unsafe { UtilsExtension::Run(p0, p1, rt::same_bytes(p2)) },
    },
},));

impl UtilsExtension {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: InspectorIsolateData_SetupGlobalTask::new() };
        this.base.vptr = &raw const UtilsExtension_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InspectorIsolateData_SetupGlobalTask::dtor(this as *mut InspectorIsolateData_SetupGlobalTask);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, isolate: *mut Isolate, global: Local_ObjectTemplate) {
        let utils = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const utils) as *mut Template,
            isolate,
            c"print".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::Print),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const utils) as *mut Template,
            isolate,
            c"quit".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::Quit),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const utils) as *mut Template,
            isolate,
            c"setlocale".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::Setlocale),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const utils) as *mut Template,
            isolate,
            c"read".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::Read),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const utils) as *mut Template,
            isolate,
            c"load".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::Load),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const utils) as *mut Template,
            isolate,
            c"compileAndRunWithOrigin".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::CompileAndRunWithOrigin),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const utils) as *mut Template,
            isolate,
            c"compileAndRunWrapped".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::CompileAndRunWrapped),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const utils) as *mut Template,
            isolate,
            c"setCurrentTimeMSForTest".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::SetCurrentTimeMSForTest),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const utils) as *mut Template,
            isolate,
            c"setMemoryInfoForTest".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::SetMemoryInfoForTest),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const utils) as *mut Template,
            isolate,
            c"schedulePauseOnNextStatement".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::SchedulePauseOnNextStatement),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const utils) as *mut Template,
            isolate,
            c"cancelPauseOnNextStatement".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::CancelPauseOnNextStatement),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const utils) as *mut Template,
            isolate,
            c"stop".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::Stop),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const utils) as *mut Template,
            isolate,
            c"setLogConsoleApiMessageCalls".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::SetLogConsoleApiMessageCalls),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const utils) as *mut Template,
            isolate,
            c"setAdditionalConsoleApi".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::SetAdditionalConsoleApi),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const utils) as *mut Template,
            isolate,
            c"setLogMaxAsyncCallStackDepthChanged".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::SetLogMaxAsyncCallStackDepthChanged),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const utils) as *mut Template,
            isolate,
            c"createContextGroup".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::CreateContextGroup),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const utils) as *mut Template,
            isolate,
            c"createContext".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::CreateContext),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const utils) as *mut Template,
            isolate,
            c"resetContextGroup".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::ResetContextGroup),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const utils) as *mut Template,
            isolate,
            c"connectSession".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::ConnectSession),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const utils) as *mut Template,
            isolate,
            c"disconnectSession".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::DisconnectSession),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const utils) as *mut Template,
            isolate,
            c"sendMessageToBackend".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::SendMessageToBackend),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const utils) as *mut Template,
            isolate,
            c"interruptForMessages".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::InterruptForMessages),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const utils) as *mut Template,
            isolate,
            c"waitForDebugger".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::WaitForDebugger),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const global) as *mut Template,
            isolate,
            c"utils".as_ptr(),
            Local_Data::new_ObjectTemplate(utils),
            None_,
        );
    }

    #[inline]
    pub unsafe fn set_backend_task_runner(runner: *mut TaskRunner) { *UtilsExtension_backend_runner_.p() = runner; }

    #[inline]
    pub unsafe fn Print(info: *const FunctionCallbackInfo_Value) {
        let mut i: i32 = 0;
        while i < FunctionCallbackInfo_Value::Length(info) {
            {
                let _handle_scope = rt::scoped(HandleScope::new(FunctionCallbackInfo_Value::GetIsolate(info)));
                if i != 0 {
                    rt::printf(c" ".as_ptr(), rt::va!());
                }
                // Explicitly catch potential exceptions in toString().
                let mut try_catch = rt::room!(TryCatch);
                TryCatch::ctor(&raw mut try_catch, FunctionCallbackInfo_Value::GetIsolate(info));
                let _try_catch = rt::guard(&raw mut try_catch);
                let mut arg = FunctionCallbackInfo_Value::op_index(info, i);
                let mut str_obj = Local_String_::new();
                if Value::IsSymbol(Local_Value::op_arrow(&raw const arg)) {
                    arg = Symbol::Description(
                        Local_Symbol::op_arrow(&Local_Symbol::Cast_Value(arg)),
                        FunctionCallbackInfo_Value::GetIsolate(info),
                    );
                }
                if !MaybeLocal_String_::ToLocal_String_(
                    &Value::ToString(
                        Local_Value::op_arrow(&raw const arg),
                        Isolate::GetCurrentContext(FunctionCallbackInfo_Value::GetIsolate(info)),
                    ),
                    &raw mut str_obj,
                ) {
                    TryCatch::ReThrow(&raw mut try_catch);
                    return;
                }
                let mut str_ = rt::room!(String__Utf8Value);
                String__Utf8Value::ctor(
                    &raw mut str_,
                    FunctionCallbackInfo_Value::GetIsolate(info),
                    Local_Value::new_String_(str_obj),
                );
                let _str = rt::guard(&raw mut str_);
                let n = fwrite(
                    String__Utf8Value::op_deref(&raw mut str_) as *const rt::c_void,
                    size_of::<i8>(),
                    String__Utf8Value::length(&raw const str_),
                    *stdout.p(),
                );
                if n != String__Utf8Value::length(&raw const str_) {
                    rt::fatal!(V8_Fatal, c"Error in fwrite\n");
                }
            }
            i = i.wrapping_add(1);
        }
        rt::printf(c"\n".as_ptr(), rt::va!());
        fflush(*stdout.p());
    }

    #[inline]
    pub unsafe fn Quit(info: *const FunctionCallbackInfo_Value) {
        fflush(*stdout.p());
        fflush(*stderr.p());
        // Only terminate, so not join the threads here, since joining concurrently
        // from multiple threads can be undefined behaviour (see pthread_join).
        for task_runner in rt::values(
            SmallVector_TaskRunner_ptr_2::begin(task_runners.p()),
            SmallVector_TaskRunner_ptr_2::end(task_runners.p()),
        ) {
            TaskRunner::Terminate(task_runner);
        }
    }

    #[inline]
    pub unsafe fn Setlocale(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 1
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            rt::fatal!(V8_Fatal, c"Internal error: setlocale get one string argument.");
        }
        let mut str_ = rt::room!(String__Utf8Value);
        String__Utf8Value::ctor(
            &raw mut str_,
            FunctionCallbackInfo_Value::GetIsolate(info),
            FunctionCallbackInfo_Value::op_index(info, 1),
        );
        let _str = rt::guard(&raw mut str_);
        setlocale(1, String__Utf8Value::op_deref(&raw mut str_));
    }

    #[inline]
    pub unsafe fn ReadFile(isolate: *mut Isolate, name: Local_Value, chars: *mut string) -> bool {
        let mut str_ = rt::room!(String__Utf8Value);
        String__Utf8Value::ctor(&raw mut str_, isolate, name);
        let _str = rt::guard(&raw mut str_);
        let mut exists: bool = false;
        let mut filename = rt::room!(string);
        string::ctor_i8_ptr(
            &raw mut filename,
            String__Utf8Value::op_deref(&raw mut str_),
            String__Utf8Value::length(&raw const str_),
            rt::zeroed!(allocator_i8),
        );
        let _filename = rt::guard(&raw mut filename);
        {
            rt::temp!(t_1, string);
            ReadFile(t_1.p(), string::c_str(&raw const filename), &raw mut exists, true);
            string::__Cr_op_assign_string_ref_7549b(chars, t_1.live())
        };
        if !exists {
            Isolate::ThrowError_19(isolate, c"Error reading file".as_ptr() as *const [i8; 19]);
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn Read(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 1
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            rt::fatal!(V8_Fatal, c"Internal error: read gets one string argument.");
        }
        let mut chars = rt::room!(string);
        string::ctor(&raw mut chars);
        let _chars = rt::guard(&raw mut chars);
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        if Self::ReadFile(isolate, FunctionCallbackInfo_Value::op_index(info, 0), &raw mut chars) {
            ReturnValue_Value::Set_String_(
                &mut FunctionCallbackInfo_Value::GetReturnValue(info),
                ToV8String_string_ref(isolate, &raw const chars),
            );
        }
    }

    #[inline]
    pub unsafe fn Load(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 1
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            rt::fatal!(V8_Fatal, c"Internal error: load gets one string argument.");
        }
        let mut chars = rt::room!(string);
        string::ctor(&raw mut chars);
        let _chars = rt::guard(&raw mut chars);
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let context = Isolate::GetCurrentContext(isolate);
        let data = InspectorIsolateData::FromContext(context);
        let context_group_id = InspectorIsolateData::GetContextGroupId(data, context);
        if Self::ReadFile(isolate, FunctionCallbackInfo_Value::op_index(info, 0), &raw mut chars) {
            {
                rt::temp!(t_1, ExecuteStringTask);
                ExecuteStringTask::ctor(t_1.p(), &raw const chars, context_group_id);
                ExecuteStringTask::Run(t_1.live(), data);
            }
        }
    }

    #[inline]
    pub unsafe fn CompileAndRunWithOrigin(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 7
            || !Value::IsInt32(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)))
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 2)))
            || !Value::IsInt32(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 3)))
            || !Value::IsInt32(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 4)))
            || !Value::IsBoolean(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 5)))
            || !Value::IsBoolean(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 6)))
        {
            rt::fatal!(V8_Fatal, c"Internal error: compileAndRunWithOrigin(context_group_id, source, name, line, column, is_module, evaluate).");
        }
        {
            rt::temp!(t_1, __Cr_vector_u16_afb8d);
            rt::temp!(t_2, unique_ptr_ExecuteStringTask);
            TaskRunner::Append(
                *UtilsExtension_backend_runner_.p(),
                unique_ptr_Task::new_a0ba({
                    *t_2.p() = make_unique_10bf(
                        FunctionCallbackInfo_Value::GetIsolate(info),
                        Int32::Value(Local_Int32::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0).As_Int32())),
                        {
                            ToVector(
                                t_1.p(),
                                FunctionCallbackInfo_Value::GetIsolate(info),
                                FunctionCallbackInfo_Value::op_index(info, 1).As_String_(),
                            );
                            t_1.live()
                        },
                        FunctionCallbackInfo_Value::op_index(info, 2).As_String_(),
                        FunctionCallbackInfo_Value::op_index(info, 3).As_Int32(),
                        FunctionCallbackInfo_Value::op_index(info, 4).As_Int32(),
                        FunctionCallbackInfo_Value::op_index(info, 5).As_Boolean(),
                        Boolean::Value(Local_Boolean::op_arrow(
                            &FunctionCallbackInfo_Value::op_index(info, 6).As_Boolean(),
                        )),
                    );
                    t_2.live()
                }),
            );
        }
    }

    #[inline]
    pub unsafe fn CompileAndRunWrapped(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 3
            || !Value::IsInt32(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)))
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 2)))
        {
            rt::fatal!(V8_Fatal, c"Internal error: compileAndRunWrapped(context_group_id, source, url).");
        }
        {
            rt::temp!(t_1, __Cr_vector_u16_afb8d);
            rt::temp!(t_2, unique_ptr_ExecuteWrappedStringTask);
            TaskRunner::Append(
                *UtilsExtension_backend_runner_.p(),
                unique_ptr_Task::new_f37d({
                    *t_2.p() = make_unique_145c(
                        FunctionCallbackInfo_Value::GetIsolate(info),
                        Int32::Value(Local_Int32::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0).As_Int32())),
                        {
                            ToVector(
                                t_1.p(),
                                FunctionCallbackInfo_Value::GetIsolate(info),
                                FunctionCallbackInfo_Value::op_index(info, 1).As_String_(),
                            );
                            t_1.live()
                        },
                        FunctionCallbackInfo_Value::op_index(info, 2).As_String_(),
                    );
                    t_2.live()
                }),
            );
        }
    }

    #[inline]
    pub unsafe fn SetCurrentTimeMSForTest(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 1
            || !Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            rt::fatal!(V8_Fatal, c"Internal error: setCurrentTimeMSForTest(time).");
        }
        InspectorIsolateData::SetCurrentTimeMS(
            TaskRunner::data(*UtilsExtension_backend_runner_.p()),
            Number::Value(Local_Number::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0).As_Number())),
        );
    }

    #[inline]
    pub unsafe fn SetMemoryInfoForTest(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 1 {
            rt::fatal!(V8_Fatal, c"Internal error: setMemoryInfoForTest(value).");
        }
        InspectorIsolateData::SetMemoryInfo(
            TaskRunner::data(*UtilsExtension_backend_runner_.p()),
            FunctionCallbackInfo_Value::op_index(info, 0),
        );
    }

    #[inline]
    pub unsafe fn SchedulePauseOnNextStatement(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 3
            || !Value::IsInt32(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)))
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 2)))
        {
            rt::fatal!(
                V8_Fatal,
                c"Internal error: schedulePauseOnNextStatement(context_group_id, 'reason', 'details')."
            );
        }
        let mut reason = rt::room!(__Cr_vector_u16_afb8d);
        ToVector(
            &raw mut reason,
            FunctionCallbackInfo_Value::GetIsolate(info),
            FunctionCallbackInfo_Value::op_index(info, 1).As_String_(),
        );
        let _reason = rt::guard(&raw mut reason);
        let mut details = rt::room!(__Cr_vector_u16_afb8d);
        ToVector(
            &raw mut details,
            FunctionCallbackInfo_Value::GetIsolate(info),
            FunctionCallbackInfo_Value::op_index(info, 2).As_String_(),
        );
        let _details = rt::guard(&raw mut details);
        let mut context_group_id =
            Int32::Value(Local_Int32::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0).As_Int32()));
        {
            rt::large_temp!(t_1, function_fn);
            RunSyncTask(*UtilsExtension_backend_runner_.p(), {
                function_fn::__Cr_ctor_Lambda_void_Lambda_647_23c53(
                    t_1.p(),
                    UtilsExtension_SchedulePauseOnNextStatement_Lambda {
                        context_group_id: &raw mut context_group_id,
                        reason: &raw mut reason,
                        details: &raw mut details,
                    },
                );
                t_1.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsExtension_SchedulePauseOnNextStatement_Lambda {
    pub context_group_id: *mut i32,
    pub reason: *mut __Cr_vector_u16_afb8d,
    pub details: *mut __Cr_vector_u16_afb8d,
}

impl UtilsExtension_SchedulePauseOnNextStatement_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        InspectorIsolateData::SchedulePauseOnNextStatement(
            data,
            *(*this).context_group_id,
            &StringView::new_u16_ptr(
                __Cr_vector_u16_afb8d::data((*this).reason),
                __Cr_vector_u16_afb8d::size((*this).reason),
            ),
            &StringView::new_u16_ptr(
                __Cr_vector_u16_afb8d::data((*this).details),
                __Cr_vector_u16_afb8d::size((*this).details),
            ),
        );
    }
}

impl UtilsExtension {
    #[inline]
    pub unsafe fn CancelPauseOnNextStatement(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 1
            || !Value::IsInt32(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            rt::fatal!(V8_Fatal, c"Internal error: cancelPauseOnNextStatement(context_group_id).");
        }
        let mut context_group_id =
            Int32::Value(Local_Int32::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0).As_Int32()));
        {
            rt::large_temp!(t_1, function_fn);
            RunSyncTask(*UtilsExtension_backend_runner_.p(), {
                function_fn::__Cr_ctor_Lambda_void_Lambda_647_2b575(
                    t_1.p(),
                    UtilsExtension_CancelPauseOnNextStatement_Lambda { context_group_id: &raw mut context_group_id },
                );
                t_1.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsExtension_CancelPauseOnNextStatement_Lambda {
    pub context_group_id: *mut i32,
}

impl UtilsExtension_CancelPauseOnNextStatement_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        InspectorIsolateData::CancelPauseOnNextStatement(data, *(*this).context_group_id);
    }
}

impl UtilsExtension {
    #[inline]
    pub unsafe fn Stop(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 1
            || !Value::IsInt32(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            rt::fatal!(V8_Fatal, c"Internal error: stop(session_id).");
        }
        let mut session_id =
            Int32::Value(Local_Int32::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0).As_Int32()));
        {
            rt::large_temp!(t_1, function_fn);
            RunSyncTask(*UtilsExtension_backend_runner_.p(), {
                function_fn::__Cr_ctor_Lambda_void_Lambda_647_d3bbd(
                    t_1.p(),
                    UtilsExtension_Stop_Lambda { session_id: &raw mut session_id },
                );
                t_1.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsExtension_Stop_Lambda {
    pub session_id: *mut i32,
}

impl UtilsExtension_Stop_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        InspectorIsolateData::Stop(data, *(*this).session_id);
    }
}

impl UtilsExtension {
    #[inline]
    pub unsafe fn SetLogConsoleApiMessageCalls(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 1
            || !Value::IsBoolean(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            rt::fatal!(V8_Fatal, c"Internal error: setLogConsoleApiMessageCalls(bool).");
        }
        InspectorIsolateData::SetLogConsoleApiMessageCalls(
            TaskRunner::data(*UtilsExtension_backend_runner_.p()),
            Boolean::Value(Local_Boolean::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0).As_Boolean())),
        );
    }

    #[inline]
    pub unsafe fn SetLogMaxAsyncCallStackDepthChanged(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 1
            || !Value::IsBoolean(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            rt::fatal!(V8_Fatal, c"Internal error: setLogMaxAsyncCallStackDepthChanged(bool).");
        }
        InspectorIsolateData::SetLogMaxAsyncCallStackDepthChanged(
            TaskRunner::data(*UtilsExtension_backend_runner_.p()),
            Boolean::Value(Local_Boolean::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0).As_Boolean())),
        );
    }

    #[inline]
    pub unsafe fn SetAdditionalConsoleApi(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 1
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            rt::fatal!(V8_Fatal, c"Internal error: SetAdditionalConsoleApi(string).");
        }
        let mut script = rt::room!(__Cr_vector_u16_afb8d);
        ToVector(
            &raw mut script,
            FunctionCallbackInfo_Value::GetIsolate(info),
            FunctionCallbackInfo_Value::op_index(info, 0).As_String_(),
        );
        let _script = rt::guard(&raw mut script);
        {
            rt::large_temp!(t_1, function_fn);
            RunSyncTask(*UtilsExtension_backend_runner_.p(), {
                function_fn::__Cr_ctor_Lambda_void_Lambda_647_3ba7c(
                    t_1.p(),
                    UtilsExtension_SetAdditionalConsoleApi_Lambda { script: &raw mut script },
                );
                t_1.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsExtension_SetAdditionalConsoleApi_Lambda {
    pub script: *mut __Cr_vector_u16_afb8d,
}

impl UtilsExtension_SetAdditionalConsoleApi_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        InspectorIsolateData::SetAdditionalConsoleApi(
            data,
            StringView::new_u16_ptr(
                __Cr_vector_u16_afb8d::data((*this).script),
                __Cr_vector_u16_afb8d::size((*this).script),
            ),
        );
    }
}

impl UtilsExtension {
    #[inline]
    pub unsafe fn CreateContextGroup(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 0 {
            rt::fatal!(V8_Fatal, c"Internal error: createContextGroup().");
        }
        let mut context_group_id: i32 = 0;
        {
            rt::large_temp!(t_1, function_fn);
            RunSyncTask(*UtilsExtension_backend_runner_.p(), {
                function_fn::__Cr_ctor_Lambda_void_Lambda_647_394ef(
                    t_1.p(),
                    UtilsExtension_CreateContextGroup_Lambda { context_group_id: &raw mut context_group_id },
                );
                t_1.live()
            });
        }
        ReturnValue_Value::Set_Integer(
            &mut FunctionCallbackInfo_Value::GetReturnValue(info),
            Integer::New(FunctionCallbackInfo_Value::GetIsolate(info), context_group_id),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsExtension_CreateContextGroup_Lambda {
    pub context_group_id: *mut i32,
}

impl UtilsExtension_CreateContextGroup_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        *(*this).context_group_id = InspectorIsolateData::CreateContextGroup(data);
    }
}

impl UtilsExtension {
    #[inline]
    pub unsafe fn CreateContext(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 2 {
            rt::fatal!(V8_Fatal, c"Internal error: createContext(context, name).");
        }
        let mut context_group_id =
            Int32::Value(Local_Int32::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0).As_Int32()));
        let mut name = rt::room!(__Cr_vector_u16_afb8d);
        ToVector(
            &raw mut name,
            FunctionCallbackInfo_Value::GetIsolate(info),
            FunctionCallbackInfo_Value::op_index(info, 1).As_String_(),
        );
        let _name = rt::guard(&raw mut name);
        {
            rt::temp!(t_2, UtilsExtension_CreateContext_Lambda);
            rt::large_temp!(t_1, function_fn);
            RunSyncTask(*UtilsExtension_backend_runner_.p(), {
                function_fn::__Cr_ctor_Lambda_void_Lambda_647_5a394(t_1.p(), {
                    let v_3 = t_2.p();
                    (*v_3).context_group_id = &raw mut context_group_id;
                    __Cr_vector_u16_afb8d::ctor_vector_u16_ref(&raw mut (*v_3).name, &raw const name);
                    t_2.live()
                });
                t_1.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsExtension_CreateContext_Lambda {
    pub context_group_id: *mut i32,
    pub name: __Cr_vector_u16_afb8d,
}

impl rt::Destroy for UtilsExtension_CreateContext_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut UtilsExtension_CreateContext_Lambda) {
        UtilsExtension_CreateContext_Lambda::dtor(this)
    }
}

impl UtilsExtension_CreateContext_Lambda {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            context_group_id: (*p1).context_group_id,
            name: __Cr_vector_u16_afb8d::new_vector_u16_ref(&raw mut (*p1).name),
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        (*this).context_group_id = (*p1).context_group_id;
        __Cr_vector_u16_afb8d::ctor_vector_u16_ref(&raw mut (*this).name, &raw const (*p1).name);
    }

    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        rt::check!(
            InspectorIsolateData::CreateContext(
                data,
                *(*this).context_group_id,
                StringView::new_u16_ptr(
                    __Cr_vector_u16_afb8d::data_const(&raw const (*this).name),
                    __Cr_vector_u16_afb8d::size(&raw const (*this).name)
                )
            ),
            V8_Fatal,
            c"data->CreateContext( context_group_id, v8_inspector::StringView(name.data(), name.size()))"
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_vector_u16_afb8d::dtor(&raw mut (*this).name); }
}

impl UtilsExtension {
    #[inline]
    pub unsafe fn ResetContextGroup(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 1
            || !Value::IsInt32(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            rt::fatal!(V8_Fatal, c"Internal error: resetContextGroup(context_group_id).");
        }
        let mut context_group_id =
            Int32::Value(Local_Int32::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0).As_Int32()));
        {
            rt::large_temp!(t_1, function_fn);
            RunSyncTask(*UtilsExtension_backend_runner_.p(), {
                function_fn::__Cr_ctor_Lambda_void_Lambda_647_4d8f3(
                    t_1.p(),
                    UtilsExtension_ResetContextGroup_Lambda { context_group_id: &raw mut context_group_id },
                );
                t_1.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsExtension_ResetContextGroup_Lambda {
    pub context_group_id: *mut i32,
}

impl UtilsExtension_ResetContextGroup_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        InspectorIsolateData::ResetContextGroup(data, *(*this).context_group_id);
    }
}

impl UtilsExtension {
    #[inline]
    pub unsafe fn IsValidConnectSessionArgs(info: *const FunctionCallbackInfo_Value) -> bool {
        if FunctionCallbackInfo_Value::Length(info) < 3 || FunctionCallbackInfo_Value::Length(info) > 5 {
            return false;
        }
        if !Value::IsInt32(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)))
            || !Value::IsFunction(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 2)))
        {
            return false;
        }
        if FunctionCallbackInfo_Value::Length(info) >= 4
            && !Value::IsBoolean(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 3)))
            && !Value::IsUndefined(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 3)))
        {
            return false;
        }
        if FunctionCallbackInfo_Value::Length(info) >= 5
            && !Value::IsObject(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 4)))
            && !Value::IsUndefined(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 4)))
        {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn ConnectSession(info: *const FunctionCallbackInfo_Value) {
        if !Self::IsValidConnectSessionArgs(info) {
            rt::fatal!(V8_Fatal, c"Internal error: connectionSession(context_group_id, state, dispatch, is_fully_trusted, embedder_state).");
        }
        let context = Isolate::GetCurrentContext(FunctionCallbackInfo_Value::GetIsolate(info));
        let mut channel = make_shared_e741(
            &mut InspectorIsolateData::task_runner(InspectorIsolateData::FromContext(context)),
            &mut InspectorIsolateData::GetContextGroupId(InspectorIsolateData::FromContext(context), context),
            &mut FunctionCallbackInfo_Value::GetIsolate(info),
            &mut FunctionCallbackInfo_Value::op_index(info, 2).As_Function(),
        );
        let _channel = rt::guard(&raw mut channel);
        let mut state = rt::room!(vector_u8);
        ToBytes(
            &raw mut state,
            FunctionCallbackInfo_Value::GetIsolate(info),
            FunctionCallbackInfo_Value::op_index(info, 1).As_String_(),
        );
        let _state = rt::guard(&raw mut state);
        let context_group_id =
            Int32::Value(Local_Int32::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0).As_Int32()));
        let mut is_fully_trusted: bool = true;
        if FunctionCallbackInfo_Value::Length(info) >= 4
            && Value::IsBoolean(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 3)))
        {
            is_fully_trusted =
                Boolean::Value(Local_Boolean::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 3).As_Boolean()));
        }
        let mut embedder_state = V8EmbedderState::new();
        let _embedder_state = rt::guard(&raw mut embedder_state);
        let mut string_storage = rt::room!(list_vector_u16);
        list_vector_u16::ctor(&raw mut string_storage);
        let _string_storage = rt::guard(&raw mut string_storage);
        let get_string_view =
            UtilsExtension_ConnectSession_Lambda_429 { string_storage: &raw mut string_storage, info };
        if FunctionCallbackInfo_Value::Length(info) >= 5
            && Value::IsObject(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 4)))
        {
            let embedder_state_obj: Local_Object = FunctionCallbackInfo_Value::op_index(info, 4).As_Object();
            let mut url_bps_val = Local_Value::new();
            if MaybeLocal_Value::ToLocal_Value(
                &Object::Get_Local_Context_Local_Value(
                    Local_Object::op_arrow(&raw const embedder_state_obj),
                    context,
                    Local_Value::new_String_(ToV8String(
                        FunctionCallbackInfo_Value::GetIsolate(info),
                        c"urlBreakpoints".as_ptr(),
                    )),
                ),
                &raw mut url_bps_val,
            ) && Value::IsArray(Local_Value::op_arrow(&raw const url_bps_val))
            {
                let bp_array: Local_Array = url_bps_val.As_Array();
                let length = Array::Length(Local_Array::op_arrow(&raw const bp_array));
                for i in 0..length {
                    let mut element = Local_Value::new();
                    if !MaybeLocal_Value::ToLocal_Value(
                        &Object::Get(Local_Array::op_arrow(&raw const bp_array) as *mut Object, context, i),
                        &raw mut element,
                    ) || !Value::IsObject(Local_Value::op_arrow(&raw const element))
                    {
                        rt::fatal!(
                            V8_Fatal,
                            c"Internal error: connectSession urlBreakpoints elements must be objects."
                        );
                    }
                    let bp_obj: Local_Object = element.As_Object();
                    let mut id_val = Local_Value::new();
                    let mut line_val = Local_Value::new();
                    let mut col_val = Local_Value::new();
                    let mut type_val = Local_Value::new();
                    let mut sel_val = Local_Value::new();
                    let mut cond_val = Local_Value::new();
                    let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
                    if !MaybeLocal_Value::ToLocal_Value(
                        &Object::Get_Local_Context_Local_Value(
                            Local_Object::op_arrow(&raw const bp_obj),
                            context,
                            Local_Value::new_String_(ToV8String(isolate, c"breakpointId".as_ptr())),
                        ),
                        &raw mut id_val,
                    ) || !MaybeLocal_Value::ToLocal_Value(
                        &Object::Get_Local_Context_Local_Value(
                            Local_Object::op_arrow(&raw const bp_obj),
                            context,
                            Local_Value::new_String_(ToV8String(isolate, c"lineNumber".as_ptr())),
                        ),
                        &raw mut line_val,
                    ) || !MaybeLocal_Value::ToLocal_Value(
                        &Object::Get_Local_Context_Local_Value(
                            Local_Object::op_arrow(&raw const bp_obj),
                            context,
                            Local_Value::new_String_(ToV8String(isolate, c"columnNumber".as_ptr())),
                        ),
                        &raw mut col_val,
                    ) || !MaybeLocal_Value::ToLocal_Value(
                        &Object::Get_Local_Context_Local_Value(
                            Local_Object::op_arrow(&raw const bp_obj),
                            context,
                            Local_Value::new_String_(ToV8String(isolate, c"selectorType".as_ptr())),
                        ),
                        &raw mut type_val,
                    ) || !MaybeLocal_Value::ToLocal_Value(
                        &Object::Get_Local_Context_Local_Value(
                            Local_Object::op_arrow(&raw const bp_obj),
                            context,
                            Local_Value::new_String_(ToV8String(isolate, c"selector".as_ptr())),
                        ),
                        &raw mut sel_val,
                    ) || !MaybeLocal_Value::ToLocal_Value(
                        &Object::Get_Local_Context_Local_Value(
                            Local_Object::op_arrow(&raw const bp_obj),
                            context,
                            Local_Value::new_String_(ToV8String(isolate, c"condition".as_ptr())),
                        ),
                        &raw mut cond_val,
                    ) {
                        rt::fatal!(V8_Fatal, c"Internal error: failed to get breakpoint properties.");
                    }
                    if !Value::IsString(Local_Value::op_arrow(&raw const id_val))
                        || !Value::IsInt32(Local_Value::op_arrow(&raw const line_val))
                        || !Value::IsInt32(Local_Value::op_arrow(&raw const type_val))
                        || !Value::IsString(Local_Value::op_arrow(&raw const sel_val))
                    {
                        rt::fatal!(V8_Fatal, c"Internal error: invalid breakpoint properties.");
                    }
                    let mut bp = V8URLBreakpoint::new();
                    bp.breakpointId =
                        UtilsExtension_ConnectSession_Lambda_429::call(&raw const get_string_view, id_val);
                    bp.lineNumber = Int32::Value(Local_Int32::op_arrow(&line_val.As_Int32()));
                    if !col_val.base.base.IsEmpty() && Value::IsInt32(Local_Value::op_arrow(&raw const col_val)) {
                        bp.columnNumber = optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(Int32::Value(
                            Local_Int32::op_arrow(&col_val.As_Int32()),
                        ));
                    }
                    let type_int = Int32::Value(Local_Int32::op_arrow(&type_val.As_Int32()));
                    if type_int == V8URLBreakpoint::kUrl as i32 {
                        bp.selectorType = V8URLBreakpoint::kUrl;
                    } else if type_int == V8URLBreakpoint::kUrlRegex as i32 {
                        bp.selectorType = V8URLBreakpoint::kUrlRegex;
                    } else if type_int == V8URLBreakpoint::kScriptHash as i32 {
                        bp.selectorType = V8URLBreakpoint::kScriptHash;
                    } else {
                        rt::fatal!(V8_Fatal, c"Internal error: invalid selectorType.");
                    }
                    bp.selector = UtilsExtension_ConnectSession_Lambda_429::call(&raw const get_string_view, sel_val);
                    bp.condition = UtilsExtension_ConnectSession_Lambda_429::call(&raw const get_string_view, cond_val);
                    vector_V8URLBreakpoint::push_back(&raw mut embedder_state.urlBreakpoints, &raw const bp);
                }
            }
        }
        let mut session_id = optional_i32::__Cr_new_c1160();
        {
            rt::temp!(t_2, UtilsExtension_ConnectSession_Lambda_506);
            rt::large_temp!(t_1, function_fn);
            RunSyncTask(*UtilsExtension_backend_runner_.p(), {
                function_fn::__Cr_ctor_Lambda_void_Lambda_647_bfc8f(t_1.p(), {
                    *t_2.p() = UtilsExtension_ConnectSession_Lambda_506 {
                        context_group_id,
                        session_id: &raw mut session_id,
                        channel: &raw mut channel,
                        state: &raw mut state,
                        is_fully_trusted,
                        embedder_state: V8EmbedderState::new_V8EmbedderState_ref(&raw mut embedder_state),
                    };
                    t_2.live()
                });
                t_1.live()
            });
        }
        rt::check!(
            session_id.base.base.base.base.base.__Cr_has_value_const_aec2f(),
            V8_Fatal,
            c"session_id.has_value()"
        );
        ReturnValue_Value::Set_Integer(
            &mut FunctionCallbackInfo_Value::GetReturnValue(info),
            Integer::New(
                FunctionCallbackInfo_Value::GetIsolate(info),
                *optional_i32::__Cr_op_deref_ddeea(&raw mut session_id),
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsExtension_ConnectSession_Lambda_429 {
    pub string_storage: *mut list_vector_u16,
    pub info: *const FunctionCallbackInfo_Value,
}

impl UtilsExtension_ConnectSession_Lambda_429 {
    #[inline]
    pub unsafe fn call(this: *const Self, val: Local_Value) -> StringView {
        if !val.base.base.IsEmpty() && Value::IsString(Local_Value::op_arrow(&raw const val)) {
            {
                rt::temp!(t_1, __Cr_vector_u16_afb8d);
                list_vector_u16::push_back((*this).string_storage, {
                    ToVector(t_1.p(), FunctionCallbackInfo_Value::GetIsolate((*this).info), val.As_String_());
                    t_1.live()
                });
            }
            return StringView::new_u16_ptr(
                __Cr_vector_u16_afb8d::data(list_vector_u16::back((*this).string_storage)),
                __Cr_vector_u16_afb8d::size(list_vector_u16::back((*this).string_storage)),
            );
        }
        StringView::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsExtension_ConnectSession_Lambda_506 {
    pub context_group_id: i32,
    pub session_id: *mut optional_i32,
    pub channel: *mut shared_ptr_FrontendChannelImpl,
    pub state: *mut vector_u8,
    pub is_fully_trusted: bool,
    pub embedder_state: V8EmbedderState,
}

impl rt::Destroy for UtilsExtension_ConnectSession_Lambda_506 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UtilsExtension_ConnectSession_Lambda_506) {
        UtilsExtension_ConnectSession_Lambda_506::dtor(this)
    }
}

impl UtilsExtension_ConnectSession_Lambda_506 {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            context_group_id: (*p1).context_group_id,
            session_id: (*p1).session_id,
            channel: (*p1).channel,
            state: (*p1).state,
            is_fully_trusted: (*p1).is_fully_trusted,
            embedder_state: V8EmbedderState::new_V8EmbedderState_ref(&raw mut (*p1).embedder_state),
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        (*this).context_group_id = (*p1).context_group_id;
        (*this).session_id = (*p1).session_id;
        (*this).channel = (*p1).channel;
        (*this).state = (*p1).state;
        (*this).is_fully_trusted = (*p1).is_fully_trusted;
        V8EmbedderState::ctor(&raw mut (*this).embedder_state, &raw const (*p1).embedder_state);
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, data: *mut InspectorIsolateData) {
        *(*this).session_id = InspectorIsolateData::ConnectSession(
            data,
            (*this).context_group_id,
            &StringView::new_u8_ptr(vector_u8::data((*this).state), vector_u8::size((*this).state)),
            shared_ptr_Channel::new_FrontendChannelImpl_0((*this).channel),
            (*this).is_fully_trusted,
            &mut rt::scoped(V8EmbedderState::new_V8EmbedderState_ref(&raw mut (*this).embedder_state)).0,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { V8EmbedderState::dtor(&raw mut (*this).embedder_state); }
}

impl UtilsExtension {
    #[inline]
    pub unsafe fn DisconnectSession(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 1
            || !Value::IsInt32(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            rt::fatal!(V8_Fatal, c"Internal error: disconnectionSession(session_id).");
        }
        let context = Isolate::GetCurrentContext(FunctionCallbackInfo_Value::GetIsolate(info));
        let mut context_task_runner = InspectorIsolateData::task_runner(InspectorIsolateData::FromContext(context));
        let mut session_id =
            Int32::Value(Local_Int32::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0).As_Int32()));
        let mut state = vector_u8::new();
        let _state = rt::guard(&raw mut state);
        {
            rt::large_temp!(t_1, function_fn);
            RunSyncTask(*UtilsExtension_backend_runner_.p(), {
                function_fn::__Cr_ctor_Lambda_void_Lambda_647_36be0(
                    t_1.p(),
                    UtilsExtension_DisconnectSession_Lambda {
                        session_id: &raw mut session_id,
                        context_task_runner: &raw mut context_task_runner,
                        state: &raw mut state,
                    },
                );
                t_1.live()
            });
        }
        ReturnValue_Value::Set_String_(
            &mut FunctionCallbackInfo_Value::GetReturnValue(info),
            ToV8String_vector_u8_ref(FunctionCallbackInfo_Value::GetIsolate(info), &raw const state),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsExtension_DisconnectSession_Lambda {
    pub session_id: *mut i32,
    pub context_task_runner: *mut *mut TaskRunner,
    pub state: *mut vector_u8,
}

impl UtilsExtension_DisconnectSession_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        {
            rt::temp!(t_1, vector_u8);
            vector_u8::__Cr_op_assign_vector_u8_ref_1d503((*this).state, {
                InspectorIsolateData::DisconnectSession(
                    t_1.p(),
                    data,
                    *(*this).session_id,
                    *(*this).context_task_runner,
                );
                t_1.live()
            })
        };
    }
}

impl UtilsExtension {
    #[inline]
    pub unsafe fn SendMessageToBackend(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 2
            || !Value::IsInt32(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)))
        {
            rt::fatal!(V8_Fatal, c"Internal error: sendMessageToBackend(session_id, message).");
        }
        {
            rt::temp!(t_1, __Cr_vector_u16_afb8d);
            rt::temp!(t_2, unique_ptr_SendMessageToBackendTask);
            TaskRunner::Append(
                *UtilsExtension_backend_runner_.p(),
                unique_ptr_Task::new_75a1({
                    *t_2.p() = make_unique_03e3(
                        Int32::Value(Local_Int32::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0).As_Int32())),
                        {
                            ToVector(
                                t_1.p(),
                                FunctionCallbackInfo_Value::GetIsolate(info),
                                FunctionCallbackInfo_Value::op_index(info, 1).As_String_(),
                            );
                            t_1.live()
                        },
                    );
                    t_2.live()
                }),
            );
        }
    }

    #[inline]
    pub unsafe fn InterruptForMessages(info: *const FunctionCallbackInfo_Value) {
        TaskRunner::InterruptForMessages(*UtilsExtension_backend_runner_.p());
    }

    #[inline]
    pub unsafe fn WaitForDebugger(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 2
            || !Value::IsInt32(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
            || !Value::IsFunction(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)))
        {
            rt::fatal!(V8_Fatal, c"Internal error: waitForDebugger(context_group_id, callback).");
        }
        let context_group_id =
            Int32::Value(Local_Int32::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0).As_Int32()));
        {
            rt::large_temp!(t_1, function_fn);
            RunSimpleAsyncTask(
                *UtilsExtension_backend_runner_.p(),
                {
                    function_fn::__Cr_ctor_Lambda_void_Lambda_647_c4370(
                        t_1.p(),
                        UtilsExtension_WaitForDebugger_Lambda { context_group_id },
                    );
                    t_1.live()
                },
                FunctionCallbackInfo_Value::op_index(info, 1).As_Function(),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsExtension_WaitForDebugger_Lambda {
    pub context_group_id: i32,
}

impl UtilsExtension_WaitForDebugger_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        InspectorIsolateData::WaitForDebugger(data, (*this).context_group_id);
    }
}

pub static UtilsExtension_backend_runner_: rt::Global<*mut TaskRunner> =
    rt::Global::new(std::ptr::null_mut::<TaskRunner>());

pub unsafe fn StrictAccessCheck(
    accessing_context: Local_Context,
    accessed_object: Local_Object,
    data: Local_Value,
) -> bool {
    rt::check!(accessing_context.base.base.IsEmpty(), V8_Fatal, c"accessing_context.IsEmpty()");
    accessing_context.base.base.IsEmpty()
}

pub unsafe fn StrictAccessCheck_plain(p0: usize, p1: usize, p2: usize) -> bool {
    StrictAccessCheck(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleExtension {
    pub base: InspectorIsolateData_SetupGlobalTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleExtension_vtable {
    pub destroy: unsafe fn(*mut ConsoleExtension),
    pub delete: unsafe fn(*mut ConsoleExtension),
    pub Run: unsafe fn(*mut ConsoleExtension, *mut Isolate, usize),
}

pub static ConsoleExtension_VTABLE: rt::Const<(rt::VTable<ConsoleExtension_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConsoleExtension_vtable {
        destroy: ConsoleExtension::dtor,
        delete: |p0| unsafe {
            ConsoleExtension::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: |p0, p1, p2| unsafe { ConsoleExtension::Run(p0, p1, rt::same_bytes(p2)) },
    },
},));

impl ConsoleExtension {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: InspectorIsolateData_SetupGlobalTask::new() };
        this.base.vptr = &raw const ConsoleExtension_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InspectorIsolateData_SetupGlobalTask::dtor(this as *mut InspectorIsolateData_SetupGlobalTask);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, isolate: *mut Isolate, global: Local_ObjectTemplate) {
        let name =
            String_::NewFromUtf8Literal_8(isolate, c"console".as_ptr() as *const [i8; 8], new_string_type::kNormal);
        Template::SetNativeDataProperty(
            Local_ObjectTemplate::op_arrow(&raw const global) as *mut Template,
            Local_Name::new_String_(name),
            Some(Self::ConsoleGetterCallback_plain),
            None,
            Local_Data::new(),
            DontEnum,
            side_effect_type::kHasSideEffect,
            side_effect_type::kHasSideEffect,
        );
    }

    #[inline]
    pub unsafe fn ConsoleGetterCallback(p1: Local_Name, info: *const PropertyCallbackInfo_Value) {
        let isolate = PropertyCallbackInfo_Value::GetIsolate(info);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let context = Isolate::GetCurrentContext(isolate);
        let name =
            String_::NewFromUtf8Literal_8(isolate, c"console".as_ptr() as *const [i8; 8], new_string_type::kNormal);
        let console: Local_Object = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local_Object::op_arrow(&Context::GetExtrasBindingObject(Local_Context::op_arrow(&raw const context))),
            context,
            Local_Value::new_String_(name),
        ))
        .As_Object();
        ReturnValue_Value::Set_Object(&mut PropertyCallbackInfo_Value::GetReturnValue(info), console);
    }

    pub unsafe fn ConsoleGetterCallback_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
        Self::ConsoleGetterCallback(rt::same_bytes(p0), p1)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorExtension {
    pub base: InspectorIsolateData_SetupGlobalTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorExtension_vtable {
    pub destroy: unsafe fn(*mut InspectorExtension),
    pub delete: unsafe fn(*mut InspectorExtension),
    pub Run: unsafe fn(*mut InspectorExtension, *mut Isolate, usize),
}

pub static InspectorExtension_VTABLE: rt::Const<(rt::VTable<InspectorExtension_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InspectorExtension_vtable {
            destroy: InspectorExtension::dtor,
            delete: |p0| unsafe {
                InspectorExtension::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0, p1, p2| unsafe { InspectorExtension::Run(p0, p1, rt::same_bytes(p2)) },
        },
    },));

impl InspectorExtension {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: InspectorIsolateData_SetupGlobalTask::new() };
        this.base.vptr = &raw const InspectorExtension_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InspectorIsolateData_SetupGlobalTask::dtor(this as *mut InspectorIsolateData_SetupGlobalTask);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, isolate: *mut Isolate, global: Local_ObjectTemplate) {
        let inspector = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            isolate,
            c"fireContextCreated".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::FireContextCreated),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            isolate,
            c"fireContextDestroyed".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::FireContextDestroyed),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            isolate,
            c"freeContext".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::FreeContext),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            isolate,
            c"addInspectedObject".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::AddInspectedObject),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            isolate,
            c"setMaxAsyncTaskStacks".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::SetMaxAsyncTaskStacks),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            isolate,
            c"dumpAsyncTaskStacksStateForTest".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::DumpAsyncTaskStacksStateForTest),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            isolate,
            c"breakProgram".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::BreakProgram),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            isolate,
            c"createObjectWithStrictCheck".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::CreateObjectWithStrictCheck),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            isolate,
            c"callWithScheduledBreak".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::CallWithScheduledBreak),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            isolate,
            c"markObjectAsNotInspectable".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::MarkObjectAsNotInspectable),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            isolate,
            c"createObjectWithNativeDataProperty".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::CreateObjectWithNativeDataProperty),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            isolate,
            c"storeCurrentStackTrace".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::StoreCurrentStackTrace),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            isolate,
            c"externalAsyncTaskStarted".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::ExternalAsyncTaskStarted),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            isolate,
            c"externalAsyncTaskFinished".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::ExternalAsyncTaskFinished),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            isolate,
            c"scheduleWithAsyncStack".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::ScheduleWithAsyncStack),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            isolate,
            c"setAllowCodeGenerationFromStrings".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::SetAllowCodeGenerationFromStrings),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            isolate,
            c"setResourceNamePrefix".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::SetResourceNamePrefix),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            isolate,
            c"newExceptionWithMetaData".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::newExceptionWithMetaData),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            isolate,
            c"callbackForTests".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::CallbackForTests),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            isolate,
            c"runNestedMessageLoop".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::RunNestedMessageLoop),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            isolate,
            c"disconnectSession".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(Self::DisconnectSession),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const global) as *mut Template,
            isolate,
            c"inspector".as_ptr(),
            Local_Data::new_ObjectTemplate(inspector),
            None_,
        );
    }

    #[inline]
    pub unsafe fn FireContextCreated(info: *const FunctionCallbackInfo_Value) {
        let context = Isolate::GetCurrentContext(FunctionCallbackInfo_Value::GetIsolate(info));
        let data = InspectorIsolateData::FromContext(context);
        InspectorIsolateData::FireContextCreated(
            data,
            context,
            InspectorIsolateData::GetContextGroupId(data, context),
            StringView::new(),
        );
    }

    #[inline]
    pub unsafe fn FireContextDestroyed(info: *const FunctionCallbackInfo_Value) {
        let context = Isolate::GetCurrentContext(FunctionCallbackInfo_Value::GetIsolate(info));
        let data = InspectorIsolateData::FromContext(context);
        InspectorIsolateData::FireContextDestroyed(data, context);
    }

    #[inline]
    pub unsafe fn FreeContext(info: *const FunctionCallbackInfo_Value) {
        let context = Isolate::GetCurrentContext(FunctionCallbackInfo_Value::GetIsolate(info));
        let data = InspectorIsolateData::FromContext(context);
        InspectorIsolateData::FreeContext(data, context);
    }

    #[inline]
    pub unsafe fn AddInspectedObject(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 2
            || !Value::IsInt32(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            rt::fatal!(V8_Fatal, c"Internal error: addInspectedObject(session_id, object).");
        }
        let context = Isolate::GetCurrentContext(FunctionCallbackInfo_Value::GetIsolate(info));
        let data = InspectorIsolateData::FromContext(context);
        InspectorIsolateData::AddInspectedObject(
            data,
            Int32::Value(Local_Int32::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0).As_Int32())),
            FunctionCallbackInfo_Value::op_index(info, 1),
        );
    }

    #[inline]
    pub unsafe fn SetMaxAsyncTaskStacks(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 1
            || !Value::IsInt32(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            rt::fatal!(V8_Fatal, c"Internal error: setMaxAsyncTaskStacks(max).");
        }
        InspectorIsolateData::SetMaxAsyncTaskStacksForTest(
            InspectorIsolateData::FromContext(Isolate::GetCurrentContext(FunctionCallbackInfo_Value::GetIsolate(info))),
            Int32::Value(Local_Int32::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0).As_Int32())),
        );
    }

    #[inline]
    pub unsafe fn DumpAsyncTaskStacksStateForTest(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 0 {
            rt::fatal!(V8_Fatal, c"Internal error: dumpAsyncTaskStacksStateForTest().");
        }
        InspectorIsolateData::DumpAsyncTaskStacksStateForTest(InspectorIsolateData::FromContext(
            Isolate::GetCurrentContext(FunctionCallbackInfo_Value::GetIsolate(info)),
        ));
    }

    #[inline]
    pub unsafe fn BreakProgram(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 2
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)))
        {
            rt::fatal!(V8_Fatal, c"Internal error: breakProgram('reason', 'details').");
        }
        let context = Isolate::GetCurrentContext(FunctionCallbackInfo_Value::GetIsolate(info));
        let data = InspectorIsolateData::FromContext(context);
        let mut reason = rt::room!(__Cr_vector_u16_afb8d);
        ToVector(
            &raw mut reason,
            FunctionCallbackInfo_Value::GetIsolate(info),
            FunctionCallbackInfo_Value::op_index(info, 0).As_String_(),
        );
        let _reason = rt::guard(&raw mut reason);
        let reason_view = StringView::new_u16_ptr(
            __Cr_vector_u16_afb8d::data(&raw mut reason),
            __Cr_vector_u16_afb8d::size(&raw const reason),
        );
        let mut details = rt::room!(__Cr_vector_u16_afb8d);
        ToVector(
            &raw mut details,
            FunctionCallbackInfo_Value::GetIsolate(info),
            FunctionCallbackInfo_Value::op_index(info, 1).As_String_(),
        );
        let _details = rt::guard(&raw mut details);
        let details_view = StringView::new_u16_ptr(
            __Cr_vector_u16_afb8d::data(&raw mut details),
            __Cr_vector_u16_afb8d::size(&raw const details),
        );
        InspectorIsolateData::BreakProgram(
            data,
            InspectorIsolateData::GetContextGroupId(data, context),
            &raw const reason_view,
            &raw const details_view,
        );
    }

    #[inline]
    pub unsafe fn CreateObjectWithStrictCheck(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 0 {
            rt::fatal!(V8_Fatal, c"Internal error: createObjectWithStrictCheck().");
        }
        let templ = ObjectTemplate::New(FunctionCallbackInfo_Value::GetIsolate(info), Local_FunctionTemplate::new());
        ObjectTemplate::SetAccessCheckCallback(
            Local_ObjectTemplate::op_arrow(&raw const templ),
            Some(StrictAccessCheck_plain),
            Local_Value::new(),
        );
        ReturnValue_Value::Set_Object(
            &mut FunctionCallbackInfo_Value::GetReturnValue(info),
            MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(
                Local_ObjectTemplate::op_arrow(&raw const templ),
                Isolate::GetCurrentContext(FunctionCallbackInfo_Value::GetIsolate(info)),
            )),
        );
    }

    #[inline]
    pub unsafe fn CallWithScheduledBreak(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 3
            || !Value::IsFunction(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)))
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 2)))
        {
            rt::fatal!(V8_Fatal, c"Internal error: callWithScheduledBreak('reason', 'details').");
        }
        let mut reason = rt::room!(__Cr_vector_u16_afb8d);
        ToVector(
            &raw mut reason,
            FunctionCallbackInfo_Value::GetIsolate(info),
            FunctionCallbackInfo_Value::op_index(info, 1).As_String_(),
        );
        let _reason = rt::guard(&raw mut reason);
        let reason_view = StringView::new_u16_ptr(
            __Cr_vector_u16_afb8d::data(&raw mut reason),
            __Cr_vector_u16_afb8d::size(&raw const reason),
        );
        let mut details = rt::room!(__Cr_vector_u16_afb8d);
        ToVector(
            &raw mut details,
            FunctionCallbackInfo_Value::GetIsolate(info),
            FunctionCallbackInfo_Value::op_index(info, 2).As_String_(),
        );
        let _details = rt::guard(&raw mut details);
        let details_view = StringView::new_u16_ptr(
            __Cr_vector_u16_afb8d::data(&raw mut details),
            __Cr_vector_u16_afb8d::size(&raw const details),
        );
        let context = Isolate::GetCurrentContext(FunctionCallbackInfo_Value::GetIsolate(info));
        let data = InspectorIsolateData::FromContext(context);
        let context_group_id = InspectorIsolateData::GetContextGroupId(data, context);
        InspectorIsolateData::SchedulePauseOnNextStatement(
            data,
            context_group_id,
            &raw const reason_view,
            &raw const details_view,
        );
        let mut result = MaybeLocal_Value::new();
        result = Function::Call(
            Local_Function::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0).As_Function()),
            context,
            Local_Value::new_Object(Context::Global(Local_Context::op_arrow(&raw const context))),
            0,
            std::ptr::null_mut::<Local_Value>(),
        );
        InspectorIsolateData::CancelPauseOnNextStatement(data, context_group_id);
    }

    #[inline]
    pub unsafe fn MarkObjectAsNotInspectable(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 1
            || !Value::IsObject(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            rt::fatal!(V8_Fatal, c"Internal error: markObjectAsNotInspectable(object).");
        }
        let object: Local_Object = FunctionCallbackInfo_Value::op_index(info, 0).As_Object();
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let notInspectablePrivate = Private::ForApi(isolate, ToV8String(isolate, c"notInspectable".as_ptr()));
        Maybe_bool::ToChecked(&Object::SetPrivate(
            Local_Object::op_arrow(&raw const object),
            Isolate::GetCurrentContext(isolate),
            notInspectablePrivate,
            Local_Value::new_Boolean(True(isolate)),
        ));
    }

    #[inline]
    pub unsafe fn CreateObjectWithNativeDataProperty(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 2
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
            || !Value::IsBoolean(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)))
        {
            rt::fatal!(V8_Fatal, c"Internal error: createObjectWithNativeDataProperty('accessor name', hasSetter)\n");
        }
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let templ = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
        if Boolean::Value(Local_Boolean::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1).As_Boolean())) {
            Template::SetNativeDataProperty(
                Local_ObjectTemplate::op_arrow(&raw const templ) as *mut Template,
                Local_Name::new_String_(Local_String_::Cast_Value(FunctionCallbackInfo_Value::op_index(info, 0))),
                Some(Self::AccessorGetter_plain),
                Some(Self::AccessorSetter_plain),
                Local_Data::new(),
                None_,
                side_effect_type::kHasSideEffect,
                side_effect_type::kHasSideEffect,
            );
        } else {
            Template::SetNativeDataProperty(
                Local_ObjectTemplate::op_arrow(&raw const templ) as *mut Template,
                Local_Name::new_String_(Local_String_::Cast_Value(FunctionCallbackInfo_Value::op_index(info, 0))),
                Some(Self::AccessorGetter_plain),
                None,
                Local_Data::new(),
                None_,
                side_effect_type::kHasSideEffect,
                side_effect_type::kHasSideEffect,
            );
        }
        ReturnValue_Value::Set_Object(
            &mut FunctionCallbackInfo_Value::GetReturnValue(info),
            MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(
                Local_ObjectTemplate::op_arrow(&raw const templ),
                Isolate::GetCurrentContext(isolate),
            )),
        );
    }

    #[inline]
    pub unsafe fn AccessorGetter(property: Local_Name, info: *const PropertyCallbackInfo_Value) {
        let isolate = PropertyCallbackInfo_Value::GetIsolate(info);
        Isolate::ThrowError_17(isolate, c"Getter is called".as_ptr() as *const [i8; 17]);
    }

    pub unsafe fn AccessorGetter_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
        Self::AccessorGetter(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn AccessorSetter(property: Local_Name, value: Local_Value, info: *const PropertyCallbackInfo_Boolean) {
        let isolate = PropertyCallbackInfo_Boolean::GetIsolate(info);
        Isolate::ThrowError_17(isolate, c"Setter is called".as_ptr() as *const [i8; 17]);
    }

    pub unsafe fn AccessorSetter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo_Boolean) {
        Self::AccessorSetter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn StoreCurrentStackTrace(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 1
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            rt::fatal!(V8_Fatal, c"Internal error: storeCurrentStackTrace('description')\n");
        }
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let context = Isolate::GetCurrentContext(isolate);
        let data = InspectorIsolateData::FromContext(context);
        let mut description = rt::room!(__Cr_vector_u16_afb8d);
        ToVector(&raw mut description, isolate, FunctionCallbackInfo_Value::op_index(info, 0).As_String_());
        let _description = rt::guard(&raw mut description);
        let description_view = StringView::new_u16_ptr(
            __Cr_vector_u16_afb8d::data(&raw mut description),
            __Cr_vector_u16_afb8d::size(&raw const description),
        );
        let id = InspectorIsolateData::StoreCurrentStackTrace(data, &raw const description_view);
        let buffer = ArrayBuffer::New_usize(
            isolate,
            size_of::<V8StackTraceId>(),
            backing_store_initialization_mode::kZeroInitialized,
        );
        V8StackTraceId::op_assign(
            BackingStore::Data(
                rt::scoped(ArrayBufferBase::GetBackingStore(
                    Local_ArrayBuffer::op_arrow(&raw const buffer) as *mut ArrayBufferBase
                ))
                .0
                .op_arrow(),
            ) as *mut V8StackTraceId,
            &raw const id,
        );
        ReturnValue_Value::Set_ArrayBuffer(&mut FunctionCallbackInfo_Value::GetReturnValue(info), buffer);
    }

    #[inline]
    pub unsafe fn ExternalAsyncTaskStarted(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 1
            || !Value::IsArrayBuffer(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            rt::fatal!(V8_Fatal, c"Internal error: externalAsyncTaskStarted(id)\n");
        }
        let context = Isolate::GetCurrentContext(FunctionCallbackInfo_Value::GetIsolate(info));
        let data = InspectorIsolateData::FromContext(context);
        let id = BackingStore::Data(
            rt::scoped(ArrayBufferBase::GetBackingStore(Local_ArrayBuffer::op_arrow(
                &FunctionCallbackInfo_Value::op_index(info, 0).As_ArrayBuffer(),
            ) as *mut ArrayBufferBase))
            .0
            .op_arrow(),
        ) as *mut V8StackTraceId;
        InspectorIsolateData::ExternalAsyncTaskStarted(data, id);
    }

    #[inline]
    pub unsafe fn ExternalAsyncTaskFinished(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 1
            || !Value::IsArrayBuffer(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            rt::fatal!(V8_Fatal, c"Internal error: externalAsyncTaskFinished(id)\n");
        }
        let context = Isolate::GetCurrentContext(FunctionCallbackInfo_Value::GetIsolate(info));
        let data = InspectorIsolateData::FromContext(context);
        let id = BackingStore::Data(
            rt::scoped(ArrayBufferBase::GetBackingStore(Local_ArrayBuffer::op_arrow(
                &FunctionCallbackInfo_Value::op_index(info, 0).As_ArrayBuffer(),
            ) as *mut ArrayBufferBase))
            .0
            .op_arrow(),
        ) as *mut V8StackTraceId;
        InspectorIsolateData::ExternalAsyncTaskFinished(data, id);
    }

    #[inline]
    pub unsafe fn ScheduleWithAsyncStack(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 3
            || !Value::IsFunction(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)))
            || !Value::IsBoolean(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 2)))
        {
            rt::fatal!(V8_Fatal, c"Internal error: scheduleWithAsyncStack(function, 'task-name', with_empty_stack).");
        }
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let context = Isolate::GetCurrentContext(isolate);
        let data = InspectorIsolateData::FromContext(context);
        let context_group_id = InspectorIsolateData::GetContextGroupId(data, context);
        let with_empty_stack =
            Boolean::Value(Local_Boolean::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 2).As_Boolean()));
        if with_empty_stack {
            Context::Exit(Local_Context::op_arrow(&raw const context));
        }
        let mut task_name = rt::room!(__Cr_vector_u16_afb8d);
        ToVector(&raw mut task_name, isolate, FunctionCallbackInfo_Value::op_index(info, 1).As_String_());
        let _task_name = rt::guard(&raw mut task_name);
        let task_name_view = StringView::new_u16_ptr(
            __Cr_vector_u16_afb8d::data(&raw mut task_name),
            __Cr_vector_u16_afb8d::size(&raw const task_name),
        );
        RunAsyncTask(
            InspectorIsolateData::task_runner(data),
            &raw const task_name_view,
            unique_ptr_Task::new_SetTimeoutTask_afca(
                &mut rt::scoped(make_unique_SetTimeoutTask_7763(
                    context_group_id,
                    isolate,
                    Local_Function::Cast_Value(FunctionCallbackInfo_Value::op_index(info, 0)),
                ))
                .0,
            ),
        );
        if with_empty_stack {
            Context::Enter(Local_Context::op_arrow(&raw const context));
        }
    }

    #[inline]
    pub unsafe fn SetAllowCodeGenerationFromStrings(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 1
            || !Value::IsBoolean(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            rt::fatal!(V8_Fatal, c"Internal error: setAllowCodeGenerationFromStrings(allow).");
        }
        Context::AllowCodeGenerationFromStrings(
            Local_Context::op_arrow(&Isolate::GetCurrentContext(FunctionCallbackInfo_Value::GetIsolate(info))),
            Boolean::Value(Local_Boolean::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0).As_Boolean())),
        );
    }

    #[inline]
    pub unsafe fn SetResourceNamePrefix(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 1
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            rt::fatal!(V8_Fatal, c"Internal error: setResourceNamePrefix('prefix').");
        }
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let context = Isolate::GetCurrentContext(isolate);
        let data = InspectorIsolateData::FromContext(context);
        InspectorIsolateData::SetResourceNamePrefix(
            data,
            Local_String_::Cast_Value(FunctionCallbackInfo_Value::op_index(info, 0)),
        );
    }

    #[inline]
    pub unsafe fn newExceptionWithMetaData(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 3
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)))
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 2)))
        {
            rt::fatal!(V8_Fatal, c"Internal error: newExceptionWithMetaData('message', 'key', 'value').");
        }
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let context = Isolate::GetCurrentContext(isolate);
        let data = InspectorIsolateData::FromContext(context);
        let error = Exception::Error(FunctionCallbackInfo_Value::op_index(info, 0).As_String_(), Local_Value::new());
        rt::check!(
            InspectorIsolateData::AssociateExceptionData(
                data,
                error,
                Local_Name::new_String_(FunctionCallbackInfo_Value::op_index(info, 1).As_String_()),
                Local_Value::new_String_(FunctionCallbackInfo_Value::op_index(info, 2).As_String_())
            ),
            V8_Fatal,
            c"data->AssociateExceptionData(error, info[1].As<v8::String>(), info[2].As<v8::String>())"
        );
        ReturnValue_Value::Set_Value(&mut FunctionCallbackInfo_Value::GetReturnValue(info), error);
    }

    #[inline]
    pub unsafe fn CallbackForTests(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 1
            || !Value::IsFunction(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            rt::fatal!(V8_Fatal, c"Internal error: callbackForTests(function).");
        }
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let context = Isolate::GetCurrentContext(isolate);
        let callback = Local_Function::Cast_Value(FunctionCallbackInfo_Value::op_index(info, 0));
        let mut result = Local_Value::new();
        if MaybeLocal_Value::ToLocal_Value(
            &Function::Call(
                Local_Function::op_arrow(&raw const callback),
                context,
                Local_Value::new_Primitive(Undefined(isolate)),
                0,
                std::ptr::null_mut::<Local_Value>(),
            ),
            &raw mut result,
        ) {
            ReturnValue_Value::Set_Value(&mut FunctionCallbackInfo_Value::GetReturnValue(info), result);
        }
    }

    #[inline]
    pub unsafe fn RunNestedMessageLoop(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let context = Isolate::GetCurrentContext(isolate);
        let data = InspectorIsolateData::FromContext(context);
        TaskRunner::RunMessageLoop(InspectorIsolateData::task_runner(data), true);
    }

    #[inline]
    pub unsafe fn DisconnectSession(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 1
            || !Value::IsInt32(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            rt::fatal!(V8_Fatal, c"Internal error: disconnectSession(session_id).");
        }
        let context = Isolate::GetCurrentContext(FunctionCallbackInfo_Value::GetIsolate(info));
        let data = InspectorIsolateData::FromContext(context);
        {
            let mut t_2 = rt::room!(Local_Int32);
            rt::temp!(t_1, vector_u8);
            InspectorIsolateData::DisconnectSession(
                t_1.p(),
                data,
                Int32::Value(Local_Int32::op_arrow({
                    t_2 = FunctionCallbackInfo_Value::op_index(info, 0).As_Int32();
                    &raw const t_2
                })),
                InspectorIsolateData::task_runner(data),
            );
            t_1.live()
        };
    }
}

pub unsafe fn InspectorTestMain(mut argc: i32, argv: *mut *mut i8) -> i32 {
    rt::check!(
        V8::InitializeICUDefaultLocation(*argv.add(0), std::ptr::null::<i8>()),
        V8_Fatal,
        c"v8::V8::InitializeICUDefaultLocation(argv[0])"
    );
    let mut platform = NewDefaultPlatform(
        0,
        idle_task_support::kDisabled,
        in_process_stack_dumping::kDisabled,
        __Cr_unique_ptr_TracingController_f7ec3::new_a289(),
        priority_mode::kDontApply,
    );
    let _platform = rt::guard(&raw mut platform);
    V8::InitializePlatform(platform.get());
    FlagValue_const_i8_ptr::Overwrite(&raw mut (*v8_flags.p()).flag_processing_mode, c"abort-on-error".as_ptr());
    V8::SetFlagsFromCommandLine(&raw mut argc, argv, true);
    V8::InitializeExternalStartupData(*argv.add(0));
    V8::Initialize();
    let mut enable_wasm_trap_handler: bool = true;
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
        i = i.wrapping_add(1);
    }
    if enable_wasm_trap_handler {
        // Enable the WebAssembly trap handler in inspector-test to match d8/Chrome.
        V8::EnableWebAssemblyTrapHandler(true);
    }
    DisableEmbeddedBlobRefcounting();
    rt::large!(ready_semaphore, Semaphore);
    Semaphore::ctor(ready_semaphore, 0);
    let _ready_semaphore = rt::guard(ready_semaphore);
    let mut startup_data = StartupData { data: std::ptr::null::<i8>(), raw_size: 0 };
    let mut i: i32 = 1;
    while i < argc {
        'next: {
            if (*argv.offset(i as isize)).is_null() {
                break 'next;
            }
            if strcmp(*argv.offset(i as isize), c"--embed".as_ptr()) == 0 {
                let v_1 = i;
                i = v_1.wrapping_add(1);
                *argv.offset(v_1 as isize) = std::ptr::null_mut::<i8>();
                rt::printf(c"Embedding script '%s'\n".as_ptr(), rt::va!(*argv.offset(i as isize)));
                startup_data = CreateSnapshotDataBlobInternalForInspectorTest(
                    snapshot_creator_function_code_handling::kClear,
                    *argv.offset(i as isize),
                );
                *argv.offset(i as isize) = std::ptr::null_mut::<i8>();
            }
        }
        i = i.wrapping_add(1);
    }
    {
        let mut frontend_extensions = vector_unique_ptr_SetupGlobalTask::new();
        let _frontend_extensions = rt::guard(&raw mut frontend_extensions);
        vector_unique_ptr_SetupGlobalTask::emplace_back_GlobalToStringTagExtension_ptr(
            &raw mut frontend_extensions,
            &mut rt::new_at(
                rt::operator_new(size_of::<GlobalToStringTagExtension>()) as *mut GlobalToStringTagExtension,
                GlobalToStringTagExtension::new(),
            ),
        );
        vector_unique_ptr_SetupGlobalTask::__Cr_emplace_back_UtilsExtension_ptr_UtilsExtension_ptr_ref_1084_ddfe0(
            &raw mut frontend_extensions,
            &mut rt::new_at(
                rt::operator_new(size_of::<UtilsExtension>()) as *mut UtilsExtension,
                UtilsExtension::new(),
            ),
        );
        vector_unique_ptr_SetupGlobalTask::emplace_back_ConsoleExtension_ptr(
            &raw mut frontend_extensions,
            &mut rt::new_at(
                rt::operator_new(size_of::<ConsoleExtension>()) as *mut ConsoleExtension,
                ConsoleExtension::new(),
            ),
        );
        rt::large!(frontend_runner, TaskRunner);
        TaskRunner::ctor(
            frontend_runner,
            &mut rt::scoped(vector_unique_ptr_SetupGlobalTask::new_vector_unique_ptr_SetupGlobalTask_ref(
                &raw mut frontend_extensions,
            ))
            .0,
            kFailOnUncaughtExceptions,
            ready_semaphore,
            if !startup_data.data.is_null() { &raw mut startup_data } else { std::ptr::null_mut::<StartupData>() },
            kNoInspector,
        );
        let _frontend_runner = rt::guard(frontend_runner);
        Semaphore::Wait(ready_semaphore);
        let mut frontend_context_group_id: i32 = 0;
        {
            rt::large_temp!(t_5, function_fn);
            function_fn::__Cr_ctor_Lambda_void_Lambda_647_34267(
                t_5.p(),
                InspectorTestMain_Lambda { frontend_context_group_id: &raw mut frontend_context_group_id },
            );
            RunSyncTask(frontend_runner, t_5.live());
        }
        let mut backend_extensions = vector_unique_ptr_SetupGlobalTask::new();
        let _backend_extensions = rt::guard(&raw mut backend_extensions);
        vector_unique_ptr_SetupGlobalTask::emplace_back_GlobalToStringTagExtension_ptr(
            &raw mut backend_extensions,
            &mut rt::new_at(
                rt::operator_new(size_of::<GlobalToStringTagExtension>()) as *mut GlobalToStringTagExtension,
                GlobalToStringTagExtension::new(),
            ),
        );
        vector_unique_ptr_SetupGlobalTask::emplace_back_SetTimeoutExtension_ptr(
            &raw mut backend_extensions,
            &mut rt::new_at(
                rt::operator_new(size_of::<SetTimeoutExtension>()) as *mut SetTimeoutExtension,
                SetTimeoutExtension::new(),
            ),
        );
        vector_unique_ptr_SetupGlobalTask::emplace_back_ConsoleExtension_ptr(
            &raw mut backend_extensions,
            &mut rt::new_at(
                rt::operator_new(size_of::<ConsoleExtension>()) as *mut ConsoleExtension,
                ConsoleExtension::new(),
            ),
        );
        vector_unique_ptr_SetupGlobalTask::__Cr_emplace_back_InspectorExtension_ptr_InspectorExtension_ptr_ref_1084_0714d(&raw mut backend_extensions, &mut rt::new_at(rt::operator_new(size_of::<InspectorExtension>()) as *mut InspectorExtension, InspectorExtension::new()));
        rt::large!(backend_runner, TaskRunner);
        TaskRunner::ctor(
            backend_runner,
            &mut rt::scoped(vector_unique_ptr_SetupGlobalTask::new_vector_unique_ptr_SetupGlobalTask_ref(
                &raw mut backend_extensions,
            ))
            .0,
            kStandardPropagateUncaughtExceptions,
            ready_semaphore,
            if !startup_data.data.is_null() { &raw mut startup_data } else { std::ptr::null_mut::<StartupData>() },
            kWithInspector,
        );
        let _backend_runner = rt::guard(backend_runner);
        Semaphore::Wait(ready_semaphore);
        UtilsExtension::set_backend_task_runner(backend_runner);
        {
            let mut t_11 = rt::room!([*mut TaskRunner; 2]);
            rt::large_temp!(t_10, SmallVector_TaskRunner_ptr_2);
            SmallVector_TaskRunner_ptr_2::ctor_initializer_list_TaskRunner_ptr(
                t_10.p(),
                initializer_list_TaskRunner_ptr {
                    __begin_: {
                        t_11 = [frontend_runner, backend_runner];
                        &raw const t_11
                    } as *const *mut TaskRunner,
                    __size_: 2,
                },
                rt::zeroed!(allocator_TaskRunner_ptr),
            );
            SmallVector_TaskRunner_ptr_2::op_assign(task_runners.p(), t_10.live())
        };
        let mut i: i32 = 1;
        while i < argc {
            'next: {
                // Ignore unknown flags.
                if (*argv.offset(i as isize)).is_null() || *(*argv.offset(i as isize)).add(0) as u8 == b'-' {
                    break 'next;
                }
                let mut exists: bool = false;
                let mut chars = rt::room!(string);
                ReadFile(&raw mut chars, *argv.offset(i as isize), &raw mut exists, true);
                let _chars = rt::guard(&raw mut chars);
                if !exists {
                    V8_Fatal(
                        c"Internal error: script file doesn't exists: %s\n".as_ptr(),
                        rt::va!(*argv.offset(i as isize)),
                    );
                }
                TaskRunner::Append(
                    frontend_runner,
                    unique_ptr_Task::new_a0ba(
                        &mut rt::scoped(make_unique_2650(&raw mut chars, frontend_context_group_id)).0,
                    ),
                );
            }
            i = i.wrapping_add(1);
        }
        Thread::Join(frontend_runner as *mut Thread);
        Thread::Join(backend_runner as *mut Thread);
        if !(startup_data.data as *mut i8).is_null() {
            rt::operator_delete(startup_data.data as *mut rt::c_void);
        }
    }
    FreeCurrentEmbeddedBlob();
    0
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestMain_Lambda {
    pub frontend_context_group_id: *mut i32,
}

impl InspectorTestMain_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        *(*this).frontend_context_group_id = InspectorIsolateData::CreateContextGroup(data);
    }
}

pub unsafe fn main_(argc: i32, argv: *mut *mut i8) -> i32 { InspectorTestMain(argc, argv) }
