// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/inspector-fuzzer.cc

#[cfg(feature = "v8_simple_inspector_fuzzer")]
use crate::test_::fuzzer::inspector_fuzzer::LLVMFuzzerInitialize as LLVMFuzzerInitialize_;
#[cfg(feature = "v8_simple_json_fuzzer")]
use crate::test_::fuzzer::json::LLVMFuzzerInitialize as LLVMFuzzerInitialize_;
#[cfg(feature = "v8_simple_multi_return_fuzzer")]
use crate::test_::fuzzer::multi_return::LLVMFuzzerInitialize as LLVMFuzzerInitialize_;
#[cfg(feature = "v8_simple_parser_fuzzer")]
use crate::test_::fuzzer::parser::LLVMFuzzerInitialize as LLVMFuzzerInitialize_;
#[cfg(feature = "v8_simple_regexp_fuzzer")]
use crate::test_::fuzzer::regexp::LLVMFuzzerInitialize as LLVMFuzzerInitialize_;
#[cfg(feature = "v8_simple_wasm_async_fuzzer")]
use crate::test_::fuzzer::wasm::async_::LLVMFuzzerInitialize as LLVMFuzzerInitialize_;
#[cfg(feature = "v8_simple_wasm_code_fuzzer")]
use crate::test_::fuzzer::wasm::code::LLVMFuzzerInitialize as LLVMFuzzerInitialize_;
#[cfg(feature = "v8_simple_wasm_compile_fuzzer")]
use crate::test_::fuzzer::wasm::compile::LLVMFuzzerInitialize as LLVMFuzzerInitialize_;
#[cfg(feature = "v8_simple_wasm_compile_all_fuzzer")]
use crate::test_::fuzzer::wasm::compile_all::LLVMFuzzerInitialize as LLVMFuzzerInitialize_;
#[cfg(feature = "v8_simple_wasm_compile_revec_fuzzer")]
use crate::test_::fuzzer::wasm::compile_revec::LLVMFuzzerInitialize as LLVMFuzzerInitialize_;
#[cfg(feature = "v8_simple_wasm_compile_simd_fuzzer")]
use crate::test_::fuzzer::wasm::compile_simd::LLVMFuzzerInitialize as LLVMFuzzerInitialize_;
#[cfg(feature = "v8_simple_wasm_compile_wasmgc_fuzzer")]
use crate::test_::fuzzer::wasm::compile_wasmgc::LLVMFuzzerInitialize as LLVMFuzzerInitialize_;
#[cfg(feature = "v8_simple_wasm_deopt_fuzzer")]
use crate::test_::fuzzer::wasm::deopt::LLVMFuzzerInitialize as LLVMFuzzerInitialize_;
#[cfg(feature = "v8_simple_wasm_init_expr_fuzzer")]
use crate::test_::fuzzer::wasm::init_expr::LLVMFuzzerInitialize as LLVMFuzzerInitialize_;
#[cfg(feature = "v8_simple_wasm_module_fuzzer")]
use crate::test_::fuzzer::wasm::module::LLVMFuzzerInitialize as LLVMFuzzerInitialize_;
#[cfg(feature = "v8_simple_wasm_streaming_fuzzer")]
use crate::test_::fuzzer::wasm::streaming::LLVMFuzzerInitialize as LLVMFuzzerInitialize_;
use crate::include::v8_array_buffer::{ArrayBuffer, ArrayBufferBase, BackingStore, backing_store_initialization_mode};
use crate::include::v8_context::Context;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{
    FunctionCallbackInfo_Value, PropertyCallbackInfo_Boolean, PropertyCallbackInfo_Value, ReturnValue_Value,
};
use crate::include::v8_inspector::{StringView, V8EmbedderState, V8StackTraceId};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    Local_ArrayBuffer, Local_Boolean, Local_Context, Local_Data, Local_Function, Local_FunctionTemplate, Local_Int32,
    Local_Name, Local_Object, Local_ObjectTemplate, Local_Signature, Local_String_, Local_Value, MaybeLocal_Object,
    MaybeLocal_Value,
};
use crate::include::v8_maybe::Maybe_bool;
use crate::include::v8_object::{DontDelete, None_, Object, Private, side_effect_type};
use crate::include::v8_primitive::{Boolean, Int32, Integer, True};
use crate::include::v8_snapshot::StartupData;
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Template, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::optional::optional_i32;
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
use crate::src::copies::lib::__vector::vector::{__Cr_vector_u16_afb8d, vector_V8URLBreakpoint, vector_u8};
use crate::test_::common::copies::lib::__functional::function::function_fn;
use crate::test_::common::copies::lib::__memory::allocator::allocator_TaskRunner_ptr;
use crate::test_::common::copies::lib::__memory::shared_ptr::{
    make_shared_e741, shared_ptr_Channel, shared_ptr_FrontendChannelImpl,
};
use crate::test_::common::copies::lib::__memory::unique_ptr::{
    make_unique_03e3, make_unique_72fa, make_unique_8606, make_unique_SetTimeoutTask_7763,
    unique_ptr_ExecuteStringTask, unique_ptr_SendMessageToBackendTask, unique_ptr_Task,
};
use crate::test_::common::copies::lib::__vector::vector::vector_unique_ptr_SetupGlobalTask;
use crate::test_::common::copies::lib::initializer_list::initializer_list_TaskRunner_ptr;
use crate::test_::common::copies::src::base::small_vector::SmallVector_TaskRunner_ptr_2;
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;
use crate::test_::inspector::isolate_data::{
    InspectorIsolateData, InspectorIsolateData_SetupGlobalTask, kNoInspector, kWithInspector,
};
use crate::test_::inspector::task_runner::{TaskRunner, kSuppressUncaughtExceptions};
use crate::test_::inspector::tasks::{RunAsyncTask, RunSyncTask, SetTimeoutExtension};
use crate::test_::inspector::utils::{ToBytes, ToV8String, ToV8String_vector_u8_ref, ToVector};

