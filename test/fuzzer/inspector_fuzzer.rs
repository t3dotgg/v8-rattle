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
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo, ReturnValue};
use crate::include::v8_inspector::{StringView, V8EmbedderState, V8Inspector_Channel, V8StackTraceId};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::{DontDelete, None_, Object, Private, side_effect_type};
use crate::include::v8_primitive::{Boolean, Int32, Integer, Name, String_, True};
use crate::include::v8_snapshot::StartupData;
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Signature, Template, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::__functional::function::{__Cr_function_703b7, __policy_storage};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Task_e37ca, make_unique_T_712, unique_ptr_ExecuteStringTask, unique_ptr_SendMessageToBackendTask,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__vector::vector::{vector_JsType, vector_V8URLBreakpoint, vector_u16, vector_unique_ptr_SetupGlobalTask};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::small_vector::{base_SmallVector_fb147, base_kInlineSize_be768};
use crate::test_::common::copies::lib::__memory::shared_ptr::make_shared_e741;
use crate::test_::common::copies::lib::__memory::unique_ptr::{
    make_unique_ExecuteStringTask_0, make_unique_ExecuteStringTask_0_Isolate_ptr,
    make_unique_SendMessageToBackendTask_0,
};
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;
use crate::test_::inspector::frontend_channel::FrontendChannelImpl;
use crate::test_::inspector::isolate_data::{
    InspectorIsolateData, InspectorIsolateData_SetupGlobalTask, kNoInspector, kWithInspector,
};
use crate::test_::inspector::task_runner::{TaskRunner, kSuppressUncaughtExceptions};
use crate::test_::inspector::tasks::{
    ExecuteStringTask, RunAsyncTask, RunSyncTask, SendMessageToBackendTask, SetTimeoutExtension, SetTimeoutTask,
};
use crate::test_::inspector::utils::{ToBytes, ToV8String, ToV8String_vector_u8_ref, ToVector};

pub static task_runners: rt::Global<base_SmallVector_fb147<*mut TaskRunner, 2>> = rt::Global::zeroed();

pub unsafe fn start_task_runners() {
    <base_SmallVector_fb147<*mut TaskRunner, 2>>::ctor::<{ base_kInlineSize_be768 }>(task_runners.p());
    rt::at_exit!(task_runners.p());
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
    pub unsafe fn Run(this: *mut Self, isolate: *mut Isolate, global: Local<ObjectTemplate>) {
        let utils = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
        let Set = UtilsExtension_Run_Lambda { isolate };
        UtilsExtension_Run_Lambda::call(
            &raw const Set,
            utils,
            c"quit".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Self::Quit),
                Local::<Data>::new(),
                Local::<Signature>::new(),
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
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Self::CompileAndRunWithOrigin),
                Local::<Data>::new(),
                Local::<Signature>::new(),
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
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Self::SchedulePauseOnNextStatement),
                Local::<Data>::new(),
                Local::<Signature>::new(),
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
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Self::CancelPauseOnNextStatement),
                Local::<Data>::new(),
                Local::<Signature>::new(),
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
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Self::CreateContextGroup),
                Local::<Data>::new(),
                Local::<Signature>::new(),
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
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Self::ResetContextGroup),
                Local::<Data>::new(),
                Local::<Signature>::new(),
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
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Self::ConnectSession),
                Local::<Data>::new(),
                Local::<Signature>::new(),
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
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Self::DisconnectSession),
                Local::<Data>::new(),
                Local::<Signature>::new(),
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
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Self::SendMessageToBackend),
                Local::<Data>::new(),
                Local::<Signature>::new(),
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
            Local::<Data>::new_T_373::<ObjectTemplate>(utils),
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
    pub unsafe fn call(this: *const Self, tmpl: Local<ObjectTemplate>, str_: *const i8, value: Local<Data>) {
        // Do not set {ReadOnly}, because fuzzer inputs might overwrite individual
        // methods, or the whole "utils" global. See the
        // `testing/libfuzzer/fuzzers/generate_v8_inspector_fuzzer_corpus.py` file
        // in chromium.
        Template::Set(
            Local::<ObjectTemplate>::op_arrow(&raw const tmpl) as *mut Template,
            Local::<Name>::new_T_373::<String_>(ToV8String((*this).isolate, str_)),
            value,
            DontDelete,
        );
    }
}

impl UtilsExtension {
    #[inline]
    pub unsafe fn set_backend_task_runner(runner: *mut TaskRunner) { *UtilsExtension_backend_runner_.p() = runner; }

    #[inline]
    pub unsafe fn Quit(info: *const FunctionCallbackInfo<Value>) {
        // Only terminate, so not join the threads here, since joining concurrently
        // from multiple threads can be undefined behaviour (see pthread_join).
        for task_runner in rt::values(
            <base_SmallVector_fb147<*mut TaskRunner, 2>>::begin(task_runners.p()),
            <base_SmallVector_fb147<*mut TaskRunner, 2>>::end(task_runners.p()),
        ) {
            TaskRunner::Terminate(task_runner);
        }
    }

