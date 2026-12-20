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
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_internal::kSmiValueSize;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{Object, side_effect_type};
use crate::include::v8_primitive::{Integer, String_};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Signature, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_3533, unique_ptr_5c0b, unique_ptr_677e, unique_ptr_8b34, unique_ptr_Extension,
    unique_ptr_TraceExtension,
};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::basic_string;
use crate::src::api::api::{RegisterExtension, Utils, ValidateCallbackInfo_Value};
use crate::src::base::logging::{CmpEQImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::base::strings::SNPrintF;
use crate::src::copies::base::logging::CmpEQImpl_usize_i32;
use crate::src::execution::frames::{StackFrame, StackFrameIterator, StackFrame_vtable};
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::casting::internal_Cast_Tagged_Object_SourceLocation_520_19179;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::tagged::internal_Tagged_c3d49;
use crate::src::profiler::tick_sample::TickSample;
use crate::test_::unittests::api::api_test_utils::{CompileRun, v8_int, v8_str};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::make_unique_TraceExtension_0;
use crate::test_::unittests::copies::src::base::logging::CmpGTImpl_u16_u32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::internal_GetTypeId_TestWithIsolate_417_8eb79;
use crate::test_::unittests::logging::trace_extension::TraceExtension;
use crate::test_::unittests::test_utils::{TestWithIsolate, WithDefaultPlatformMixin, WithIsolateMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub unsafe fn NewTraceContext(isolate: *mut Isolate) -> Local<Context> {
    if NewTraceContext_registered_guard.begin() {
        *NewTraceContext_registered.p() = {
            rt::temp!(t_1, unique_ptr_TraceExtension);
            *t_1.p() = make_unique_TraceExtension_0();
            RegisterExtension(unique_ptr_Extension::__Cr_new_T_192_5224d::<TraceExtension>(t_1.live()));
            true
        };
        NewTraceContext_registered_guard.end();
    }
    let mut extension_names: [*const i8; 1] = [c"v8/trace".as_ptr()];
    let mut config = ExtensionConfiguration::new_i32(1, &raw mut extension_names as *mut *const i8);
    Context::New(
        isolate,
        &raw mut config,
        MaybeLocal::<ObjectTemplate>::new(),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    )
}

pub static NewTraceContext_registered: rt::Global<bool> = rt::Global::zeroed();

pub static NewTraceContext_registered_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn IsAddressWithinFuncCode(
    function: internal_Tagged_c3d49<JSFunction>,
    isolate: *mut crate::src::execution::isolate::Isolate,
    addr: *mut rt::c_void,
) -> bool {
    let code = JSFunction::abstract_code_Isolate(function.op_arrow(), isolate);
    AbstractCode::contains(code.op_arrow(), isolate, addr as usize)
}

pub unsafe fn IsAddressWithinFuncCode_Local_Context(
    context: Local<Context>,
    isolate: *mut crate::src::execution::isolate::Isolate,
    func_name: *const i8,
    addr: *mut rt::c_void,
) -> bool {
    let func = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const context))),
        context,
        Local::<Value>::new_T_373::<String_>(v8_str(func_name)),
    ));
    rt::check!(Value::IsFunction(Local::<Value>::op_arrow(&raw const func)), V8_Fatal, c"func->IsFunction()");
    let js_func = internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
        Utils::OpenDirectHandle_Data_ptr(Local::<Value>::op_deref(&raw const func) as *const Data, false)
            .internal_op_deref_const_1a7e3(),
        SourceLocation::CurrentIfDebug(),
    );
    IsAddressWithinFuncCode(js_func, isolate, addr)
}