pub static task_runners: rt::Global<SmallVector_TaskRunner_ptr_2> = rt::Global::zeroed();

pub unsafe fn start_task_runners() {
    SmallVector_TaskRunner_ptr_2::ctor(task_runners.p());
    rt::at_exit(task_runners.p());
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
        let Set = UtilsExtension_Run_Lambda { isolate };
        UtilsExtension_Run_Lambda::call(
            &raw const Set,
            utils,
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
        );
        UtilsExtension_Run_Lambda::call(
            &raw const Set,
            utils,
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
        );
        UtilsExtension_Run_Lambda::call(
            &raw const Set,
            utils,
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
        );
        UtilsExtension_Run_Lambda::call(
            &raw const Set,
            utils,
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
        );
        UtilsExtension_Run_Lambda::call(
            &raw const Set,
            utils,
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
        );
        UtilsExtension_Run_Lambda::call(
            &raw const Set,
            utils,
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
        );
        UtilsExtension_Run_Lambda::call(
            &raw const Set,
            utils,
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
        );
        UtilsExtension_Run_Lambda::call(
            &raw const Set,
            utils,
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
        );
        UtilsExtension_Run_Lambda::call(
            &raw const Set,
            utils,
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
        );
        UtilsExtension_Run_Lambda::call(
            &raw const Set,
            global,
            c"utils".as_ptr(),
            Local_Data::new_ObjectTemplate(utils),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsExtension_Run_Lambda {
    pub isolate: *mut Isolate,
}

impl UtilsExtension_Run_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, tmpl: Local_ObjectTemplate, str_: *const i8, value: Local_Data) {
        // Do not set {ReadOnly}, because fuzzer inputs might overwrite individual
        // methods, or the whole "utils" global. See the
        // `testing/libfuzzer/fuzzers/generate_v8_inspector_fuzzer_corpus.py` file
        // in chromium.
        Template::Set(
            Local_ObjectTemplate::op_arrow(&raw const tmpl) as *mut Template,
            Local_Name::new_String_(ToV8String((*this).isolate, str_)),
            value,
            DontDelete,
        );
    }
}

impl UtilsExtension {
    #[inline]
    pub unsafe fn set_backend_task_runner(runner: *mut TaskRunner) { *UtilsExtension_backend_runner_.p() = runner; }

