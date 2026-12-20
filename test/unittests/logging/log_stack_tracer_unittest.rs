// Copyright 2011 the V8 project authors. All rights reserved.
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
//       notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
//       copyright notice, this list of conditions and the following
//       disclaimer in the documentation and/or other materials provided
//       with the distribution.
//     * Neither the name of Google Inc. nor the names of its
//       contributors may be used to endorse or promote products derived
//       from this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// Tests of profiler-related functions from log.h
//
// From test/unittests/logging/log-stack-tracer-unittest.cc

use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::{FunctionCallbackInfo_Value, ReturnValue_Value};
use crate::include::v8_internal::kSmiValueSize;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    HandleScope, Local_Context, Local_Data, Local_FunctionTemplate, Local_Object, Local_Signature, Local_Value,
    MaybeLocal_Function, MaybeLocal_ObjectTemplate, MaybeLocal_Value,
};
use crate::include::v8_maybe::Maybe_bool;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{Object, side_effect_type};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{FunctionTemplate, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::span::span_i8;
use crate::lib::string::string;
use crate::src::api::api::{RegisterExtension, Utils, ValidateCallbackInfo_Value};
use crate::src::base::logging::{CmpEQImpl_i32_i32, CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::base::strings::SNPrintF;
use crate::src::copies::base::logging::CmpEQImpl_usize_i32;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_Extension;
use crate::src::copies::lib::array::array_i8_256;
use crate::src::execution::frames::{StackFrame, StackFrameIterator, StackFrame_vtable};
use crate::src::flags::flags::{FlagValue_bool, v8_flags};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::casting::Cast_JSFunction_Object_Tagged;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::tagged::Tagged_JSFunction;
use crate::src::profiler::tick_sample::TickSample;
use crate::test_::unittests::api::api_test_utils::{CompileRun, v8_int, v8_str};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_d288_712_9d288, make_unique_2bb5, make_unique_4ad7, make_unique_TraceExtension_0,
    make_unique_fa04, unique_ptr_3533, unique_ptr_5c0b, unique_ptr_677e, unique_ptr_8b34, unique_ptr_TraceExtension,
};
use crate::test_::unittests::copies::src::base::logging::CmpGTImpl_u16_u32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    internal_GetTypeId_TestWithIsolate_417_8eb79, internal_SuiteApiResolver_TestWithIsolate_cab0e,
};
use crate::test_::unittests::logging::trace_extension::TraceExtension;
use crate::test_::unittests::test_utils::{WithIsolateMixin_TestWithPlatform, v8_TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub unsafe fn NewTraceContext(isolate: *mut Isolate) -> Local_Context {
    if NewTraceContext_registered_guard.begin() {
        *NewTraceContext_registered.p() = {
            rt::temp!(t_1, unique_ptr_TraceExtension);
            *t_1.p() = make_unique_TraceExtension_0();
            RegisterExtension(unique_ptr_Extension::new_TraceExtension_534b(t_1.live()));
            true
        };
        NewTraceContext_registered_guard.end();
    }
    let mut extension_names: [*const i8; 1] = [c"v8/trace".as_ptr()];
    let mut config = ExtensionConfiguration::new_i32(1, &raw mut extension_names as *mut *const i8);
    Context::New(
        isolate,
        &raw mut config,
        MaybeLocal_ObjectTemplate::new(),
        MaybeLocal_Value::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    )
}

pub static NewTraceContext_registered: rt::Global<bool> = rt::Global::zeroed();

pub static NewTraceContext_registered_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn IsAddressWithinFuncCode(
    function: Tagged_JSFunction,
    isolate: *mut crate::src::execution::isolate::Isolate,
    addr: *mut rt::c_void,
) -> bool {
    let code = JSFunction::abstract_code_Isolate(function.op_arrow(), isolate);
    AbstractCode::contains(code.op_arrow(), isolate, addr as usize)
}

pub unsafe fn IsAddressWithinFuncCode_Local_Context(
    context: Local_Context,
    isolate: *mut crate::src::execution::isolate::Isolate,
    func_name: *const i8,
    addr: *mut rt::c_void,
) -> bool {
    let func = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const context))),
        context,
        Local_Value::new_String_(v8_str(func_name)),
    ));
    rt::check!(Value::IsFunction(Local_Value::op_arrow(&raw const func)), V8_Fatal, c"func->IsFunction()");
    let js_func = Cast_JSFunction_Object_Tagged(
        Utils::OpenDirectHandle_Data_ptr(Local_Value::op_deref(&raw const func) as *const Data, false).op_deref(),
        SourceLocation::CurrentIfDebug(),
    );
    IsAddressWithinFuncCode(js_func, isolate, addr)
}