    #[inline]
    pub unsafe fn CompileAndRunWithOrigin(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::Length(info) != 6
            || !Value::IsInt32(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
            || !Value::IsString(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1)))
            || !Value::IsString(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 2)))
            || !Value::IsInt32(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 3)))
            || !Value::IsInt32(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 4)))
            || !Value::IsBoolean(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 5)))
        {
            return;
        }
        {
            rt::temp!(t_3, vector_u16);
            rt::temp!(t_5, unique_ptr_ExecuteStringTask);
            TaskRunner::Append(
                *UtilsExtension_backend_runner_.p(),
                __Cr_unique_ptr_Task_e37ca::__Cr_new_T_192_5224d::<ExecuteStringTask>({
                    let a_1 = FunctionCallbackInfo::<Value>::GetIsolate::<
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                    >(info);
                    let a_2 = Int32::Value(Local::<Int32>::op_arrow(
                        &FunctionCallbackInfo::<Value>::op_index::<
                            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                        >(info, 0)
                        .v8_As_const_432_fa655::<Int32>(),
                    ));
                    ToVector(
                        t_3.p(),
                        FunctionCallbackInfo::<Value>::GetIsolate::<
                            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                        >(info),
                        FunctionCallbackInfo::<Value>::op_index::<
                            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                        >(info, 1)
                        .v8_As_const_432_fa655::<String_>(),
                    );
                    *t_5.p() = make_unique_ExecuteStringTask_0_Isolate_ptr(
                        a_1,
                        a_2,
                        t_3.live(),
                        FunctionCallbackInfo::<Value>::op_index::<
                            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                        >(info, 2)
                        .v8_As_const_432_fa655::<String_>(),
                        Local::<Integer>::new_T_373::<Int32>(
                            FunctionCallbackInfo::<Value>::op_index::<
                                {
                                    FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex
                                },
                                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                            >(info, 3)
                            .v8_As_const_432_fa655::<Int32>(),
                        ),
                        Local::<Integer>::new_T_373::<Int32>(
                            FunctionCallbackInfo::<Value>::op_index::<
                                {
                                    FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex
                                },
                                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                            >(info, 4)
                            .v8_As_const_432_fa655::<Int32>(),
                        ),
                        FunctionCallbackInfo::<Value>::op_index::<
                            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                        >(info, 5)
                        .v8_As_const_432_fa655::<Boolean>(),
                        true,
                    );
                    t_5.live()
                }),
            );
        }
    }

    #[inline]
    pub unsafe fn SchedulePauseOnNextStatement(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::Length(info) != 3
            || !Value::IsInt32(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
            || !Value::IsString(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1)))
            || !Value::IsString(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 2)))
        {
            return;
        }
        rt::local!(reason, vector_u16);
        ToVector(
            reason,
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1)
            .v8_As_const_432_fa655::<String_>(),
        );
        let _reason = rt::guard(reason);
        rt::local!(details, vector_u16);
        ToVector(
            details,
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 2)
            .v8_As_const_432_fa655::<String_>(),
        );
        let _details = rt::guard(details);
        let mut context_group_id = Int32::Value(Local::<Int32>::op_arrow(
            &FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)
            .v8_As_const_432_fa655::<Int32>(),
        ));
        {
            rt::temp!(t_1, __Cr_function_703b7<*const __policy_storage, *mut InspectorIsolateData>);
            RunSyncTask(*UtilsExtension_backend_runner_.p(), {
                __Cr_function_703b7::<*const __policy_storage, *mut InspectorIsolateData>::__Cr_ctor_Lambda_void_Lambda_647_0fd89(t_1.p(), UtilsExtension_SchedulePauseOnNextStatement_Lambda { context_group_id: &raw mut context_group_id, reason, details });
                t_1.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsExtension_SchedulePauseOnNextStatement_Lambda {
    pub context_group_id: *mut i32,
    pub reason: *mut vector_u16,
    pub details: *mut vector_u16,
}

impl UtilsExtension_SchedulePauseOnNextStatement_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        InspectorIsolateData::SchedulePauseOnNextStatement(
            data,
            *(*this).context_group_id,
            &StringView::new_u16_ptr(vector_u16::data((*this).reason), vector_u16::size((*this).reason)),
            &StringView::new_u16_ptr(vector_u16::data((*this).details), vector_u16::size((*this).details)),
        );
    }
}

impl UtilsExtension {
    #[inline]
    pub unsafe fn CancelPauseOnNextStatement(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::Length(info) != 1
            || !Value::IsInt32(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
        {
            return;
        }
        let mut context_group_id = Int32::Value(Local::<Int32>::op_arrow(
            &FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)
            .v8_As_const_432_fa655::<Int32>(),
        ));
        {
            rt::temp!(t_1, __Cr_function_703b7<*const __policy_storage, *mut InspectorIsolateData>);
            RunSyncTask(*UtilsExtension_backend_runner_.p(), {
                __Cr_function_703b7::<*const __policy_storage, *mut InspectorIsolateData>::__Cr_ctor_Lambda_void_Lambda_647_0edda(t_1.p(), UtilsExtension_CancelPauseOnNextStatement_Lambda { context_group_id: &raw mut context_group_id });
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
    pub unsafe fn CreateContextGroup(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::Length(info) != 0 {
            return;
        }
        let mut context_group_id: i32 = 0;
        {
            rt::temp!(t_1, __Cr_function_703b7<*const __policy_storage, *mut InspectorIsolateData>);
            RunSyncTask(*UtilsExtension_backend_runner_.p(), {
                __Cr_function_703b7::<*const __policy_storage, *mut InspectorIsolateData>::__Cr_ctor_Lambda_void_Lambda_647_bfdc9(t_1.p(), UtilsExtension_CreateContextGroup_Lambda { context_group_id: &raw mut context_group_id });
                t_1.live()
            });
        }
        ReturnValue::<Value>::Set_T::<Integer>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            Integer::New(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                context_group_id,
            ),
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
    pub unsafe fn ResetContextGroup(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::Length(info) != 1
            || !Value::IsInt32(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
        {
            return;
        }
        let mut context_group_id = Int32::Value(Local::<Int32>::op_arrow(
            &FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)
            .v8_As_const_432_fa655::<Int32>(),
        ));
        {
            rt::temp!(t_1, __Cr_function_703b7<*const __policy_storage, *mut InspectorIsolateData>);
            RunSyncTask(*UtilsExtension_backend_runner_.p(), {
                __Cr_function_703b7::<*const __policy_storage, *mut InspectorIsolateData>::__Cr_ctor_Lambda_void_Lambda_647_bfe37(t_1.p(), UtilsExtension_ResetContextGroup_Lambda { context_group_id: &raw mut context_group_id });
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
    pub unsafe fn IsValidConnectSessionArgs(info: *const FunctionCallbackInfo<Value>) -> bool {
        if FunctionCallbackInfo::<Value>::Length(info) < 3 || FunctionCallbackInfo::<Value>::Length(info) > 4 {
            return false;
        }
        if !Value::IsInt32(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0)))
            || !Value::IsString(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1)))
            || !Value::IsFunction(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 2)))
        {
            return false;
        }
        FunctionCallbackInfo::<Value>::Length(info) == 3
            || Value::IsBoolean(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 3)))
    }

    #[inline]
    pub unsafe fn ConnectSession(info: *const FunctionCallbackInfo<Value>) {
        if !Self::IsValidConnectSessionArgs(info) {
            return;
        }
        let context = Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info));
        let mut channel = make_shared_e741(
            InspectorIsolateData::task_runner(InspectorIsolateData::FromContext(context)),
            InspectorIsolateData::GetContextGroupId(InspectorIsolateData::FromContext(context), context),
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 2)
            .v8_As_const_432_fa655::<Function>(),
        );
        let _channel = rt::guard(&raw mut channel);
        rt::local!(state, vector_JsType);
        ToBytes(
            state,
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1)
            .v8_As_const_432_fa655::<String_>(),
        );
        let _state = rt::guard(state);
        let context_group_id = Int32::Value(Local::<Int32>::op_arrow(
            &FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)
            .v8_As_const_432_fa655::<Int32>(),
        ));
        let is_fully_trusted = FunctionCallbackInfo::<Value>::Length(info) == 3
            || Boolean::Value(Local::<Boolean>::op_arrow(
                &FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 3)
                .v8_As_const_432_fa655::<Boolean>(),
            ));
        let mut session_id = __Cr_optional_15d95::<i32>::__Cr_new_fc009();
        {
            rt::temp!(t_1, __Cr_function_703b7<*const __policy_storage, *mut InspectorIsolateData>);
            RunSyncTask(*UtilsExtension_backend_runner_.p(), {
                __Cr_function_703b7::<*const __policy_storage, *mut InspectorIsolateData>::__Cr_ctor_Lambda_void_Lambda_647_1c7d0(t_1.p(), UtilsExtension_ConnectSession_Lambda { context_group_id, session_id: &raw mut session_id, channel: &raw mut channel, state, is_fully_trusted });
                t_1.live()
            });
        }
        if session_id.base.base.base.base.base.__Cr_has_value_const_bef97() {
            ReturnValue::<Value>::Set_T::<Integer>(
                &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                Integer::New(
                    FunctionCallbackInfo::<Value>::GetIsolate::<
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                    >(info),
                    *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut session_id),
                ),
            );
        } else {
            Isolate::ThrowError_i8_array_ref::<35, 35>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                rt::literal(b"Unable to connect to context group\0"),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsExtension_ConnectSession_Lambda {
    pub context_group_id: i32,
    pub session_id: *mut __Cr_optional_15d95<i32>,
    pub channel: *mut shared_ptr<FrontendChannelImpl>,
    pub state: *mut vector_JsType,
    pub is_fully_trusted: bool,
}

impl UtilsExtension_ConnectSession_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        *(*this).session_id = InspectorIsolateData::ConnectSession(
            data,
            (*this).context_group_id,
            &StringView::new_u8_ptr(vector_JsType::data((*this).state), vector_JsType::size((*this).state)),
            <shared_ptr<V8Inspector_Channel>>::__Cr_new_T_418_2498b::<FrontendChannelImpl>((*this).channel),
            (*this).is_fully_trusted,
            &mut rt::scoped(V8EmbedderState { urlBreakpoints: vector_V8URLBreakpoint::new() }).0,
        );
    }
}

