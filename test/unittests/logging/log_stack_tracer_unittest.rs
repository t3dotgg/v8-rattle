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

use std::ptr;
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_extension::Extension;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_internal::SMI_VALUE_SIZE;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_object::SideEffectType;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate};
use crate::include::v8_value::Value;
use crate::lib::array::array;
use crate::lib::memory::{
    UniquePtrLogStackTracerTestCFromJSStackTraceTest, UniquePtrLogStackTracerTestJsEntrySpTest,
    UniquePtrLogStackTracerTestPureCStackTraceTest, UniquePtrLogStackTracerTestPureJSStackTraceTest, allocator,
    default_delete, make_unique, unique_ptr,
};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::src::api::api::{Utils, register_extension, validate_callback_info_value};
use crate::src::base::logging::{check, check_eq, cmp_eq_impl_i32_lhs, v8_fatal};
use crate::src::base::strings::snprintf;
use crate::src::execution::isolate;
use crate::src::execution::frames::{StackFrame, StackFrameIterator};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::objects::casting::cast;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::Tagged;
use crate::src::profiler::tick_sample::TickSample;
use crate::test_::unittests::api::api_test_utils::{compile_run_str, v8_int, v8_str};
use crate::test_::unittests::copies::lib::memory::make_unique_trace_extension;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_isolate_scope_mixin;
use crate::test_::unittests::logging::trace_extension::TraceExtension;
use crate::test_::unittests::test_utils::{CountersMode, TestWithIsolate, TestWithPlatform, WithIsolateMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn new_trace_context(isolate: Ptr<Isolate>) -> Local<Context> {
    if NEW_TRACE_CONTEXT_REGISTERED_GUARD.begin() {
        *NEW_TRACE_CONTEXT_REGISTERED.p().m() = {
            rt::scoped!(unique_ptr<TraceExtension, default_delete<TraceExtension>>, t = make_unique_trace_extension());
            register_extension(unique_ptr::<Extension, default_delete<Extension>>::from_unique_ptr(t.p()));
            true
        };
        NEW_TRACE_CONTEXT_REGISTERED_GUARD.end();
    }
    let mut extension_names: [Ptr<i8>; 1] = [c"v8/trace".p()];
    let mut config = ExtensionConfiguration::with_name_count(1, extension_names.p().cast());
    Context::make(
        isolate,
        config.p(),
        MaybeLocal::new(),
        MaybeLocal::new(),
        DeserializeInternalFieldsCallback::new(None, Ptr::null()),
        Ptr::null(),
        DeserializeContextDataCallback::new(None, Ptr::null()),
        DeserializeAPIWrapperCallback::new(None, Ptr::null()),
    )
}

pub static NEW_TRACE_CONTEXT_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub static NEW_TRACE_CONTEXT_REGISTERED_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn is_address_within_func_code(
    function: Tagged<JSFunction>,
    isolate: Ptr<isolate::Isolate>,
    addr: Ptr<rt::c_void>,
) -> bool {
    let code = function.abstract_code(isolate);
    code.contains(isolate, addr.raw() as usize)
}

pub unsafe fn is_address_within_func_code_context(
    context: Local<Context>,
    isolate: Ptr<isolate::Isolate>,
    func_name: Ptr<i8>,
    addr: Ptr<rt::c_void>,
) -> bool {
    let func = Ptr::to(&mut context.global().get(context, Local::from_local(v8_str(func_name)))).to_local_checked();
    check!(func.is_function(), c"func->IsFunction()");
    let js_func = cast::<JSFunction, Object, _, Tagged<JSFunction>>(
        Utils::open_direct_handle_data(func.deref().cast()).deref_object(),
    );
    is_address_within_func_code(js_func, isolate, addr)
}

/// This C++ function is called as a constructor, to grab the frame pointer
/// from the calling function.  When this function runs, the stack contains
/// a C_Entry frame and a Construct frame above the calling function's frame.
pub unsafe fn construct_call(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    let isolate = info.get_isolate().cast::<isolate::Isolate>();
    rt::local!(frame_iterator = StackFrameIterator::construct(isolate));
    check!(frame_iterator.frame().is_exit() || frame_iterator.frame().is_builtin_exit() || frame_iterator.frame().is_api_callback_exit(), c"frame_iterator.frame()->is_exit() || frame_iterator.frame()->is_builtin_exit() || frame_iterator.frame()->is_api_callback_exit()");
    frame_iterator.advance();
    check!(
        frame_iterator.frame().is_construct() || frame_iterator.frame().is_fast_construct(),
        c"frame_iterator.frame()->is_construct() || frame_iterator.frame()->is_fast_construct()"
    );
    frame_iterator.advance();
    if frame_iterator.frame().type_() == StackFrame::STUB {
        // Skip over bytecode handler frame.
        frame_iterator.advance();
    }
    let calling_frame = frame_iterator.frame();
    check!(calling_frame.is_javascript(), c"calling_frame->is_javascript()");
    let context = info.get_isolate().get_current_context();
    let mut fp = calling_frame.fp();
    let smi_value_mask: usize = (1 << (SMI_VALUE_SIZE - 1)) - 1;
    let low_bits = (fp & smi_value_mask) as i32;
    fp >>= SMI_VALUE_SIZE - 1;
    let high_bits = (fp & smi_value_mask) as i32;
    fp >>= SMI_VALUE_SIZE - 1;
    // Ensure all the bits are successfully encoded.
    let _cmp = cmp_eq_impl_i32_lhs(fp, 0);
    rt::check!(_cmp, v8_fatal, c"fp == 0");
    Ptr::to(&mut info.this_().set(
        context,
        Local::from_local(v8_str(c"low_bits".p())),
        Local::from_local_integer(v8_int(low_bits)),
    ))
    .from_just_move();
    Ptr::to(&mut info.this_().set(
        context,
        Local::from_local(v8_str(c"high_bits".p())),
        Local::from_local_integer(v8_int(high_bits)),
    ))
    .from_just_move();
    Ptr::to(&mut info.get_return_value()).set_local(info.this_());
}

pub unsafe fn construct_call_plain(p0: *const FunctionCallbackInfo<Value>) { construct_call(Ptr::new(p0)) }

/// Use the API to create a JSFunction object that calls the above C++ function.
pub unsafe fn create_frame_pointer_grabber_constructor(context: Local<Context>, constructor_name: Ptr<i8>) {
    let constructor_template = FunctionTemplate::make(
        Isolate::get_current(),
        Some(construct_call_plain),
        Local::new(),
        Local::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        Ptr::null(),
        0,
        0,
        0,
    );
    constructor_template.set_class_name(v8_str(c"FPGrabber".p()));
    let fun = Ptr::to(&mut constructor_template.get_function(context)).to_local_checked();
    Ptr::to(&mut context.global().set(
        context,
        Local::from_local(v8_str(constructor_name)),
        Local::from_local_function(fun),
    ))
    .from_just_move();
}

/// Creates a global function named 'func_name' that calls the tracing
/// function 'trace_func_name' with an actual EBP register value,
/// encoded as one or two Smis.
pub unsafe fn create_trace_caller_function(context: Local<Context>, func_name: Ptr<i8>, trace_func_name: Ptr<i8>) {
    rt::local!(trace_call_buf, array<i8, 256>);
    snprintf(
        span::from_array_mut(trace_call_buf),
        c"function %s() {  fp = new FPGrabber();  %s(fp.low_bits, fp.high_bits);}".p(),
        rt::va!(func_name, trace_func_name),
    );
    // Create the FPGrabber function, which grabs the caller's frame pointer
    // when called as a constructor.
    create_frame_pointer_grabber_constructor(context, c"FPGrabber".p());
    // Compile the script.
    compile_run_str(trace_call_buf.data_mut());
}

/// This test verifies that stack tracing works when called during
/// execution of a native function called from JS code. In this case,
/// TickSample::Trace uses Isolate::c_entry_fp as a starting point for stack
/// walking.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogStackTracerTestCFromJSStackTraceTest {
    pub base: TestWithIsolate,
}