// This C++ function is called as a constructor, to grab the frame pointer
// from the calling function.  When this function runs, the stack contains
// a C_Entry frame and a Construct frame above the calling function's frame.
pub unsafe fn construct_call(info: *const FunctionCallbackInfo_Value) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    let isolate = FunctionCallbackInfo_Value::GetIsolate(info) as *mut crate::src::execution::isolate::Isolate;
    let mut frame_iterator = rt::room!(StackFrameIterator);
    StackFrameIterator::ctor(&raw mut frame_iterator, isolate);
    rt::check!(StackFrame::is_exit(StackFrameIterator::frame(&raw const frame_iterator)) || StackFrame::is_builtin_exit(StackFrameIterator::frame(&raw const frame_iterator)) || StackFrame::is_api_callback_exit(StackFrameIterator::frame(&raw const frame_iterator)), V8_Fatal, c"frame_iterator.frame()->is_exit() || frame_iterator.frame()->is_builtin_exit() || frame_iterator.frame()->is_api_callback_exit()");
    StackFrameIterator::Advance(&raw mut frame_iterator);
    rt::check!(
        StackFrame::is_construct(StackFrameIterator::frame(&raw const frame_iterator))
            || StackFrame::is_fast_construct(StackFrameIterator::frame(&raw const frame_iterator)),
        V8_Fatal,
        c"frame_iterator.frame()->is_construct() || frame_iterator.frame()->is_fast_construct()"
    );
    StackFrameIterator::Advance(&raw mut frame_iterator);
    let this_1 = StackFrameIterator::frame(&raw const frame_iterator) as *const StackFrame;
    if ((**(this_1 as *const *const StackFrame_vtable)).type_)(this_1) as i32 == StackFrame::STUB as i32 {
        // Skip over bytecode handler frame.
        StackFrameIterator::Advance(&raw mut frame_iterator);
    }
    let calling_frame = StackFrameIterator::frame(&raw const frame_iterator);
    rt::check!(StackFrame::is_javascript(calling_frame), V8_Fatal, c"calling_frame->is_javascript()");
    let context = Isolate::GetCurrentContext(FunctionCallbackInfo_Value::GetIsolate(info));
    let mut fp = StackFrame::fp(calling_frame);
    let kSmiValueMask: usize = (1 << (kSmiValueSize - 1)) - 1;
    let low_bits = (fp & kSmiValueMask) as i32;
    fp = fp.wrapping_shr((kSmiValueSize - 1) as u32);
    let high_bits = (fp & kSmiValueMask) as i32;
    fp = fp.wrapping_shr((kSmiValueSize - 1) as u32);
    let _cmp = CmpEQImpl_usize_i32(fp, 0);
    rt::check!(_cmp, V8_Fatal, c"fp == 0");
    Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local_Object::op_arrow(&FunctionCallbackInfo_Value::This(info)),
        context,
        Local_Value::new_String_(v8_str(c"low_bits".as_ptr())),
        Local_Value::new_Integer(v8_int(low_bits)),
    ));
    Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local_Object::op_arrow(&FunctionCallbackInfo_Value::This(info)),
        context,
        Local_Value::new_String_(v8_str(c"high_bits".as_ptr())),
        Local_Value::new_Integer(v8_int(high_bits)),
    ));
    ReturnValue_Value::Set_Object(
        &mut FunctionCallbackInfo_Value::GetReturnValue(info),
        FunctionCallbackInfo_Value::This(info),
    );
}