/// This C++ function is called as a constructor, to grab the frame pointer
/// from the calling function.  When this function runs, the stack contains
/// a C_Entry frame and a Construct frame above the calling function's frame.
pub unsafe fn construct_call(info: *const FunctionCallbackInfo<Value>) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info) as *mut crate::src::execution::isolate::Isolate;
    rt::local!(frame_iterator, StackFrameIterator);
    StackFrameIterator::ctor(frame_iterator, isolate);
    rt::check!(StackFrame::is_exit(StackFrameIterator::frame(frame_iterator)) || StackFrame::is_builtin_exit(StackFrameIterator::frame(frame_iterator)) || StackFrame::is_api_callback_exit(StackFrameIterator::frame(frame_iterator)), V8_Fatal, c"frame_iterator.frame()->is_exit() || frame_iterator.frame()->is_builtin_exit() || frame_iterator.frame()->is_api_callback_exit()");
    StackFrameIterator::Advance(frame_iterator);
    rt::check!(
        StackFrame::is_construct(StackFrameIterator::frame(frame_iterator))
            || StackFrame::is_fast_construct(StackFrameIterator::frame(frame_iterator)),
        V8_Fatal,
        c"frame_iterator.frame()->is_construct() || frame_iterator.frame()->is_fast_construct()"
    );
    StackFrameIterator::Advance(frame_iterator);
    let this_1 = StackFrameIterator::frame(frame_iterator) as *const StackFrame;
    if ((**(this_1 as *const *const StackFrame_vtable)).type_)(this_1) == StackFrame::STUB {
        // Skip over bytecode handler frame.
        StackFrameIterator::Advance(frame_iterator);
    }
    let calling_frame = StackFrameIterator::frame(frame_iterator);
    rt::check!(StackFrame::is_javascript(calling_frame), V8_Fatal, c"calling_frame->is_javascript()");
    let context = Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info));
    let mut fp = StackFrame::fp(calling_frame);
    let kSmiValueMask: usize = (1 << (kSmiValueSize - 1)) - 1;
    let low_bits = (fp & kSmiValueMask) as i32;
    fp = fp.wrapping_shr((kSmiValueSize - 1) as u32);
    let high_bits = (fp & kSmiValueMask) as i32;
    fp = fp.wrapping_shr((kSmiValueSize - 1) as u32);
    // Ensure all the bits are successfully encoded.
    let _cmp = CmpEQImpl_usize_i32(fp, 0);
    rt::check!(_cmp, V8_Fatal, c"fp == 0");
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info)),
        context,
        Local::<Value>::new_T_373::<String_>(v8_str(c"low_bits".as_ptr())),
        Local::<Value>::new_T_373::<Integer>(v8_int(low_bits)),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info)),
        context,
        Local::<Value>::new_T_373::<String_>(v8_str(c"high_bits".as_ptr())),
        Local::<Value>::new_T_373::<Integer>(v8_int(high_bits)),
    ));
    ReturnValue::<Value>::Set_T::<Object>(
        &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info),
    );
}

/// Use the API to create a JSFunction object that calls the above C++ function.
pub unsafe fn CreateFramePointerGrabberConstructor(context: Local<Context>, constructor_name: *const i8) {
    let constructor_template = FunctionTemplate::New(
        Isolate::GetCurrent(),
        Some(construct_call),
        Local::<Data>::new(),
        Local::<Signature>::new(),
        0,
        constructor_behavior::kAllow,
        side_effect_type::kHasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    FunctionTemplate::SetClassName(
        Local::<FunctionTemplate>::op_arrow(&raw const constructor_template),
        v8_str(c"FPGrabber".as_ptr()),
    );
    let fun = MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
        Local::<FunctionTemplate>::op_arrow(&raw const constructor_template),
        context,
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const context))),
        context,
        Local::<Value>::new_T_373::<String_>(v8_str(constructor_name)),
        Local::<Value>::new_T_373::<Function>(fun),
    ));
}

/// Creates a global function named 'func_name' that calls the tracing
/// function 'trace_func_name' with an actual EBP register value,
/// encoded as one or two Smis.
pub unsafe fn CreateTraceCallerFunction(context: Local<Context>, func_name: *const i8, trace_func_name: *const i8) {
    rt::local!(trace_call_buf, __Cr_array_b7f31<i8, 256>);
    SNPrintF(
        <__Cr_span_af3c9<i8>>::__Cr_new_T_456_04e8d::<256>(trace_call_buf),
        c"function %s() {  fp = new FPGrabber();  %s(fp.low_bits, fp.high_bits);}".as_ptr(),
        rt::va!(func_name, trace_func_name),
    );
    // Create the FPGrabber function, which grabs the caller's frame pointer
    // when called as a constructor.
    CreateFramePointerGrabberConstructor(context, c"FPGrabber".as_ptr());
    // Compile the script.
    CompileRun(__Cr_array_b7f31::<i8, 256>::data(trace_call_buf));
}