rt::derives!(LogStackTracerTestCFromJSStackTraceTest, base: TestWithIsolate);

impl LogStackTracerTestCFromJSStackTraceTest {
    pub unsafe fn test_body(&self) {
        // BUG(1303) Inlining of JSFuncDoTrace() in js_trace below breaks this test.
        V8_FLAGS.turbo_inlining.set(false);
        rt::local!(sample = TickSample::construct());
        TraceExtension::init_trace_env(sample);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let context = new_trace_context(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        // Create global function JSFuncDoTrace which calls
        // extension function trace() with the current frame pointer value.
        create_trace_caller_function(context, c"JSFuncDoTrace".p(), c"trace".p());
        let result = compile_run_str(c"function JSTrace() {         JSFuncDoTrace();};\nJSTrace();\ntrue;".p());
        check!(!result.base.is_empty(), c"!result.IsEmpty()");
        // When stack tracer is invoked, the stack should look as follows:
        // script [JS]
        //   js_trace() [JS]
        //     JSFuncDoTrace() [JS] [captures EBP value and encodes it as Smi]
        //       trace(EBP) [native (extension)]
        //         do_trace(EBP) [native]
        //           TickSample::Trace

        check!(sample.has_external_callback, c"sample.has_external_callback");
        check_eq!(rt::fn_address(TraceExtension::trace_plain as unsafe fn(*const FunctionCallbackInfo<Value>)), (*sample.external_callback_entry()).raw() as usize, c"(reinterpret_cast<v8::internal::Address>(i::TraceExtension::Trace)) == reinterpret_cast<Address>(sample.external_callback_entry)");
        // Stack tracing will start from the first JS function, i.e. "JSFuncDoTrace"
        let base: u32 = 0;
        let _cmp = sample.frames_count as u32 > base + 1;
        rt::check!(_cmp, v8_fatal, c"sample.frames_count > base + 1");
        check!(
            is_address_within_func_code_context(
                context,
                self.i_isolate(),
                c"JSFuncDoTrace".p(),
                *sample.stack.p().cast::<Ptr<rt::c_void>>().offset(base as isize)
            ),
            c"IsAddressWithinFuncCode(context, i_isolate(), \"JSFuncDoTrace\", sample.stack[base + 0])"
        );
        check!(
            is_address_within_func_code_context(
                context,
                self.i_isolate(),
                c"JSTrace".p(),
                *sample.stack.p().cast::<Ptr<rt::c_void>>().offset((base + 1) as isize)
            ),
            c"IsAddressWithinFuncCode(context, i_isolate(), \"JSTrace\", sample.stack[base + 1])"
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LogStackTracerTest".p(), rt::zeroed!(allocator<i8>))).0), c"CFromJSStackTrace".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/logging/log-stack-tracer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 159)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/logging/log-stack-tracer-unittest.cc".p(), 159), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/logging/log-stack-tracer-unittest.cc".p(), 159), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLogStackTracerTestCFromJSStackTraceTest>(TestFactoryImpl::<LogStackTracerTestCFromJSStackTraceTest>::new_log_stack_tracer_test_c_from_js_stack_trace_test())).0).release().cast())
    };
}

impl LogStackTracerTestCFromJSStackTraceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOG_STACK_TRACER_TEST_C_FROM_JS_STACK_TRACE_TEST_VTABLE));
        // This test verifies that stack tracing works when called during
        // execution of a native function called from JS code. In this case,
        // TickSample::Trace uses Isolate::c_entry_fp as a starting point for stack
        // walking.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogStackTracerTestCFromJSStackTraceTestVtable {
    pub destroy: unsafe fn(*mut LogStackTracerTestCFromJSStackTraceTest),
    pub delete: unsafe fn(*mut LogStackTracerTestCFromJSStackTraceTest),
    pub set_up: unsafe fn(*mut LogStackTracerTestCFromJSStackTraceTest),
    pub tear_down: unsafe fn(*mut LogStackTracerTestCFromJSStackTraceTest),
    pub test_body: unsafe fn(*mut LogStackTracerTestCFromJSStackTraceTest),
    pub setup: unsafe fn(*mut LogStackTracerTestCFromJSStackTraceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOG_STACK_TRACER_TEST_C_FROM_JS_STACK_TRACE_TEST_VTABLE: rt::Const<(
    rt::VTable<LogStackTracerTestCFromJSStackTraceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LogStackTracerTestCFromJSStackTraceTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// This test verifies that stack tracing works when called during
/// execution of JS code. However, as calling TickSample::Trace requires
/// entering native code, we can only emulate pure JS by erasing
/// Isolate::c_entry_fp value. In this case, TickSample::Trace uses passed frame
/// pointer value as a starting point for stack walking.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogStackTracerTestPureJSStackTraceTest {
    pub base: TestWithIsolate,
}

rt::derives!(LogStackTracerTestPureJSStackTraceTest, base: TestWithIsolate);

impl LogStackTracerTestPureJSStackTraceTest {
    pub unsafe fn test_body(&self) {
        // This test does not pass with inlining enabled since inlined functions
        // don't appear in the stack trace.
        V8_FLAGS.turbo_inlining.set(false);
        rt::local!(sample = TickSample::construct());
        TraceExtension::init_trace_env(sample);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let context = new_trace_context(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        // Create global function JSFuncDoTrace which calls
        // extension function js_trace() with the current frame pointer value.
        create_trace_caller_function(context, c"JSFuncDoTrace".p(), c"js_trace".p());
        let result = compile_run_str(c"function JSTrace() {         JSFuncDoTrace();};\nfunction OuterJSTrace() {         JSTrace();};\nOuterJSTrace();\ntrue;".p());
        check!(!result.base.is_empty(), c"!result.IsEmpty()");
        // When stack tracer is invoked, the stack should look as follows:
        // script [JS]
        //   OuterJSTrace() [JS]
        //     js_trace() [JS]
        //       JSFuncDoTrace() [JS]
        //         js_trace(EBP) [native (extension)]
        //           do_trace_hide_c_entry_fp_address(EBP) [native]
        //             TickSample::Trace
        //

        check!(sample.has_external_callback, c"sample.has_external_callback");
        check_eq!(rt::fn_address(TraceExtension::js_trace_plain as unsafe fn(*const FunctionCallbackInfo<Value>)), (*sample.external_callback_entry()).raw() as usize, c"(reinterpret_cast<v8::internal::Address>(i::TraceExtension::JSTrace)) == reinterpret_cast<Address>(sample.external_callback_entry)");
        // Stack sampling will start from the caller of JSFuncDoTrace, i.e. "JSTrace"
        let base: u32 = 0;
        let _cmp = sample.frames_count as u32 > base + 1;
        rt::check!(_cmp, v8_fatal, c"sample.frames_count > base + 1");
        check!(
            is_address_within_func_code_context(
                context,
                self.i_isolate(),
                c"JSTrace".p(),
                *sample.stack.p().cast::<Ptr<rt::c_void>>().offset(base as isize)
            ),
            c"IsAddressWithinFuncCode(context, i_isolate(), \"JSTrace\", sample.stack[base + 0])"
        );
        check!(
            is_address_within_func_code_context(
                context,
                self.i_isolate(),
                c"OuterJSTrace".p(),
                *sample.stack.p().cast::<Ptr<rt::c_void>>().offset((base + 1) as isize)
            ),
            c"IsAddressWithinFuncCode(context, i_isolate(), \"OuterJSTrace\", sample.stack[base + 1])"
        );
    }
}

pub static LOG_STACK_TRACER_TEST_PURE_JS_STACK_TRACE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_log_stack_tracer_test_pure_js_stack_trace_test_test_info() {
    *LOG_STACK_TRACER_TEST_PURE_JS_STACK_TRACE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LogStackTracerTest".p(), rt::zeroed!(allocator<i8>))).0), c"PureJSStackTrace".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/logging/log-stack-tracer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 207)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/logging/log-stack-tracer-unittest.cc".p(), 207), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/logging/log-stack-tracer-unittest.cc".p(), 207), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLogStackTracerTestPureJSStackTraceTest>(TestFactoryImpl::<LogStackTracerTestPureJSStackTraceTest>::new_log_stack_tracer_test_pure_js_stack_trace_test())).0).release().cast())
    };
}

impl LogStackTracerTestPureJSStackTraceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOG_STACK_TRACER_TEST_PURE_JS_STACK_TRACE_TEST_VTABLE));
        // This test verifies that stack tracing works when called during
        // execution of JS code. However, as calling TickSample::Trace requires
        // entering native code, we can only emulate pure JS by erasing
        // Isolate::c_entry_fp value. In this case, TickSample::Trace uses passed frame
        // pointer value as a starting point for stack walking.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogStackTracerTestPureJSStackTraceTestVtable {
    pub destroy: unsafe fn(*mut LogStackTracerTestPureJSStackTraceTest),
    pub delete: unsafe fn(*mut LogStackTracerTestPureJSStackTraceTest),
    pub set_up: unsafe fn(*mut LogStackTracerTestPureJSStackTraceTest),
    pub tear_down: unsafe fn(*mut LogStackTracerTestPureJSStackTraceTest),
    pub test_body: unsafe fn(*mut LogStackTracerTestPureJSStackTraceTest),
    pub setup: unsafe fn(*mut LogStackTracerTestPureJSStackTraceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOG_STACK_TRACER_TEST_PURE_JS_STACK_TRACE_TEST_VTABLE: rt::Const<(
    rt::VTable<LogStackTracerTestPureJSStackTraceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LogStackTracerTestPureJSStackTraceTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub unsafe fn c_func_do_trace(dummy_param: u8) {
    let fp = Ptr::new(rt::frame_address()).raw() as usize;
    TraceExtension::do_trace(fp);
}

pub unsafe fn c_func(depth: i32) -> i32 {
    if depth <= 0 {
        c_func_do_trace(0);
        0
    } else {
        c_func(depth - 1).wrapping_add(1)
    }
}

/// This test verifies that stack tracing doesn't crash when called on
/// pure native code. TickSample::Trace only unrolls JS code, so we can't
/// get any meaningful info here.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogStackTracerTestPureCStackTraceTest {
    pub base: TestWithIsolate,
}

rt::derives!(LogStackTracerTestPureCStackTraceTest, base: TestWithIsolate);

impl LogStackTracerTestPureCStackTraceTest {
    pub unsafe fn test_body(&self) {
        rt::local!(sample = TickSample::construct());
        TraceExtension::init_trace_env(sample);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let context = new_trace_context(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        // Check that sampler doesn't crash
        check_eq!(10, c_func(10), c"10 == CFunc(10)");
    }
}

pub static LOG_STACK_TRACER_TEST_PURE_C_STACK_TRACE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_log_stack_tracer_test_pure_c_stack_trace_test_test_info() {
    *LOG_STACK_TRACER_TEST_PURE_C_STACK_TRACE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LogStackTracerTest".p(), rt::zeroed!(allocator<i8>))).0), c"PureCStackTrace".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/logging/log-stack-tracer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 281)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/logging/log-stack-tracer-unittest.cc".p(), 281), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/logging/log-stack-tracer-unittest.cc".p(), 281), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLogStackTracerTestPureCStackTraceTest>(TestFactoryImpl::<LogStackTracerTestPureCStackTraceTest>::new_log_stack_tracer_test_pure_c_stack_trace_test())).0).release().cast())
    };
}

impl LogStackTracerTestPureCStackTraceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOG_STACK_TRACER_TEST_PURE_C_STACK_TRACE_TEST_VTABLE));
        // This test verifies that stack tracing doesn't crash when called on
        // pure native code. TickSample::Trace only unrolls JS code, so we can't
        // get any meaningful info here.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogStackTracerTestPureCStackTraceTestVtable {
    pub destroy: unsafe fn(*mut LogStackTracerTestPureCStackTraceTest),
    pub delete: unsafe fn(*mut LogStackTracerTestPureCStackTraceTest),
    pub set_up: unsafe fn(*mut LogStackTracerTestPureCStackTraceTest),
    pub tear_down: unsafe fn(*mut LogStackTracerTestPureCStackTraceTest),
    pub test_body: unsafe fn(*mut LogStackTracerTestPureCStackTraceTest),
    pub setup: unsafe fn(*mut LogStackTracerTestPureCStackTraceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOG_STACK_TRACER_TEST_PURE_C_STACK_TRACE_TEST_VTABLE: rt::Const<(
    rt::VTable<LogStackTracerTestPureCStackTraceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LogStackTracerTestPureCStackTraceTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogStackTracerTestJsEntrySpTest {
    pub base: TestWithIsolate,
}

rt::derives!(LogStackTracerTestJsEntrySpTest, base: TestWithIsolate);

impl LogStackTracerTestJsEntrySpTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let context = new_trace_context(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        check!(TraceExtension::get_js_entry_sp() == 0, c"!i::TraceExtension::GetJsEntrySp()");
        compile_run_str(c"a = 1; b = a + 1;".p());
        check!(TraceExtension::get_js_entry_sp() == 0, c"!i::TraceExtension::GetJsEntrySp()");
        compile_run_str(c"js_entry_sp();".p());
        check!(TraceExtension::get_js_entry_sp() == 0, c"!i::TraceExtension::GetJsEntrySp()");
        compile_run_str(c"js_entry_sp_level2();".p());
        check!(TraceExtension::get_js_entry_sp() == 0, c"!i::TraceExtension::GetJsEntrySp()");
    }
}

pub static LOG_STACK_TRACER_TEST_JS_ENTRY_SP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_log_stack_tracer_test_js_entry_sp_test_test_info() {
    *LOG_STACK_TRACER_TEST_JS_ENTRY_SP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LogStackTracerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"JsEntrySp".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/logging/log-stack-tracer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    291,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/logging/log-stack-tracer-unittest.cc".p(),
                291,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/log-stack-tracer-unittest.cc".p(),
                291,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLogStackTracerTestJsEntrySpTest>(
                    TestFactoryImpl::<LogStackTracerTestJsEntrySpTest>::new_log_stack_tracer_test_js_entry_sp_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LogStackTracerTestJsEntrySpTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOG_STACK_TRACER_TEST_JS_ENTRY_SP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogStackTracerTestJsEntrySpTestVtable {
    pub destroy: unsafe fn(*mut LogStackTracerTestJsEntrySpTest),
    pub delete: unsafe fn(*mut LogStackTracerTestJsEntrySpTest),
    pub set_up: unsafe fn(*mut LogStackTracerTestJsEntrySpTest),
    pub tear_down: unsafe fn(*mut LogStackTracerTestJsEntrySpTest),
    pub test_body: unsafe fn(*mut LogStackTracerTestJsEntrySpTest),
    pub setup: unsafe fn(*mut LogStackTracerTestJsEntrySpTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOG_STACK_TRACER_TEST_JS_ENTRY_SP_TEST_VTABLE: rt::Const<(
    rt::VTable<LogStackTracerTestJsEntrySpTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LogStackTracerTestJsEntrySpTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