impl UtilsExtension {
    #[inline]
    pub unsafe fn DisconnectSession(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::Length(info) != 1
            || !Value::IsInt32(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
        {
            return;
        }
        let mut session_id = Int32::Value(Local::<Int32>::op_arrow(
            &FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)
            .v8_As_const_432_fa655::<Int32>(),
        ));
        let context = Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info));
        let mut context_task_runner = InspectorIsolateData::task_runner(InspectorIsolateData::FromContext(context));
        let mut state = vector_JsType::new();
        let _state = rt::guard(&raw mut state);
        {
            rt::temp!(t_1, __Cr_function_703b7<*const __policy_storage, *mut InspectorIsolateData>);
            RunSyncTask(*UtilsExtension_backend_runner_.p(), {
                __Cr_function_703b7::<*const __policy_storage, *mut InspectorIsolateData>::__Cr_ctor_Lambda_void_Lambda_647_a746f(t_1.p(), UtilsExtension_DisconnectSession_Lambda { session_id: &raw mut session_id, context_task_runner: &raw mut context_task_runner, state: &raw mut state });
                t_1.live()
            });
        }
        ReturnValue::<Value>::Set_T::<String_>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            ToV8String_vector_u8_ref(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                &raw const state,
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsExtension_DisconnectSession_Lambda {
    pub session_id: *mut i32,
    pub context_task_runner: *mut *mut TaskRunner,
    pub state: *mut vector_JsType,
}

impl UtilsExtension_DisconnectSession_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut InspectorIsolateData) {
        {
            rt::temp!(t_1, vector_JsType);
            vector_JsType::__Cr_op_assign_T_3184f((*this).state, {
                InspectorIsolateData::DisconnectSession(
                    t_1.p(),
                    data,
                    *(*this).session_id,
                    *(*this).context_task_runner,
                );
                t_1.live()
            });
        }
    }
}