/// This test verifies that stack tracing works when called during
/// execution of a native function called from JS code. In this case,
/// TickSample::Trace uses Isolate::c_entry_fp as a starting point for stack
/// walking.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogStackTracerTest_CFromJSStackTrace_Test {
    pub base: TestWithIsolate,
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
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const LogStackTracerTest_CFromJSStackTrace_Test_VTABLE.0.0.slots as *const rt::Table;
        // This test verifies that stack tracing works when called during
        // execution of a native function called from JS code. In this case,
        // TickSample::Trace uses Isolate::c_entry_fp as a starting point for stack
        // walking.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // BUG(1303) Inlining of JSFuncDoTrace() in JSTrace below breaks this test.
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).turbo_inlining, false);
        rt::local!(sample, TickSample);
        TickSample::ctor(sample);
        TraceExtension::InitTraceEnv(sample);
        let _scope = rt::scoped(HandleScope::new(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        )));
        let context = NewTraceContext(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        ));
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        // Create global function JSFuncDoTrace which calls
        // extension function trace() with the current frame pointer value.
        CreateTraceCallerFunction(context, c"JSFuncDoTrace".as_ptr(), c"trace".as_ptr());
        let result = CompileRun(c"function JSTrace() {         JSFuncDoTrace();};\nJSTrace();\ntrue;".as_ptr());
        rt::check!(!result.base.base.IsEmpty(), V8_Fatal, c"!result.IsEmpty()");
        // When stack tracer is invoked, the stack should look as follows:
        // script [JS]
        //   JSTrace() [JS]
        //     JSFuncDoTrace() [JS] [captures EBP value and encodes it as Smi]
        //       trace(EBP) [native (extension)]
        //         DoTrace(EBP) [native]
        //           TickSample::Trace

        rt::check!((*sample).has_external_callback, V8_Fatal, c"sample.has_external_callback");
        let _cmp = CmpEQImpl_usize_usize(
            rt::fn_address(TraceExtension::Trace as unsafe fn(*const FunctionCallbackInfo<Value>)),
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
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"JSFuncDoTrace".as_ptr(),
                *(&raw mut (*sample).stack as *mut *mut rt::c_void).offset(base as isize)
            ),
            V8_Fatal,
            c"IsAddressWithinFuncCode(context, i_isolate(), \"JSFuncDoTrace\", sample.stack[base + 0])"
        );
        rt::check!(
            IsAddressWithinFuncCode_Local_Context(
                context,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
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
    *LogStackTracerTest_CFromJSStackTrace_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_3533);
            <basic_string<i8>>::ctor_0(t_1.p(), c"LogStackTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"CFromJSStackTrace".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/logging/log-stack-tracer-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        159,
                    );
                    t_2.live()
                },
                internal_GetTypeId_TestWithIsolate_417_8eb79(),
                SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/logging/log-stack-tracer-unittest.cc".as_ptr(),
                    159,
                ),
                SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/logging/log-stack-tracer-unittest.cc".as_ptr(),
                    159,
                ),
                unique_ptr_3533::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LogStackTracerTest_CFromJSStackTrace_Test>>(
                        TestFactoryImpl::<LogStackTracerTest_CFromJSStackTrace_Test>::internal_new_aa88f(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LogStackTracerTest_CFromJSStackTrace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

/// This test verifies that stack tracing works when called during
/// execution of JS code. However, as calling TickSample::Trace requires
/// entering native code, we can only emulate pure JS by erasing
/// Isolate::c_entry_fp value. In this case, TickSample::Trace uses passed frame
/// pointer value as a starting point for stack walking.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogStackTracerTest_PureJSStackTrace_Test {
    pub base: TestWithIsolate,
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
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const LogStackTracerTest_PureJSStackTrace_Test_VTABLE.0.0.slots as *const rt::Table;
        // This test verifies that stack tracing works when called during
        // execution of JS code. However, as calling TickSample::Trace requires
        // entering native code, we can only emulate pure JS by erasing
        // Isolate::c_entry_fp value. In this case, TickSample::Trace uses passed frame
        // pointer value as a starting point for stack walking.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // This test does not pass with inlining enabled since inlined functions
        // don't appear in the stack trace.
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).turbo_inlining, false);
        rt::local!(sample, TickSample);
        TickSample::ctor(sample);
        TraceExtension::InitTraceEnv(sample);
        let _scope = rt::scoped(HandleScope::new(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        )));
        let context = NewTraceContext(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        ));
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        // Create global function JSFuncDoTrace which calls
        // extension function js_trace() with the current frame pointer value.
        CreateTraceCallerFunction(context, c"JSFuncDoTrace".as_ptr(), c"js_trace".as_ptr());
        let result = CompileRun(c"function JSTrace() {         JSFuncDoTrace();};\nfunction OuterJSTrace() {         JSTrace();};\nOuterJSTrace();\ntrue;".as_ptr());
        rt::check!(!result.base.base.IsEmpty(), V8_Fatal, c"!result.IsEmpty()");
        // When stack tracer is invoked, the stack should look as follows:
        // script [JS]
        //   OuterJSTrace() [JS]
        //     JSTrace() [JS]
        //       JSFuncDoTrace() [JS]
        //         js_trace(EBP) [native (extension)]
        //           DoTraceHideCEntryFPAddress(EBP) [native]
        //             TickSample::Trace
        //

        rt::check!((*sample).has_external_callback, V8_Fatal, c"sample.has_external_callback");
        let _cmp = CmpEQImpl_usize_usize(
            rt::fn_address(TraceExtension::JSTrace as unsafe fn(*const FunctionCallbackInfo<Value>)),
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
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"JSTrace".as_ptr(),
                *(&raw mut (*sample).stack as *mut *mut rt::c_void).offset(base as isize)
            ),
            V8_Fatal,
            c"IsAddressWithinFuncCode(context, i_isolate(), \"JSTrace\", sample.stack[base + 0])"
        );
        rt::check!(
            IsAddressWithinFuncCode_Local_Context(
                context,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8b34);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LogStackTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PureJSStackTrace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/logging/log-stack-tracer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    207,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/logging/log-stack-tracer-unittest.cc".as_ptr(),
                207,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/logging/log-stack-tracer-unittest.cc".as_ptr(),
                207,
            ),
            unique_ptr_8b34::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LogStackTracerTest_PureJSStackTrace_Test>>(
                    TestFactoryImpl::<LogStackTracerTest_PureJSStackTrace_Test>::internal_new_fc9bada89cc19c8c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LogStackTracerTest_PureJSStackTrace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

pub unsafe fn CFuncDoTrace(dummy_param: u8) {
    let fp = rt::frame_address() as usize;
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

/// This test verifies that stack tracing doesn't crash when called on
/// pure native code. TickSample::Trace only unrolls JS code, so we can't
/// get any meaningful info here.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogStackTracerTest_PureCStackTrace_Test {
    pub base: TestWithIsolate,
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
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const LogStackTracerTest_PureCStackTrace_Test_VTABLE.0.0.slots as *const rt::Table;
        // This test verifies that stack tracing doesn't crash when called on
        // pure native code. TickSample::Trace only unrolls JS code, so we can't
        // get any meaningful info here.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(sample, TickSample);
        TickSample::ctor(sample);
        TraceExtension::InitTraceEnv(sample);
        let _scope = rt::scoped(HandleScope::new(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        )));
        let context = NewTraceContext(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        ));
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        // Check that sampler doesn't crash
        let _cmp = base_CmpEQImpl_T_T_424_52daf(10, CFunc(10));
        rt::check!(_cmp, V8_Fatal, c"10 == CFunc(10)");
    }
}