// Use the API to create a JSFunction object that calls the above C++ function.
pub unsafe fn CreateFramePointerGrabberConstructor(context: Local_Context, constructor_name: *const i8) {
    let constructor_template = FunctionTemplate::New(
        Isolate::GetCurrent(),
        Some(construct_call),
        Local_Data::new(),
        Local_Signature::new(),
        0,
        constructor_behavior::kAllow,
        side_effect_type::kHasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    FunctionTemplate::SetClassName(
        Local_FunctionTemplate::op_arrow(&raw const constructor_template),
        v8_str(c"FPGrabber".as_ptr()),
    );
    let fun = MaybeLocal_Function::ToLocalChecked(&mut FunctionTemplate::GetFunction(
        Local_FunctionTemplate::op_arrow(&raw const constructor_template),
        context,
    ));
    Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const context))),
        context,
        Local_Value::new_String_(v8_str(constructor_name)),
        Local_Value::new_Function(fun),
    ));
}

// Creates a global function named 'func_name' that calls the tracing
// function 'trace_func_name' with an actual EBP register value,
// encoded as one or two Smis.
pub unsafe fn CreateTraceCallerFunction(context: Local_Context, func_name: *const i8, trace_func_name: *const i8) {
    rt::large!(trace_call_buf, array_i8_256);
    SNPrintF(
        span_i8::new_i8_256(trace_call_buf),
        c"function %s() {  fp = new FPGrabber();  %s(fp.low_bits, fp.high_bits);}".as_ptr(),
        rt::va!(func_name, trace_func_name),
    );
    // Create the FPGrabber function, which grabs the caller's frame pointer
    // when called as a constructor.
    CreateFramePointerGrabberConstructor(context, c"FPGrabber".as_ptr());
    // Compile the script.
    CompileRun(array_i8_256::data(trace_call_buf));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogStackTracerTest_CFromJSStackTrace_Test {
    pub base: v8_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogStackTracerTest_CFromJSStackTrace_Test_vtable {
    pub destroy: unsafe fn(*mut LogStackTracerTest_CFromJSStackTrace_Test),
    pub delete: unsafe fn(*mut LogStackTracerTest_CFromJSStackTrace_Test),
    pub SetUp: unsafe fn(*mut LogStackTracerTest_CFromJSStackTrace_Test),
    pub TearDown: unsafe fn(*mut LogStackTracerTest_CFromJSStackTrace_Test),
    pub TestBody: unsafe fn(*mut LogStackTracerTest_CFromJSStackTrace_Test),
    pub Setup: unsafe fn(*mut LogStackTracerTest_CFromJSStackTrace_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LogStackTracerTest_CFromJSStackTrace_Test_VTABLE: rt::Const<(
    rt::VTable<LogStackTracerTest_CFromJSStackTrace_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogStackTracerTest_CFromJSStackTrace_Test_vtable {
        destroy: LogStackTracerTest_CFromJSStackTrace_Test::dtor,
        delete: |p0| unsafe {
            LogStackTracerTest_CFromJSStackTrace_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LogStackTracerTest_CFromJSStackTrace_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LogStackTracerTest_CFromJSStackTrace_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        v8_TestWithIsolate::ctor(this as *mut v8_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const LogStackTracerTest_CFromJSStackTrace_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // BUG(1303) Inlining of JSFuncDoTrace() in JSTrace below breaks this test.
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).turbo_inlining, false);
        rt::large!(sample, TickSample);
        TickSample::ctor(sample);
        TraceExtension::InitTraceEnv(sample);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let context = NewTraceContext(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        ));
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        // Create global function JSFuncDoTrace which calls
        // extension function trace() with the current frame pointer value.
        CreateTraceCallerFunction(context, c"JSFuncDoTrace".as_ptr(), c"trace".as_ptr());
        let result = CompileRun(c"function JSTrace() {         JSFuncDoTrace();};\nJSTrace();\ntrue;".as_ptr());
        rt::check!(!result.base.base.IsEmpty(), V8_Fatal, c"!result.IsEmpty()");
        rt::check!((*sample).has_external_callback, V8_Fatal, c"sample.has_external_callback");
        let _cmp = CmpEQImpl_usize_usize(
            rt::fn_address(TraceExtension::Trace as unsafe fn(*const FunctionCallbackInfo_Value)),
            *(*sample).external_callback_entry() as usize,
        );
        rt::check!(_cmp, V8_Fatal, c"(reinterpret_cast<v8::internal::Address>(i::TraceExtension::Trace)) == reinterpret_cast<Address>(sample.external_callback_entry)");
        // Stack tracing will start from the first JS function, i.e. "JSFuncDoTrace"
        let base: u32 = 0;
        let _cmp = CmpGTImpl_u16_u32((*sample).frames_count, base.wrapping_add(1));
        rt::check!(_cmp, V8_Fatal, c"sample.frames_count > base + 1");
        rt::check!(
            IsAddressWithinFuncCode_Local_Context(
                context,
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                c"JSFuncDoTrace".as_ptr(),
                *(&raw mut (*sample).stack as *mut *mut rt::c_void).offset(base as isize)
            ),
            V8_Fatal,
            c"IsAddressWithinFuncCode(context, i_isolate(), \"JSFuncDoTrace\", sample.stack[base + 0])"
        );
        rt::check!(
            IsAddressWithinFuncCode_Local_Context(
                context,
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                c"JSTrace".as_ptr(),
                *(&raw mut (*sample).stack as *mut *mut rt::c_void).offset(base.wrapping_add(1) as isize)
            ),
            V8_Fatal,
            c"IsAddressWithinFuncCode(context, i_isolate(), \"JSTrace\", sample.stack[base + 1])"
        );
    }
}

pub static LogStackTracerTest_CFromJSStackTrace_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LogStackTracerTest_CFromJSStackTrace_Test_test_info_() {
    *LogStackTracerTest_CFromJSStackTrace_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3533);
        string::ctor_0(t_1.p(), c"LogStackTracerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CFromJSStackTrace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/logging/log-stack-tracer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    159,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetSetUpCaseOrSuite(
                c"../../test/unittests/logging/log-stack-tracer-unittest.cc".as_ptr(),
                159,
            ),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetTearDownCaseOrSuite(
                c"../../test/unittests/logging/log-stack-tracer-unittest.cc".as_ptr(),
                159,
            ),
            unique_ptr_3533::release({
                *t_4.p() = make_unique_fa04();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LogStackTracerTest_CFromJSStackTrace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { v8_TestWithIsolate::dtor(this as *mut v8_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogStackTracerTest_PureJSStackTrace_Test {
    pub base: v8_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogStackTracerTest_PureJSStackTrace_Test_vtable {
    pub destroy: unsafe fn(*mut LogStackTracerTest_PureJSStackTrace_Test),
    pub delete: unsafe fn(*mut LogStackTracerTest_PureJSStackTrace_Test),
    pub SetUp: unsafe fn(*mut LogStackTracerTest_PureJSStackTrace_Test),
    pub TearDown: unsafe fn(*mut LogStackTracerTest_PureJSStackTrace_Test),
    pub TestBody: unsafe fn(*mut LogStackTracerTest_PureJSStackTrace_Test),
    pub Setup: unsafe fn(*mut LogStackTracerTest_PureJSStackTrace_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LogStackTracerTest_PureJSStackTrace_Test_VTABLE: rt::Const<(
    rt::VTable<LogStackTracerTest_PureJSStackTrace_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogStackTracerTest_PureJSStackTrace_Test_vtable {
        destroy: LogStackTracerTest_PureJSStackTrace_Test::dtor,
        delete: |p0| unsafe {
            LogStackTracerTest_PureJSStackTrace_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LogStackTracerTest_PureJSStackTrace_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LogStackTracerTest_PureJSStackTrace_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        v8_TestWithIsolate::ctor(this as *mut v8_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const LogStackTracerTest_PureJSStackTrace_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // This test does not pass with inlining enabled since inlined functions
        // don't appear in the stack trace.
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).turbo_inlining, false);
        rt::large!(sample, TickSample);
        TickSample::ctor(sample);
        TraceExtension::InitTraceEnv(sample);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let context = NewTraceContext(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        ));
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        // Create global function JSFuncDoTrace which calls
        // extension function js_trace() with the current frame pointer value.
        CreateTraceCallerFunction(context, c"JSFuncDoTrace".as_ptr(), c"js_trace".as_ptr());
        let result = CompileRun(c"function JSTrace() {         JSFuncDoTrace();};\nfunction OuterJSTrace() {         JSTrace();};\nOuterJSTrace();\ntrue;".as_ptr());
        rt::check!(!result.base.base.IsEmpty(), V8_Fatal, c"!result.IsEmpty()");
        rt::check!((*sample).has_external_callback, V8_Fatal, c"sample.has_external_callback");
        let _cmp = CmpEQImpl_usize_usize(
            rt::fn_address(TraceExtension::JSTrace as unsafe fn(*const FunctionCallbackInfo_Value)),
            *(*sample).external_callback_entry() as usize,
        );
        rt::check!(_cmp, V8_Fatal, c"(reinterpret_cast<v8::internal::Address>(i::TraceExtension::JSTrace)) == reinterpret_cast<Address>(sample.external_callback_entry)");
        // Stack sampling will start from the caller of JSFuncDoTrace, i.e. "JSTrace"
        let base: u32 = 0;
        let _cmp = CmpGTImpl_u16_u32((*sample).frames_count, base.wrapping_add(1));
        rt::check!(_cmp, V8_Fatal, c"sample.frames_count > base + 1");
        rt::check!(
            IsAddressWithinFuncCode_Local_Context(
                context,
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                c"JSTrace".as_ptr(),
                *(&raw mut (*sample).stack as *mut *mut rt::c_void).offset(base as isize)
            ),
            V8_Fatal,
            c"IsAddressWithinFuncCode(context, i_isolate(), \"JSTrace\", sample.stack[base + 0])"
        );
        rt::check!(
            IsAddressWithinFuncCode_Local_Context(
                context,
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                c"OuterJSTrace".as_ptr(),
                *(&raw mut (*sample).stack as *mut *mut rt::c_void).offset(base.wrapping_add(1) as isize)
            ),
            V8_Fatal,
            c"IsAddressWithinFuncCode(context, i_isolate(), \"OuterJSTrace\", sample.stack[base + 1])"
        );
    }
}

pub static LogStackTracerTest_PureJSStackTrace_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LogStackTracerTest_PureJSStackTrace_Test_test_info_() {
    *LogStackTracerTest_PureJSStackTrace_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8b34);
        string::ctor_0(t_1.p(), c"LogStackTracerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PureJSStackTrace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/logging/log-stack-tracer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    207,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetSetUpCaseOrSuite(
                c"../../test/unittests/logging/log-stack-tracer-unittest.cc".as_ptr(),
                207,
            ),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetTearDownCaseOrSuite(
                c"../../test/unittests/logging/log-stack-tracer-unittest.cc".as_ptr(),
                207,
            ),
            unique_ptr_8b34::release({
                *t_4.p() = make_unique_4ad7();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LogStackTracerTest_PureJSStackTrace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { v8_TestWithIsolate::dtor(this as *mut v8_TestWithIsolate); }
}

pub unsafe fn CFuncDoTrace(dummy_param: u8) {
    let fp: usize = rt::frame_address() as usize;
    TraceExtension::DoTrace(fp);
}

pub unsafe fn CFunc(depth: i32) -> i32 {
    if depth <= 0 {
        CFuncDoTrace(0);
        0
    } else {
        CFunc(depth.wrapping_sub(1)).wrapping_add(1)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogStackTracerTest_PureCStackTrace_Test {
    pub base: v8_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogStackTracerTest_PureCStackTrace_Test_vtable {
    pub destroy: unsafe fn(*mut LogStackTracerTest_PureCStackTrace_Test),
    pub delete: unsafe fn(*mut LogStackTracerTest_PureCStackTrace_Test),
    pub SetUp: unsafe fn(*mut LogStackTracerTest_PureCStackTrace_Test),
    pub TearDown: unsafe fn(*mut LogStackTracerTest_PureCStackTrace_Test),
    pub TestBody: unsafe fn(*mut LogStackTracerTest_PureCStackTrace_Test),
    pub Setup: unsafe fn(*mut LogStackTracerTest_PureCStackTrace_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LogStackTracerTest_PureCStackTrace_Test_VTABLE: rt::Const<(
    rt::VTable<LogStackTracerTest_PureCStackTrace_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogStackTracerTest_PureCStackTrace_Test_vtable {
        destroy: LogStackTracerTest_PureCStackTrace_Test::dtor,
        delete: |p0| unsafe {
            LogStackTracerTest_PureCStackTrace_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LogStackTracerTest_PureCStackTrace_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LogStackTracerTest_PureCStackTrace_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        v8_TestWithIsolate::ctor(this as *mut v8_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const LogStackTracerTest_PureCStackTrace_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(sample, TickSample);
        TickSample::ctor(sample);
        TraceExtension::InitTraceEnv(sample);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let context = NewTraceContext(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        ));
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        let _cmp = CmpEQImpl_i32_i32(10, CFunc(10));
        rt::check!(_cmp, V8_Fatal, c"10 == CFunc(10)");
    }
}

pub static LogStackTracerTest_PureCStackTrace_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LogStackTracerTest_PureCStackTrace_Test_test_info_() {
    *LogStackTracerTest_PureCStackTrace_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5c0b);
        string::ctor_0(t_1.p(), c"LogStackTracerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PureCStackTrace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/logging/log-stack-tracer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    281,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetSetUpCaseOrSuite(
                c"../../test/unittests/logging/log-stack-tracer-unittest.cc".as_ptr(),
                281,
            ),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetTearDownCaseOrSuite(
                c"../../test/unittests/logging/log-stack-tracer-unittest.cc".as_ptr(),
                281,
            ),
            unique_ptr_5c0b::release({
                *t_4.p() = make_unique_2bb5();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LogStackTracerTest_PureCStackTrace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { v8_TestWithIsolate::dtor(this as *mut v8_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogStackTracerTest_JsEntrySp_Test {
    pub base: v8_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogStackTracerTest_JsEntrySp_Test_vtable {
    pub destroy: unsafe fn(*mut LogStackTracerTest_JsEntrySp_Test),
    pub delete: unsafe fn(*mut LogStackTracerTest_JsEntrySp_Test),
    pub SetUp: unsafe fn(*mut LogStackTracerTest_JsEntrySp_Test),
    pub TearDown: unsafe fn(*mut LogStackTracerTest_JsEntrySp_Test),
    pub TestBody: unsafe fn(*mut LogStackTracerTest_JsEntrySp_Test),
    pub Setup: unsafe fn(*mut LogStackTracerTest_JsEntrySp_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LogStackTracerTest_JsEntrySp_Test_VTABLE: rt::Const<
    (rt::VTable<LogStackTracerTest_JsEntrySp_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogStackTracerTest_JsEntrySp_Test_vtable {
        destroy: LogStackTracerTest_JsEntrySp_Test::dtor,
        delete: |p0| unsafe {
            LogStackTracerTest_JsEntrySp_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LogStackTracerTest_JsEntrySp_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LogStackTracerTest_JsEntrySp_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        v8_TestWithIsolate::ctor(this as *mut v8_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const LogStackTracerTest_JsEntrySp_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let context = NewTraceContext(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        ));
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        rt::check!(TraceExtension::GetJsEntrySp() == 0, V8_Fatal, c"!i::TraceExtension::GetJsEntrySp()");
        CompileRun(c"a = 1; b = a + 1;".as_ptr());
        rt::check!(TraceExtension::GetJsEntrySp() == 0, V8_Fatal, c"!i::TraceExtension::GetJsEntrySp()");
        CompileRun(c"js_entry_sp();".as_ptr());
        rt::check!(TraceExtension::GetJsEntrySp() == 0, V8_Fatal, c"!i::TraceExtension::GetJsEntrySp()");
        CompileRun(c"js_entry_sp_level2();".as_ptr());
        rt::check!(TraceExtension::GetJsEntrySp() == 0, V8_Fatal, c"!i::TraceExtension::GetJsEntrySp()");
    }
}

pub static LogStackTracerTest_JsEntrySp_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LogStackTracerTest_JsEntrySp_Test_test_info_() {
    *LogStackTracerTest_JsEntrySp_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_677e);
        string::ctor_0(t_1.p(), c"LogStackTracerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JsEntrySp".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/logging/log-stack-tracer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    291,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetSetUpCaseOrSuite(
                c"../../test/unittests/logging/log-stack-tracer-unittest.cc".as_ptr(),
                291,
            ),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetTearDownCaseOrSuite(
                c"../../test/unittests/logging/log-stack-tracer-unittest.cc".as_ptr(),
                291,
            ),
            unique_ptr_677e::release({
                *t_4.p() = __Cr_make_unique_d288_712_9d288();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LogStackTracerTest_JsEntrySp_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { v8_TestWithIsolate::dtor(this as *mut v8_TestWithIsolate); }
}