impl UtilsExtension {
    #[inline]
    pub unsafe fn SendMessageToBackend(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::Length(info) != 2
            || !Value::IsInt32(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
            || !Value::IsString(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1)))
        {
            return;
        }
        {
            rt::temp!(t_1, vector_u16);
            rt::temp!(t_2, unique_ptr_SendMessageToBackendTask);
            TaskRunner::Append(
                *UtilsExtension_backend_runner_.p(),
                __Cr_unique_ptr_Task_e37ca::__Cr_new_T_192_5224d::<SendMessageToBackendTask>({
                    *t_2.p() = make_unique_SendMessageToBackendTask_0(
                        Int32::Value(Local::<Int32>::op_arrow(
                            &FunctionCallbackInfo::<Value>::op_index::<
                                {
                                    FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex
                                },
                                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                            >(info, 0)
                            .v8_As_const_432_fa655::<Int32>(),
                        )),
                        {
                            ToVector(t_1.p(), FunctionCallbackInfo::<Value>::GetIsolate::<{ FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex }>(info), FunctionCallbackInfo::<Value>::op_index::<{ FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex }, { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex }>(info, 1).v8_As_const_432_fa655::<String_>());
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
    accessing_context: Local<Context>,
    accessed_object: Local<Object>,
    data: Local<Value>,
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
    pub unsafe fn Run(this: *mut Self, isolate: *mut Isolate, global: Local<ObjectTemplate>) {
        let inspector = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
        Template::Set(
            Local::<ObjectTemplate>::op_arrow(&raw const inspector) as *mut Template,
            Local::<Name>::new_T_373::<String_>(ToV8String(isolate, c"fireContextCreated".as_ptr())),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Self::FireContextCreated),
                Local::<Data>::new(),
                Local::<Signature>::new(),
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
            Local::<ObjectTemplate>::op_arrow(&raw const inspector) as *mut Template,
            Local::<Name>::new_T_373::<String_>(ToV8String(isolate, c"fireContextDestroyed".as_ptr())),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Self::FireContextDestroyed),
                Local::<Data>::new(),
                Local::<Signature>::new(),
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
            Local::<ObjectTemplate>::op_arrow(&raw const inspector) as *mut Template,
            Local::<Name>::new_T_373::<String_>(ToV8String(isolate, c"freeContext".as_ptr())),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Self::FreeContext),
                Local::<Data>::new(),
                Local::<Signature>::new(),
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
            Local::<ObjectTemplate>::op_arrow(&raw const inspector) as *mut Template,
            Local::<Name>::new_T_373::<String_>(ToV8String(isolate, c"addInspectedObject".as_ptr())),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Self::AddInspectedObject),
                Local::<Data>::new(),
                Local::<Signature>::new(),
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
            Local::<ObjectTemplate>::op_arrow(&raw const inspector) as *mut Template,
            Local::<Name>::new_T_373::<String_>(ToV8String(isolate, c"setMaxAsyncTaskStacks".as_ptr())),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Self::SetMaxAsyncTaskStacks),
                Local::<Data>::new(),
                Local::<Signature>::new(),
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
            Local::<ObjectTemplate>::op_arrow(&raw const inspector) as *mut Template,
            Local::<Name>::new_T_373::<String_>(ToV8String(isolate, c"breakProgram".as_ptr())),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Self::BreakProgram),
                Local::<Data>::new(),
                Local::<Signature>::new(),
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
            Local::<ObjectTemplate>::op_arrow(&raw const inspector) as *mut Template,
            Local::<Name>::new_T_373::<String_>(ToV8String(isolate, c"createObjectWithStrictCheck".as_ptr())),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Self::CreateObjectWithStrictCheck),
                Local::<Data>::new(),
                Local::<Signature>::new(),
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
            Local::<ObjectTemplate>::op_arrow(&raw const inspector) as *mut Template,
            Local::<Name>::new_T_373::<String_>(ToV8String(isolate, c"callWithScheduledBreak".as_ptr())),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Self::CallWithScheduledBreak),
                Local::<Data>::new(),
                Local::<Signature>::new(),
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
            Local::<ObjectTemplate>::op_arrow(&raw const inspector) as *mut Template,
            Local::<Name>::new_T_373::<String_>(ToV8String(isolate, c"markObjectAsNotInspectable".as_ptr())),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Self::MarkObjectAsNotInspectable),
                Local::<Data>::new(),
                Local::<Signature>::new(),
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
            Local::<ObjectTemplate>::op_arrow(&raw const inspector) as *mut Template,
            Local::<Name>::new_T_373::<String_>(ToV8String(isolate, c"createObjectWithNativeDataProperty".as_ptr())),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Self::CreateObjectWithNativeDataProperty),
                Local::<Data>::new(),
                Local::<Signature>::new(),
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
            Local::<ObjectTemplate>::op_arrow(&raw const inspector) as *mut Template,
            Local::<Name>::new_T_373::<String_>(ToV8String(isolate, c"storeCurrentStackTrace".as_ptr())),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Self::StoreCurrentStackTrace),
                Local::<Data>::new(),
                Local::<Signature>::new(),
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
            Local::<ObjectTemplate>::op_arrow(&raw const inspector) as *mut Template,
            Local::<Name>::new_T_373::<String_>(ToV8String(isolate, c"externalAsyncTaskStarted".as_ptr())),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Self::ExternalAsyncTaskStarted),
                Local::<Data>::new(),
                Local::<Signature>::new(),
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
            Local::<ObjectTemplate>::op_arrow(&raw const inspector) as *mut Template,
            Local::<Name>::new_T_373::<String_>(ToV8String(isolate, c"externalAsyncTaskFinished".as_ptr())),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Self::ExternalAsyncTaskFinished),
                Local::<Data>::new(),
                Local::<Signature>::new(),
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
            Local::<ObjectTemplate>::op_arrow(&raw const inspector) as *mut Template,
            Local::<Name>::new_T_373::<String_>(ToV8String(isolate, c"scheduleWithAsyncStack".as_ptr())),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Self::ScheduleWithAsyncStack),
                Local::<Data>::new(),
                Local::<Signature>::new(),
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
            Local::<ObjectTemplate>::op_arrow(&raw const inspector) as *mut Template,
            Local::<Name>::new_T_373::<String_>(ToV8String(isolate, c"setAllowCodeGenerationFromStrings".as_ptr())),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Self::SetAllowCodeGenerationFromStrings),
                Local::<Data>::new(),
                Local::<Signature>::new(),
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
            Local::<ObjectTemplate>::op_arrow(&raw const inspector) as *mut Template,
            Local::<Name>::new_T_373::<String_>(ToV8String(isolate, c"setResourceNamePrefix".as_ptr())),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Self::SetResourceNamePrefix),
                Local::<Data>::new(),
                Local::<Signature>::new(),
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
            Local::<ObjectTemplate>::op_arrow(&raw const global) as *mut Template,
            Local::<Name>::new_T_373::<String_>(ToV8String(isolate, c"inspector".as_ptr())),
            Local::<Data>::new_T_373::<ObjectTemplate>(inspector),
            None_,
        );
    }

    #[inline]
    pub unsafe fn FireContextCreated(info: *const FunctionCallbackInfo<Value>) {
        let context = Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info));
        let data = InspectorIsolateData::FromContext(context);
        InspectorIsolateData::FireContextCreated(
            data,
            context,
            InspectorIsolateData::GetContextGroupId(data, context),
            StringView::new(),
        );
    }

    #[inline]
    pub unsafe fn FireContextDestroyed(info: *const FunctionCallbackInfo<Value>) {
        let context = Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info));
        let data = InspectorIsolateData::FromContext(context);
        InspectorIsolateData::FireContextDestroyed(data, context);
    }

    #[inline]
    pub unsafe fn FreeContext(info: *const FunctionCallbackInfo<Value>) {
        let context = Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info));
        let data = InspectorIsolateData::FromContext(context);
        InspectorIsolateData::FreeContext(data, context);
    }

    #[inline]
    pub unsafe fn AddInspectedObject(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::Length(info) != 2
            || !Value::IsInt32(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
        {
            return;
        }
        let context = Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info));
        let data = InspectorIsolateData::FromContext(context);
        InspectorIsolateData::AddInspectedObject(
            data,
            Int32::Value(Local::<Int32>::op_arrow(
                &FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 0)
                .v8_As_const_432_fa655::<Int32>(),
            )),
            FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1),
        );
    }

    #[inline]
    pub unsafe fn SetMaxAsyncTaskStacks(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::Length(info) != 1
            || !Value::IsInt32(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
        {
            return;
        }
        InspectorIsolateData::SetMaxAsyncTaskStacksForTest(
            InspectorIsolateData::FromContext(Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info))),
            Int32::Value(Local::<Int32>::op_arrow(
                &FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 0)
                .v8_As_const_432_fa655::<Int32>(),
            )),
        );
    }

    #[inline]
    pub unsafe fn BreakProgram(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::Length(info) != 2
            || !Value::IsString(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
            || !Value::IsString(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1)))
        {
            return;
        }
        let context = Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info));
        let data = InspectorIsolateData::FromContext(context);
        rt::local!(reason, vector_u16);
        ToVector(
            reason,
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)
            .v8_As_const_432_fa655::<String_>(),
        );
        let _reason = rt::guard(reason);
        let reason_view = StringView::new_u16_ptr(vector_u16::data(reason), vector_u16::size(reason));
        rt::local!(details, vector_u16);
        ToVector(
            details,
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1)
            .v8_As_const_432_fa655::<String_>(),
        );
        let _details = rt::guard(details);
        let details_view = StringView::new_u16_ptr(vector_u16::data(details), vector_u16::size(details));
        InspectorIsolateData::BreakProgram(
            data,
            InspectorIsolateData::GetContextGroupId(data, context),
            &raw const reason_view,
            &raw const details_view,
        );
    }

    #[inline]
    pub unsafe fn CreateObjectWithStrictCheck(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::Length(info) != 0 {
            return;
        }
        let templ = ObjectTemplate::New(
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            Local::<FunctionTemplate>::new(),
        );
        ObjectTemplate::SetAccessCheckCallback(
            Local::<ObjectTemplate>::op_arrow(&raw const templ),
            Some(StrictAccessCheck_plain),
            Local::<Value>::new(),
        );
        ReturnValue::<Value>::Set_T::<Object>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
                Local::<ObjectTemplate>::op_arrow(&raw const templ),
                Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)),
            )),
        );
    }

    #[inline]
    pub unsafe fn CallWithScheduledBreak(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::Length(info) != 3
            || !Value::IsFunction(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
            || !Value::IsString(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1)))
            || !Value::IsString(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 2)))
        {
            return;
        }
        rt::local!(reason, vector_u16);
        ToVector(
            reason,
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1)
            .v8_As_const_432_fa655::<String_>(),
        );
        let _reason = rt::guard(reason);
        let reason_view = StringView::new_u16_ptr(vector_u16::data(reason), vector_u16::size(reason));
        rt::local!(details, vector_u16);
        ToVector(
            details,
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 2)
            .v8_As_const_432_fa655::<String_>(),
        );
        let _details = rt::guard(details);
        let details_view = StringView::new_u16_ptr(vector_u16::data(details), vector_u16::size(details));
        let context = Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info));
        let data = InspectorIsolateData::FromContext(context);
        let context_group_id = InspectorIsolateData::GetContextGroupId(data, context);
        InspectorIsolateData::SchedulePauseOnNextStatement(
            data,
            context_group_id,
            &raw const reason_view,
            &raw const details_view,
        );
        let result = Function::Call(
            Local::<Function>::op_arrow(
                &FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 0)
                .v8_As_const_432_fa655::<Function>(),
            ),
            context,
            Local::<Value>::new_T_373::<Object>(Context::Global(Local::<Context>::op_arrow(&raw const context))),
            0,
            std::ptr::null_mut::<Local<Value>>(),
        );
        InspectorIsolateData::CancelPauseOnNextStatement(data, context_group_id);
    }

    #[inline]
    pub unsafe fn MarkObjectAsNotInspectable(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::Length(info) != 1
            || !Value::IsObject(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
        {
            return;
        }
        let object = FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0)
        .v8_As_const_432_fa655::<Object>();
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let notInspectablePrivate = Private::ForApi(isolate, ToV8String(isolate, c"notInspectable".as_ptr()));
        Maybe::<bool>::v8_ToChecked_const_dd023(&Object::SetPrivate(
            Local::<Object>::op_arrow(&raw const object),
            Isolate::GetCurrentContext(isolate),
            notInspectablePrivate,
            Local::<Value>::new_T_373::<Boolean>(True(isolate)),
        ));
    }

    #[inline]
    pub unsafe fn CreateObjectWithNativeDataProperty(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::Length(info) != 2
            || !Value::IsString(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
            || !Value::IsBoolean(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1)))
        {
            return;
        }
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
        if Boolean::Value(Local::<Boolean>::op_arrow(
            &FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1)
            .v8_As_const_432_fa655::<Boolean>(),
        )) {
            Template::SetNativeDataProperty(
                Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
                Local::<Name>::new_T_373::<String_>(Local::<String_>::v8_Cast_T_416_d5435::<Value>(
                    FunctionCallbackInfo::<Value>::op_index::<
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                    >(info, 0),
                )),
                Some(Self::AccessorGetter_plain),
                Some(Self::AccessorSetter_plain),
                Local::<Data>::new(),
                None_,
                side_effect_type::kHasSideEffect,
                side_effect_type::kHasSideEffect,
            );
        } else {
            Template::SetNativeDataProperty(
                Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
                Local::<Name>::new_T_373::<String_>(Local::<String_>::v8_Cast_T_416_d5435::<Value>(
                    FunctionCallbackInfo::<Value>::op_index::<
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                    >(info, 0),
                )),
                Some(Self::AccessorGetter_plain),
                None,
                Local::<Data>::new(),
                None_,
                side_effect_type::kHasSideEffect,
                side_effect_type::kHasSideEffect,
            );
        }
        ReturnValue::<Value>::Set_T::<Object>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
                Local::<ObjectTemplate>::op_arrow(&raw const templ),
                Isolate::GetCurrentContext(isolate),
            )),
        );
    }

    #[inline]
    pub unsafe fn AccessorGetter(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        let isolate = PropertyCallbackInfo::<Value>::GetIsolate::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        Isolate::ThrowError_i8_array_ref::<17, 17>(isolate, rt::literal(b"Getter is called\0"));
    }

    pub unsafe fn AccessorGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::AccessorGetter(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn AccessorSetter(
        property: Local<Name>,
        value: Local<Value>,
        info: *const PropertyCallbackInfo<Boolean>,
    ) {
        let isolate = PropertyCallbackInfo::<Boolean>::GetIsolate::<
            { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
        >(info);
        Isolate::ThrowError_i8_array_ref::<17, 17>(isolate, rt::literal(b"Setter is called\0"));
    }

    pub unsafe fn AccessorSetter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
        Self::AccessorSetter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn StoreCurrentStackTrace(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::Length(info) != 1
            || !Value::IsString(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
        {
            return;
        }
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let context = Isolate::GetCurrentContext(isolate);
        let data = InspectorIsolateData::FromContext(context);
        rt::local!(description, vector_u16);
        ToVector(
            description,
            isolate,
            FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)
            .v8_As_const_432_fa655::<String_>(),
        );
        let _description = rt::guard(description);
        let description_view = StringView::new_u16_ptr(vector_u16::data(description), vector_u16::size(description));
        let id = InspectorIsolateData::StoreCurrentStackTrace(data, &raw const description_view);
        let buffer = ArrayBuffer::New_usize(
            isolate,
            size_of::<V8StackTraceId>(),
            backing_store_initialization_mode::kZeroInitialized,
        );
        V8StackTraceId::op_assign(
            BackingStore::Data(
                rt::scoped(ArrayBufferBase::GetBackingStore(
                    Local::<ArrayBuffer>::op_arrow(&raw const buffer) as *mut ArrayBufferBase
                ))
                .0
                .op_arrow(),
            ) as *mut V8StackTraceId,
            &raw const id,
        );
        ReturnValue::<Value>::Set_T::<ArrayBuffer>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            buffer,
        );
    }

    #[inline]
    pub unsafe fn ExternalAsyncTaskStarted(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::Length(info) != 1
            || !Value::IsArrayBuffer(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
        {
            return;
        }
        let context = Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info));
        let data = InspectorIsolateData::FromContext(context);
        let id = BackingStore::Data(
            rt::scoped(ArrayBufferBase::GetBackingStore(Local::<ArrayBuffer>::op_arrow(
                &FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 0)
                .v8_As_const_432_fa655::<ArrayBuffer>(),
            ) as *mut ArrayBufferBase))
            .0
            .op_arrow(),
        ) as *mut V8StackTraceId;
        InspectorIsolateData::ExternalAsyncTaskStarted(data, id);
    }

    #[inline]
    pub unsafe fn ExternalAsyncTaskFinished(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::Length(info) != 1
            || !Value::IsArrayBuffer(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
        {
            return;
        }
        let context = Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info));
        let data = InspectorIsolateData::FromContext(context);
        let id = BackingStore::Data(
            rt::scoped(ArrayBufferBase::GetBackingStore(Local::<ArrayBuffer>::op_arrow(
                &FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 0)
                .v8_As_const_432_fa655::<ArrayBuffer>(),
            ) as *mut ArrayBufferBase))
            .0
            .op_arrow(),
        ) as *mut V8StackTraceId;
        InspectorIsolateData::ExternalAsyncTaskFinished(data, id);
    }

    #[inline]
    pub unsafe fn ScheduleWithAsyncStack(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::Length(info) != 3
            || !Value::IsFunction(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
            || !Value::IsString(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1)))
            || !Value::IsBoolean(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 2)))
        {
            return;
        }
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let context = Isolate::GetCurrentContext(isolate);
        let data = InspectorIsolateData::FromContext(context);
        let context_group_id = InspectorIsolateData::GetContextGroupId(data, context);
        let with_empty_stack = Boolean::Value(Local::<Boolean>::op_arrow(
            &FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 2)
            .v8_As_const_432_fa655::<Boolean>(),
        ));
        if with_empty_stack {
            Context::Exit(Local::<Context>::op_arrow(&raw const context));
        }
        rt::local!(task_name, vector_u16);
        ToVector(
            task_name,
            isolate,
            FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1)
            .v8_As_const_432_fa655::<String_>(),
        );
        let _task_name = rt::guard(task_name);
        let task_name_view = StringView::new_u16_ptr(vector_u16::data(task_name), vector_u16::size(task_name));
        RunAsyncTask(
            InspectorIsolateData::task_runner(data),
            &raw const task_name_view,
            __Cr_unique_ptr_Task_e37ca::__Cr_new_T_192_5224d::<SetTimeoutTask>(
                &mut rt::scoped(make_unique_T_712::<SetTimeoutTask>(SetTimeoutTask::new(
                    context_group_id,
                    isolate,
                    Local::<Function>::v8_Cast_T_416_d5435::<Value>(FunctionCallbackInfo::<Value>::op_index::<
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                    >(info, 0)),
                )))
                .0,
            ),
        );
        if with_empty_stack {
            Context::Enter(Local::<Context>::op_arrow(&raw const context));
        }
    }

    #[inline]
    pub unsafe fn SetAllowCodeGenerationFromStrings(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::Length(info) != 1
            || !Value::IsBoolean(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
        {
            return;
        }
        Context::AllowCodeGenerationFromStrings(
            Local::<Context>::op_arrow(&Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info))),
            Boolean::Value(Local::<Boolean>::op_arrow(
                &FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 0)
                .v8_As_const_432_fa655::<Boolean>(),
            )),
        );
    }

    #[inline]
    pub unsafe fn SetResourceNamePrefix(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::Length(info) != 1
            || !Value::IsString(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
        {
            return;
        }
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let context = Isolate::GetCurrentContext(isolate);
        let data = InspectorIsolateData::FromContext(context);
        InspectorIsolateData::SetResourceNamePrefix(
            data,
            Local::<String_>::v8_Cast_T_416_d5435::<Value>(FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)),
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
            <base_SmallVector_fb147<*mut TaskRunner, 2>>::begin(task_runners.p()),
            <base_SmallVector_fb147<*mut TaskRunner, 2>>::end(task_runners.p()),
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
    vector_unique_ptr_SetupGlobalTask::__Cr_emplace_back_T_1091_50577::<UtilsExtension>(
        &raw mut frontend_extensions,
        &mut rt::new_at(rt::operator_new(size_of::<UtilsExtension>()) as *mut UtilsExtension, UtilsExtension::new()),
    );
    rt::local!(frontend_runner, TaskRunner);
    TaskRunner::ctor(
        frontend_runner,
        &mut rt::scoped(vector_unique_ptr_SetupGlobalTask::__Cr_new_T_8c437(&raw mut frontend_extensions)).0,
        kSuppressUncaughtExceptions,
        ready_semaphore,
        std::ptr::null_mut::<StartupData>(),
        kNoInspector,
    );
    let _frontend_runner = rt::guard(frontend_runner);
    Semaphore::Wait(ready_semaphore);
    let mut frontend_context_group_id: i32 = 0;
    {
        rt::temp!(t_2, __Cr_function_703b7<*const __policy_storage, *mut InspectorIsolateData>);
        __Cr_function_703b7::<*const __policy_storage, *mut InspectorIsolateData>::__Cr_ctor_Lambda_void_Lambda_647_1530b(t_2.p(), FuzzInspector_Lambda { frontend_context_group_id: &raw mut frontend_context_group_id });
        RunSyncTask(frontend_runner, t_2.live());
    }
    let mut backend_extensions = vector_unique_ptr_SetupGlobalTask::new();
    let _backend_extensions = rt::guard(&raw mut backend_extensions);
    vector_unique_ptr_SetupGlobalTask::__Cr_emplace_back_T_1091_50577::<SetTimeoutExtension>(
        &raw mut backend_extensions,
        &mut rt::new_at(
            rt::operator_new(size_of::<SetTimeoutExtension>()) as *mut SetTimeoutExtension,
            SetTimeoutExtension::new(),
        ),
    );
    vector_unique_ptr_SetupGlobalTask::__Cr_emplace_back_T_1091_50577::<InspectorExtension>(
        &raw mut backend_extensions,
        &mut rt::new_at(
            rt::operator_new(size_of::<InspectorExtension>()) as *mut InspectorExtension,
            InspectorExtension::new(),
        ),
    );
    rt::local!(backend_runner, TaskRunner);
    TaskRunner::ctor(
        backend_runner,
        &mut rt::scoped(vector_unique_ptr_SetupGlobalTask::__Cr_new_T_8c437(&raw mut backend_extensions)).0,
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
        rt::temp!(t_5, base_SmallVector_fb147<*mut TaskRunner, 2>);
        <base_SmallVector_fb147<*mut TaskRunner, 2>>::base_ctor_T_T_d881b::<{ base_kInlineSize_be768 }>(
            t_5.p(),
            initializer_list::<*mut TaskRunner> {
                __begin_: {
                    t_6 = [frontend_runner, backend_runner];
                    &raw const t_6
                } as *const *mut TaskRunner,
                __size_: 2,
            },
            rt::zeroed!(allocator<*mut TaskRunner>),
        );
        <base_SmallVector_fb147<*mut TaskRunner, 2>>::base_op_assign_T_3ce05::<16, { base_kInlineSize_be768 }>(
            task_runners.p(),
            t_5.live(),
        );
    }
    rt::local!(watchdog, Watchdog);
    Watchdog::ctor(watchdog, ready_semaphore);
    let _watchdog = rt::guard(watchdog);
    {
        rt::temp!(t_7, basic_string<i8>);
        rt::temp!(t_8, unique_ptr_ExecuteStringTask);
        <basic_string<i8>>::ctor_i8_ptr(t_7.p(), data as *const i8, size, rt::zeroed!(allocator<i8>));
        *t_8.p() = make_unique_ExecuteStringTask_0(t_7.live(), frontend_context_group_id);
        TaskRunner::Append(
            frontend_runner,
            __Cr_unique_ptr_Task_e37ca::__Cr_new_T_192_5224d::<ExecuteStringTask>(t_8.live()),
        );
    }
    Thread::Join(frontend_runner as *mut Thread);
    Thread::Join(backend_runner as *mut Thread);
    Semaphore::Signal(ready_semaphore);
    Thread::Join(watchdog as *mut Thread);
    // TaskRunners go out of scope here, which causes Isolate teardown and all
    // running background tasks to be properly joined.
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