pub static LogStackTracerTest_PureCStackTrace_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LogStackTracerTest_PureCStackTrace_Test_test_info_() {
    *LogStackTracerTest_PureCStackTrace_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_5c0b);
            <basic_string<i8>>::ctor_0(t_1.p(), c"LogStackTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"PureCStackTrace".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/logging/log-stack-tracer-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        281,
                    );
                    t_2.live()
                },
                internal_GetTypeId_TestWithIsolate_417_8eb79(),
                SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/logging/log-stack-tracer-unittest.cc".as_ptr(),
                    281,
                ),
                SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/logging/log-stack-tracer-unittest.cc".as_ptr(),
                    281,
                ),
                unique_ptr_5c0b::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LogStackTracerTest_PureCStackTrace_Test>>(
                        TestFactoryImpl::<LogStackTracerTest_PureCStackTrace_Test>::internal_new_19a54(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LogStackTracerTest_PureCStackTrace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogStackTracerTest_JsEntrySp_Test {
    pub base: TestWithIsolate,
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
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const LogStackTracerTest_JsEntrySp_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        )));
        let context = NewTraceContext(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        ));
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_677e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LogStackTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JsEntrySp".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/logging/log-stack-tracer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    291,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/logging/log-stack-tracer-unittest.cc".as_ptr(),
                291,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/logging/log-stack-tracer-unittest.cc".as_ptr(),
                291,
            ),
            unique_ptr_677e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LogStackTracerTest_JsEntrySp_Test>>(TestFactoryImpl::<
                    LogStackTracerTest_JsEntrySp_Test,
                >::internal_new_be5d3(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LogStackTracerTest_JsEntrySp_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}