    #[inline]
    pub unsafe fn Quit(info: *const FunctionCallbackInfo_Value) {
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
    pub unsafe fn CompileAndRunWithOrigin(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 6
            || !Value::IsInt32(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)))
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 2)))
            || !Value::IsInt32(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 3)))
            || !Value::IsInt32(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 4)))
            || !Value::IsBoolean(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 5)))
        {
            return;
        }
        {
            rt::temp!(t_1, __Cr_vector_u16_afb8d);
            rt::temp!(t_2, unique_ptr_ExecuteStringTask);
            TaskRunner::Append(
                *UtilsExtension_backend_runner_.p(),
                unique_ptr_Task::new_a0ba({
                    *t_2.p() = make_unique_72fa(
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
                    );
                    t_2.live()
                }),
            );
        }
    }

    #[inline]
    pub unsafe fn SchedulePauseOnNextStatement(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 3
            || !Value::IsInt32(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)))
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 2)))
        {
            return;
        }
        rt::local!(reason, __Cr_vector_u16_afb8d);
        ToVector(
            reason,
            FunctionCallbackInfo_Value::GetIsolate(info),
            FunctionCallbackInfo_Value::op_index(info, 1).As_String_(),
        );
        let _reason = rt::guard(reason);
        rt::local!(details, __Cr_vector_u16_afb8d);
        ToVector(
            details,
            FunctionCallbackInfo_Value::GetIsolate(info),
            FunctionCallbackInfo_Value::op_index(info, 2).As_String_(),
        );
        let _details = rt::guard(details);
        let mut context_group_id =
            Int32::Value(Local_Int32::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0).As_Int32()));
        {
            rt::temp!(t_1, function_fn);
            RunSyncTask(*UtilsExtension_backend_runner_.p(), {
                function_fn::__Cr_ctor_Lambda_void_Lambda_647_0fd89(
                    t_1.p(),
                    UtilsExtension_SchedulePauseOnNextStatement_Lambda {
                        context_group_id: &raw mut context_group_id,
                        reason,
                        details,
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
            return;
        }
        let mut context_group_id =
            Int32::Value(Local_Int32::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0).As_Int32()));
        {
            rt::temp!(t_1, function_fn);
            RunSyncTask(*UtilsExtension_backend_runner_.p(), {
                function_fn::__Cr_ctor_Lambda_void_Lambda_647_0edda(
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
    pub unsafe fn CreateContextGroup(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 0 {
            return;
        }
        let mut context_group_id: i32 = 0;
        {
            rt::temp!(t_1, function_fn);
            RunSyncTask(*UtilsExtension_backend_runner_.p(), {
                function_fn::__Cr_ctor_Lambda_void_Lambda_647_bfdc9(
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
    pub unsafe fn ResetContextGroup(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 1
            || !Value::IsInt32(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            return;
        }
        let mut context_group_id =
            Int32::Value(Local_Int32::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0).As_Int32()));
        {
            rt::temp!(t_1, function_fn);
            RunSyncTask(*UtilsExtension_backend_runner_.p(), {
                function_fn::__Cr_ctor_Lambda_void_Lambda_647_bfe37(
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
        if FunctionCallbackInfo_Value::Length(info) < 3 || FunctionCallbackInfo_Value::Length(info) > 4 {
            return false;
        }
        if !Value::IsInt32(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)))
            || !Value::IsFunction(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 2)))
        {
            return false;
        }
        FunctionCallbackInfo_Value::Length(info) == 3
            || Value::IsBoolean(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 3)))
    }

    #[inline]
    pub unsafe fn ConnectSession(info: *const FunctionCallbackInfo_Value) {
        if !Self::IsValidConnectSessionArgs(info) {
            return;
        }
        let context = Isolate::GetCurrentContext(FunctionCallbackInfo_Value::GetIsolate(info));
        let mut channel = make_shared_e741(
            InspectorIsolateData::task_runner(InspectorIsolateData::FromContext(context)),
            InspectorIsolateData::GetContextGroupId(InspectorIsolateData::FromContext(context), context),
            FunctionCallbackInfo_Value::GetIsolate(info),
            FunctionCallbackInfo_Value::op_index(info, 2).As_Function(),
        );
        let _channel = rt::guard(&raw mut channel);
        rt::local!(state, vector_u8);
        ToBytes(
            state,
            FunctionCallbackInfo_Value::GetIsolate(info),
            FunctionCallbackInfo_Value::op_index(info, 1).As_String_(),
        );
        let _state = rt::guard(state);
        let context_group_id =
            Int32::Value(Local_Int32::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0).As_Int32()));
        let is_fully_trusted: bool = FunctionCallbackInfo_Value::Length(info) == 3
            || Boolean::Value(Local_Boolean::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 3).As_Boolean()));
        let mut session_id = optional_i32::__Cr_new_c1160();
        {
            rt::temp!(t_1, function_fn);
            RunSyncTask(*UtilsExtension_backend_runner_.p(), {
                function_fn::__Cr_ctor_Lambda_void_Lambda_647_1c7d0(
                    t_1.p(),
                    UtilsExtension_ConnectSession_Lambda {
                        context_group_id,
                        session_id: &raw mut session_id,
                        channel: &raw mut channel,
                        state,
                        is_fully_trusted,
                    },
                );
                t_1.live()
            });
        }
        if session_id.base.base.base.base.base.__Cr_has_value_const_aec2f() {
            ReturnValue_Value::Set_Integer(
                &mut FunctionCallbackInfo_Value::GetReturnValue(info),
                Integer::New(
                    FunctionCallbackInfo_Value::GetIsolate(info),
                    *optional_i32::__Cr_op_deref_ddeea(&raw mut session_id),
                ),
            );
        } else {
            Isolate::ThrowError_35(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"Unable to connect to context group".as_ptr() as *const [i8; 35],
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsExtension_ConnectSession_Lambda {
    pub context_group_id: i32,
    pub session_id: *mut optional_i32,
    pub channel: *mut shared_ptr_FrontendChannelImpl,
    pub state: *mut vector_u8,
    pub is_fully_trusted: bool,
}

impl UtilsExtension_ConnectSession_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        *(*this).session_id = InspectorIsolateData::ConnectSession(
            data,
            (*this).context_group_id,
            &StringView::new_u8_ptr(vector_u8::data((*this).state), vector_u8::size((*this).state)),
            shared_ptr_Channel::new_FrontendChannelImpl_0((*this).channel),
            (*this).is_fully_trusted,
            &mut rt::scoped(V8EmbedderState { urlBreakpoints: vector_V8URLBreakpoint::new() }).0,
        );
    }
}

impl UtilsExtension {
    #[inline]
    pub unsafe fn DisconnectSession(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 1
            || !Value::IsInt32(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            return;
        }
        let mut session_id =
            Int32::Value(Local_Int32::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0).As_Int32()));
        let context = Isolate::GetCurrentContext(FunctionCallbackInfo_Value::GetIsolate(info));
        let mut context_task_runner = InspectorIsolateData::task_runner(InspectorIsolateData::FromContext(context));
        let mut state = vector_u8::new();
        let _state = rt::guard(&raw mut state);
        {
            rt::temp!(t_1, function_fn);
            RunSyncTask(*UtilsExtension_backend_runner_.p(), {
                function_fn::__Cr_ctor_Lambda_void_Lambda_647_a746f(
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
            return;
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
        Template::Set(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            Local_Name::new_String_(ToV8String(isolate, c"fireContextCreated".as_ptr())),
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
        Template::Set(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            Local_Name::new_String_(ToV8String(isolate, c"fireContextDestroyed".as_ptr())),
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
        Template::Set(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            Local_Name::new_String_(ToV8String(isolate, c"freeContext".as_ptr())),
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
        Template::Set(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            Local_Name::new_String_(ToV8String(isolate, c"addInspectedObject".as_ptr())),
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
        Template::Set(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            Local_Name::new_String_(ToV8String(isolate, c"setMaxAsyncTaskStacks".as_ptr())),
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
        Template::Set(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            Local_Name::new_String_(ToV8String(isolate, c"breakProgram".as_ptr())),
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
        Template::Set(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            Local_Name::new_String_(ToV8String(isolate, c"createObjectWithStrictCheck".as_ptr())),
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
        Template::Set(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            Local_Name::new_String_(ToV8String(isolate, c"callWithScheduledBreak".as_ptr())),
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
        Template::Set(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            Local_Name::new_String_(ToV8String(isolate, c"markObjectAsNotInspectable".as_ptr())),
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
        Template::Set(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            Local_Name::new_String_(ToV8String(isolate, c"createObjectWithNativeDataProperty".as_ptr())),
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
        Template::Set(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            Local_Name::new_String_(ToV8String(isolate, c"storeCurrentStackTrace".as_ptr())),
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
        Template::Set(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            Local_Name::new_String_(ToV8String(isolate, c"externalAsyncTaskStarted".as_ptr())),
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
        Template::Set(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            Local_Name::new_String_(ToV8String(isolate, c"externalAsyncTaskFinished".as_ptr())),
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
        Template::Set(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            Local_Name::new_String_(ToV8String(isolate, c"scheduleWithAsyncStack".as_ptr())),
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
        Template::Set(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            Local_Name::new_String_(ToV8String(isolate, c"setAllowCodeGenerationFromStrings".as_ptr())),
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
        Template::Set(
            Local_ObjectTemplate::op_arrow(&raw const inspector) as *mut Template,
            Local_Name::new_String_(ToV8String(isolate, c"setResourceNamePrefix".as_ptr())),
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
        Template::Set(
            Local_ObjectTemplate::op_arrow(&raw const global) as *mut Template,
            Local_Name::new_String_(ToV8String(isolate, c"inspector".as_ptr())),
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
            return;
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
            return;
        }
        InspectorIsolateData::SetMaxAsyncTaskStacksForTest(
            InspectorIsolateData::FromContext(Isolate::GetCurrentContext(FunctionCallbackInfo_Value::GetIsolate(info))),
            Int32::Value(Local_Int32::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0).As_Int32())),
        );
    }

    #[inline]
    pub unsafe fn BreakProgram(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 2
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)))
        {
            return;
        }
        let context = Isolate::GetCurrentContext(FunctionCallbackInfo_Value::GetIsolate(info));
        let data = InspectorIsolateData::FromContext(context);
        rt::local!(reason, __Cr_vector_u16_afb8d);
        ToVector(
            reason,
            FunctionCallbackInfo_Value::GetIsolate(info),
            FunctionCallbackInfo_Value::op_index(info, 0).As_String_(),
        );
        let _reason = rt::guard(reason);
        let reason_view =
            StringView::new_u16_ptr(__Cr_vector_u16_afb8d::data(reason), __Cr_vector_u16_afb8d::size(reason));
        rt::local!(details, __Cr_vector_u16_afb8d);
        ToVector(
            details,
            FunctionCallbackInfo_Value::GetIsolate(info),
            FunctionCallbackInfo_Value::op_index(info, 1).As_String_(),
        );
        let _details = rt::guard(details);
        let details_view =
            StringView::new_u16_ptr(__Cr_vector_u16_afb8d::data(details), __Cr_vector_u16_afb8d::size(details));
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
            return;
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
            return;
        }
        rt::local!(reason, __Cr_vector_u16_afb8d);
        ToVector(
            reason,
            FunctionCallbackInfo_Value::GetIsolate(info),
            FunctionCallbackInfo_Value::op_index(info, 1).As_String_(),
        );
        let _reason = rt::guard(reason);
        let reason_view =
            StringView::new_u16_ptr(__Cr_vector_u16_afb8d::data(reason), __Cr_vector_u16_afb8d::size(reason));
        rt::local!(details, __Cr_vector_u16_afb8d);
        ToVector(
            details,
            FunctionCallbackInfo_Value::GetIsolate(info),
            FunctionCallbackInfo_Value::op_index(info, 2).As_String_(),
        );
        let _details = rt::guard(details);
        let details_view =
            StringView::new_u16_ptr(__Cr_vector_u16_afb8d::data(details), __Cr_vector_u16_afb8d::size(details));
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
            return;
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
            return;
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
            return;
        }
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let context = Isolate::GetCurrentContext(isolate);
        let data = InspectorIsolateData::FromContext(context);
        rt::local!(description, __Cr_vector_u16_afb8d);
        ToVector(description, isolate, FunctionCallbackInfo_Value::op_index(info, 0).As_String_());
        let _description = rt::guard(description);
        let description_view =
            StringView::new_u16_ptr(__Cr_vector_u16_afb8d::data(description), __Cr_vector_u16_afb8d::size(description));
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
            return;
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
            return;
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
            return;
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
        rt::local!(task_name, __Cr_vector_u16_afb8d);
        ToVector(task_name, isolate, FunctionCallbackInfo_Value::op_index(info, 1).As_String_());
        let _task_name = rt::guard(task_name);
        let task_name_view =
            StringView::new_u16_ptr(__Cr_vector_u16_afb8d::data(task_name), __Cr_vector_u16_afb8d::size(task_name));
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
            return;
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
            return;
        }
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let context = Isolate::GetCurrentContext(isolate);
        let data = InspectorIsolateData::FromContext(context);
        InspectorIsolateData::SetResourceNamePrefix(
            data,
            Local_String_::Cast_Value(FunctionCallbackInfo_Value::op_index(info, 0)),
        );
    }
}

pub const kMaxExecutionSeconds: TimeDelta = TimeDelta { delta_: 2000000 };

pub static kMaxExecutionSeconds_: rt::Const<TimeDelta> = rt::Const::new(kMaxExecutionSeconds);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Watchdog {
    pub base: Thread,
    pub semaphore_: *mut Semaphore,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Watchdog_vtable {
    pub destroy: unsafe fn(*mut Watchdog),
    pub delete: unsafe fn(*mut Watchdog),
    pub Run: unsafe fn(*mut Watchdog),
    pub NotifyStartedAndDispatch: unsafe fn(*mut Watchdog),
    pub Dispatch: unsafe fn(*mut Watchdog),
}

impl rt::Destroy for Watchdog {
    #[inline(always)]
    unsafe fn destroy(this: *mut Watchdog) { Watchdog::dtor(this) }
}

pub static Watchdog_VTABLE: rt::Const<(rt::VTable<Watchdog_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Watchdog_vtable {
        destroy: Watchdog::dtor,
        delete: |p0| unsafe {
            Watchdog::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: Watchdog::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl Watchdog {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, semaphore: *mut Semaphore) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"InspectorFuzzerWatchdog".as_ptr(), 0));
        (*this).base.vptr = &raw const Watchdog_VTABLE.0.0.slots as *const rt::Table;
        (*this).semaphore_ = semaphore;
        rt::check!(Thread::Start(this as *mut Thread), V8_Fatal, c"Start()");
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        if Semaphore::WaitFor((*this).semaphore_, kMaxExecutionSeconds_.p()) {
            return;
        }
        for task_runner in rt::values(
            SmallVector_TaskRunner_ptr_2::begin(task_runners.p()),
            SmallVector_TaskRunner_ptr_2::end(task_runners.p()),
        ) {
            TaskRunner::Terminate(task_runner);
        }
    }
}

pub unsafe fn FuzzInspector(data: *const u8, size: usize) {
    rt::local!(ready_semaphore, Semaphore);
    Semaphore::ctor(ready_semaphore, 0);
    let _ready_semaphore = rt::guard(ready_semaphore);
    let mut frontend_extensions = vector_unique_ptr_SetupGlobalTask::new();
    let _frontend_extensions = rt::guard(&raw mut frontend_extensions);
    vector_unique_ptr_SetupGlobalTask::__Cr_emplace_back_UtilsExtension_ptr_UtilsExtension_ptr_ref_1084_7969a(
        &raw mut frontend_extensions,
        &mut rt::new_at(rt::operator_new(size_of::<UtilsExtension>()) as *mut UtilsExtension, UtilsExtension::new()),
    );
    rt::local!(frontend_runner, TaskRunner);
    TaskRunner::ctor(
        frontend_runner,
        &mut rt::scoped(vector_unique_ptr_SetupGlobalTask::new_vector_unique_ptr_SetupGlobalTask_ref(
            &raw mut frontend_extensions,
        ))
        .0,
        kSuppressUncaughtExceptions,
        ready_semaphore,
        std::ptr::null_mut::<StartupData>(),
        kNoInspector,
    );
    let _frontend_runner = rt::guard(frontend_runner);
    Semaphore::Wait(ready_semaphore);
    let mut frontend_context_group_id: i32 = 0;
    {
        rt::temp!(t_2, function_fn);
        function_fn::__Cr_ctor_Lambda_void_Lambda_647_1530b(
            t_2.p(),
            FuzzInspector_Lambda { frontend_context_group_id: &raw mut frontend_context_group_id },
        );
        RunSyncTask(frontend_runner, t_2.live());
    }
    let mut backend_extensions = vector_unique_ptr_SetupGlobalTask::new();
    let _backend_extensions = rt::guard(&raw mut backend_extensions);
    vector_unique_ptr_SetupGlobalTask::emplace_back_SetTimeoutExtension_ptr(
        &raw mut backend_extensions,
        &mut rt::new_at(
            rt::operator_new(size_of::<SetTimeoutExtension>()) as *mut SetTimeoutExtension,
            SetTimeoutExtension::new(),
        ),
    );
    vector_unique_ptr_SetupGlobalTask::__Cr_emplace_back_InspectorExtension_ptr_InspectorExtension_ptr_ref_1084_50780(
        &raw mut backend_extensions,
        &mut rt::new_at(
            rt::operator_new(size_of::<InspectorExtension>()) as *mut InspectorExtension,
            InspectorExtension::new(),
        ),
    );
    rt::local!(backend_runner, TaskRunner);
    TaskRunner::ctor(
        backend_runner,
        &mut rt::scoped(vector_unique_ptr_SetupGlobalTask::new_vector_unique_ptr_SetupGlobalTask_ref(
            &raw mut backend_extensions,
        ))
        .0,
        kSuppressUncaughtExceptions,
        ready_semaphore,
        std::ptr::null_mut::<StartupData>(),
        kWithInspector,
    );
    let _backend_runner = rt::guard(backend_runner);
    Semaphore::Wait(ready_semaphore);
    UtilsExtension::set_backend_task_runner(backend_runner);
    {
        let mut t_6 = rt::room!([*mut TaskRunner; 2]);
        rt::temp!(t_5, SmallVector_TaskRunner_ptr_2);
        SmallVector_TaskRunner_ptr_2::ctor_initializer_list_TaskRunner_ptr(
            t_5.p(),
            initializer_list_TaskRunner_ptr {
                __begin_: {
                    t_6 = [frontend_runner, backend_runner];
                    &raw const t_6
                } as *const *mut TaskRunner,
                __size_: 2,
            },
            rt::zeroed!(allocator_TaskRunner_ptr),
        );
        SmallVector_TaskRunner_ptr_2::op_assign(task_runners.p(), t_5.live())
    };
    rt::local!(watchdog, Watchdog);
    Watchdog::ctor(watchdog, ready_semaphore);
    let _watchdog = rt::guard(watchdog);
    {
        rt::temp!(t_7, string);
        rt::temp!(t_8, unique_ptr_ExecuteStringTask);
        string::ctor_i8_ptr(t_7.p(), data as *const i8, size, rt::zeroed!(allocator_i8));
        *t_8.p() = make_unique_8606(t_7.live(), frontend_context_group_id);
        TaskRunner::Append(frontend_runner, unique_ptr_Task::new_a0ba(t_8.live()));
    }
    Thread::Join(frontend_runner as *mut Thread);
    Thread::Join(backend_runner as *mut Thread);
    Semaphore::Signal(ready_semaphore);
    Thread::Join(watchdog as *mut Thread);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzInspector_Lambda {
    pub frontend_context_group_id: *mut i32,
}

impl FuzzInspector_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        *(*this).frontend_context_group_id = InspectorIsolateData::CreateContextGroup(data);
    }
}

#[cfg(any(
    feature = "v8_simple_inspector_fuzzer",
    feature = "v8_simple_json_fuzzer",
    feature = "v8_simple_parser_fuzzer",
    feature = "v8_simple_regexp_fuzzer",
    feature = "v8_simple_multi_return_fuzzer",
    feature = "v8_simple_wasm_async_fuzzer",
    feature = "v8_simple_wasm_code_fuzzer",
    feature = "v8_simple_wasm_compile_fuzzer",
    feature = "v8_simple_wasm_compile_all_fuzzer",
    feature = "v8_simple_wasm_compile_revec_fuzzer",
    feature = "v8_simple_wasm_compile_simd_fuzzer",
    feature = "v8_simple_wasm_compile_wasmgc_fuzzer",
    feature = "v8_simple_wasm_deopt_fuzzer",
    feature = "v8_simple_wasm_init_expr_fuzzer",
    feature = "v8_simple_wasm_module_fuzzer",
    feature = "v8_simple_wasm_streaming_fuzzer"
))]
#[unsafe(export_name = "LLVMFuzzerInitialize")]
pub unsafe extern "C" fn LLVMFuzzerInitialize_c(p0: *mut i32, p1: *mut *mut *mut i8) -> i32 {
    LLVMFuzzerInitialize_(p0, p1)
}

#[cfg(feature = "v8_simple_inspector_fuzzer")]
pub unsafe fn LLVMFuzzerInitialize(argc: *mut i32, argv: *mut *mut *mut i8) -> i32 {
    FuzzerSupport::InitializeFuzzerSupport(argc, argv);
    0
}

#[cfg(feature = "v8_simple_inspector_fuzzer")]
pub unsafe fn LLVMFuzzerTestOneInput(data: *const u8, size: usize) -> i32 {
    FuzzInspector(data, size);
    0
}
