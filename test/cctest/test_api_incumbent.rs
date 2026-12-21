// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-api-incumbent.cc

use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_external::External;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, LocalVector, MaybeLocal};
use crate::include::v8_object::SideEffectType;
use crate::include::v8_primitive::undefined;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ConstructorBehavior;
use crate::include::v8_value::Value;
use crate::lib::array::array;
use crate::lib::optional::OptionalBackupIncumbentScope;
use crate::lib::span::span;
use crate::src::api::api::validate_callback_info_value;
use crate::src::base::logging::{check, check_lt, cmp_eq_impl_local_2, v8_fatal};
use crate::src::base::strings::snprintf;
use crate::src::flags::flags::V8_FLAGS;
use crate::test_::cctest::cctest::{ApiTestFuzzer, CcTest, RegisterThreadedTest, compile_run_str, v8_str};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn empty_handler(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    ApiTestFuzzer::fuzz();
}

pub unsafe fn empty_handler_plain(p0: *const FunctionCallbackInfo<Value>) { empty_handler(Ptr::new(p0)) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncumbentTestExpectations {
    pub incumbent_context: Local<Context>,
    pub function_context: Local<Context>,
    pub call_count: i32,
}

impl IncumbentTestExpectations {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { incumbent_context: Local::new(), function_context: Local::new(), call_count: 0 }
    }
}

/// This tag value has been picked arbitrarily between 0 and
/// V8_EXTERNAL_POINTER_TAG_COUNT.
pub const INCUMBENT_TEST_EXPECTATIONS_TAG: u16 = 13;

/// This callback checks that the incumbent context equals to the expected one
/// and returns the function's context ID (i.e. "globalThis.id").
pub unsafe fn function_with_incumbent_check(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    ApiTestFuzzer::fuzz();
    let expected =
        info.data_v2().as_external().value(INCUMBENT_TEST_EXPECTATIONS_TAG).cast::<IncumbentTestExpectations>();
    expected.m().call_count = expected.call_count.wrapping_add(1);
    let isolate = info.get_isolate();
    let context = isolate.get_current_context();
    let _cmp = cmp_eq_impl_local_2(expected.function_context.p(), context.p());
    rt::check!(_cmp, v8_fatal, c"expected->function_context == context");
    let _cmp = cmp_eq_impl_local_2(expected.incumbent_context.p(), Ptr::to(&mut isolate.get_incumbent_context()));
    rt::check!(_cmp, v8_fatal, c"expected->incumbent_context == isolate->GetIncumbentContext()");
    if info.is_construct_call() {
        let instance = Ptr::to(&mut Function::make(
            context,
            Some(empty_handler_plain),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
        ))
        .to_local_checked()
        .new_instance_with_argc(context, 0, Ptr::null());
        Ptr::to(&mut info.get_return_value()).set_local(instance.to_local_checked());
    } else {
        let value =
            Ptr::to(&mut context.global().get(context, Local::from_local(v8_str(c"id".p())))).to_local_checked();
        Ptr::to(&mut info.get_return_value()).set_local(value);
    }
}

pub unsafe fn function_with_incumbent_check_plain(p0: *const FunctionCallbackInfo<Value>) {
    function_with_incumbent_check(Ptr::new(p0))
}

/// Creates test contexts in the folloing way:
/// 1) Each context can access other contexts,
/// 2) Each context is equipped with various user-level function that call
///    other functions provided as an argument,
/// 3) The helper functions in i-th context are optimized to i-th level:
///    Ignition, Sparkplug, Maglev, TurboFan.
/// 4) Each callee function is supposed to be monomorphic in each testing
///    scenario so that the optimizing compiler could inling the callee.
/// 5) Each context gets an Api function "f" which checks current context
///    and incumbent context against expected ones. The function can be called
///    as a constructor.
/// 6) The tests should setup a call chain in such a way that function "f" is
///    called from each context, thus we can test that get_incumbent_context
///    works correctly for each compiler.
pub unsafe fn setup_cross_context_test(
    ret: Ptr<LocalVector<Context>>,
    isolate: Ptr<Isolate>,
    expected: Ptr<IncumbentTestExpectations>,
) {
    let n: i32 = 4; // Ignition, Sparkplug, Maglev, TurboFan.
    V8_FLAGS.allow_natives_syntax.set(true);
    V8_FLAGS.baseline_batch_compilation.set(false);
    *ret.m() = LocalVector::new(isolate);
    let _contexts = rt::guard(ret);
    let token = v8_str(c"<security token>".p());
    for i in 0..n {
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        ret.push_back(context);
        // Allow cross-domain access.
        context.set_security_token(Local::from_local(token));
        // Set 'id' property on the Object.prototype in each realm.
        rt::object!(context_scope = ContextScope::construct(context));
        rt::local!(src, array<i8, 30>);
        snprintf(span::from_array_mut(src), c"Object.prototype.id = %d".p(), rt::va!(i));
        compile_run_str(src.data_mut());
    }
    let expected_incumbent_context_ptr = External::make(isolate, expected.cast(), INCUMBENT_TEST_EXPECTATIONS_TAG);
    // Create cross-realm references in every realm's global object and
    // a constructor function that also checks the incumbent context.
    for i in 0..n {
        let context = *ret.index(i as usize);
        rt::object!(context_scope = ContextScope::construct(context));
        // Add "realmX" properties referencing contextX->global.
        for j in 0..n {
            let another_context = *ret.index(j as usize);
            rt::local!(name, array<i8, 30>);
            snprintf(span::from_array_mut(name), c"realm%d".p(), rt::va!(j));
            check!(
                Ptr::to(&mut context.global().set(
                    context,
                    Local::from_local(v8_str(name.data_mut())),
                    Local::from_local_object(another_context.global())
                ))
                .from_just_move(),
                c"context->Global() ->Set(context, v8_str(name.data()), another_context->Global()) .FromJust()"
            );
            // Check that 'id' property matches the realm index.
            rt::local!(src, array<i8, 30>);
            snprintf(span::from_array_mut(src), c"realm%d.id".p(), rt::va!(j));
            let value = compile_run_str(src.data_mut());
            let _cmp = j as isize == value.as_integer().value();
            rt::check!(_cmp, v8_fatal, c"j == value.As<Integer>()->Value()");
        }
        // Create some helper functions so we can chain calls:
        //   call2(call1, call0, f)
        //   call2(call1, construct0, f)
        //   ...
        // and tier them up to the i-th level.
        compile_run_str(c"\n        // This funcs set is used for collecting the names of the helper\n        // functions defined below. We have to query the property names\n        // in a separate script because otherwise the function definitions\n        // would be hoisted above and it wouldn't be possible to compute the\n        // diff of properties set before and after the functions are defined.\n        var funcs = Object.getOwnPropertyNames(globalThis);\n    ".p());
        compile_run_str(c"\n        function call_spread(g, ...args) { return g(...args); }\n        function call_via_apply(g, args_array) {\n          return g.apply(undefined, args_array);\n        }\n        function call_via_reflect(g, args_array) {\n          return Reflect.apply(g, undefined, args_array);\n        }\n        function construct_spread(g, ...args) { return new g(...args); }\n        function construct_via_reflect(g, args_array) {\n          return Reflect.construct(g, args_array);\n        }\n\n        function call0(g) { return g(); }\n        function call0_via_call(g, self) { return g.call(self); }\n\n        function construct0(g) { return new g(); }\n\n        function call1(f, arg) { return f(arg); }\n        function call1_via_call(g, self, arg) { return g.call(self, arg); }\n\n        function call2(f, arg1, arg2) { return f(arg1, arg2); }\n        function call2_via_call(g, self, arg1, arg2) {\n          return g.call(self, arg1, arg2);\n        }\n\n        // Get only names of the functions added above.\n        funcs = (Object.getOwnPropertyNames(globalThis).filter(\n          (name) => { return !funcs.includes(name); }\n        ));\n        if (funcs.length == 0) {\n          // Sanity check that the script is not broken.\n          %SystemBreak();\n        }\n        // Convert names to functions.\n        funcs = funcs.map((name) => globalThis[name]);\n\n        // Compile them according to current context's level ('id' value).\n        if (id > 0) {\n          console.log(\"=== #\"+id);\n          if (id == 1 && %IsSparkplugEnabled()) {\n            funcs.forEach((f) => {\n              %CompileBaseline(f);\n            });\n          } else if (id == 2 && %IsMaglevEnabled()) {\n            funcs.forEach((f) => {\n              %PrepareFunctionForOptimization(f);\n              %OptimizeMaglevOnNextCall(f);\n            });\n          } else if (id == 3 && %IsTurbofanEnabled()) {\n            funcs.forEach((f) => {\n              %PrepareFunctionForOptimization(f);\n              %OptimizeFunctionOnNextCall(f);\n            });\n          }\n        }\n    ".p());
        let func = Ptr::to(&mut Function::make(
            context,
            Some(function_with_incumbent_check_plain),
            Local::from_local_external(expected_incumbent_context_ptr),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
        ))
        .to_local_checked();
        rt::local!(name, array<i8, 30>);
        snprintf(span::from_array_mut(name), c"realm%d.f".p(), rt::va!(i));
        func.set_name(v8_str(name.data_mut()));
        check!(
            Ptr::to(&mut context.global().set(
                context,
                Local::from_local(v8_str(c"f".p())),
                Local::from_local_function(func)
            ))
            .from_just_move(),
            c"context->Global()->Set(context, v8_str(\"f\"), func).FromJust()"
        );
    }
    core::mem::forget(_contexts);
}

pub unsafe fn run(source: Ptr<i8>) {
    check!(!compile_run_str(source).base.is_empty(), c"!CompileRun(source).IsEmpty()");
}

pub unsafe fn incumbent_context_test_api(with_api_incumbent: bool) {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut expected = IncumbentTestExpectations::new();
    rt::object!(LocalVector<Context>, contexts = setup_cross_context_test(isolate, expected.p()));
    let n = contexts.size() as i32;
    // Check calls and construct calls using various sequences of context to
    // context switches.
    for i in 0..n {
        let context = *contexts.index(i as usize);
        rt::object!(context_scope = ContextScope::construct(context));
        let context0 = *contexts.index(0);
        let mut context2 = *contexts.index(2);
        rt::scoped!(OptionalBackupIncumbentScope, incumbent_scope = OptionalBackupIncumbentScope::new());
        if with_api_incumbent {
            // context -> set incumbent (context2) -> context0.
            incumbent_scope.emplace_with_arg_2::<Ptr<Local<Context>>, Local<Context>>(context2.p());
            expected.incumbent_context = context2;
            expected.function_context = context0;
        } else {
            // context -> context0.
            expected.incumbent_context = context;
            expected.function_context = context0;
        }
        // realm0.f()
        let realm0_f = Ptr::to(&mut context0.global().get(context, Local::from_local(v8_str(c"f".p()))))
            .to_local_checked()
            .as_function();
        Ptr::to(&mut realm0_f.call(context, Local::from_local_primitive(undefined(isolate)), 0, Ptr::null()))
            .to_local_checked();
        // new realm0.f()
        Ptr::to(&mut realm0_f.new_instance(context)).to_local_checked();
    }
    check_lt!(0, expected.call_count, c"0 < expected.call_count");
}

pub unsafe fn test_incumbent_context_test_api() { incumbent_context_test_api(false); }

pub static REGISTER_INCUMBENT_CONTEXT_TEST_API: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_incumbent_context_test_api() {
    REGISTER_INCUMBENT_CONTEXT_TEST_API
        .p()
        .construct(Some(test_incumbent_context_test_api), c"IncumbentContextTest_Api".p());
}

pub static REGISTER_TEST_INCUMBENT_CONTEXT_TEST_API: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_incumbent_context_test_api() {
    REGISTER_TEST_INCUMBENT_CONTEXT_TEST_API.p().construct(
        Some(test_incumbent_context_test_api),
        c"../../test/cctest/test-api-incumbent.cc".p(),
        c"IncumbentContextTest_Api".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INCUMBENT_CONTEXT_TEST_API.p());
}

pub unsafe fn test_incumbent_context_test_api_with_incumbent() { incumbent_context_test_api(true); }

pub static REGISTER_INCUMBENT_CONTEXT_TEST_API_WITH_INCUMBENT: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_incumbent_context_test_api_with_incumbent() {
    REGISTER_INCUMBENT_CONTEXT_TEST_API_WITH_INCUMBENT
        .p()
        .construct(Some(test_incumbent_context_test_api_with_incumbent), c"IncumbentContextTest_ApiWithIncumbent".p());
}

pub static REGISTER_TEST_INCUMBENT_CONTEXT_TEST_API_WITH_INCUMBENT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_incumbent_context_test_api_with_incumbent() {
    REGISTER_TEST_INCUMBENT_CONTEXT_TEST_API_WITH_INCUMBENT.p().construct(
        Some(test_incumbent_context_test_api_with_incumbent),
        c"../../test/cctest/test-api-incumbent.cc".p(),
        c"IncumbentContextTest_ApiWithIncumbent".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INCUMBENT_CONTEXT_TEST_API_WITH_INCUMBENT.p());
}

pub unsafe fn test_incumbent_context_test_basic1() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut expected = IncumbentTestExpectations::new();
    rt::object!(LocalVector<Context>, contexts = setup_cross_context_test(isolate, expected.p()));
    let n = contexts.size() as i32;
    // Check calls and construct calls using various sequences of context to
    // context switches.
    for i in 0..n {
        let context = *contexts.index(i as usize);
        rt::object!(context_scope = ContextScope::construct(context));
        // context -> context0.
        expected.incumbent_context = context;
        expected.function_context = *contexts.index(0);
        run(c"realm0.f()".p());
        run(c"realm0.f.call(realm0)".p());
        run(c"realm0.f.apply(realm0)".p());
        run(c"Reflect.apply(realm0.f, undefined, [])".p());
        run(c"call_spread(realm0.f)".p());
        run(c"new realm0.f()".p());
    }
    check_lt!(0, expected.call_count, c"0 < expected.call_count");
}

pub static REGISTER_INCUMBENT_CONTEXT_TEST_BASIC1: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_incumbent_context_test_basic1() {
    REGISTER_INCUMBENT_CONTEXT_TEST_BASIC1
        .p()
        .construct(Some(test_incumbent_context_test_basic1), c"IncumbentContextTest_Basic1".p());
}

pub static REGISTER_TEST_INCUMBENT_CONTEXT_TEST_BASIC1: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_incumbent_context_test_basic1() {
    REGISTER_TEST_INCUMBENT_CONTEXT_TEST_BASIC1.p().construct(
        Some(test_incumbent_context_test_basic1),
        c"../../test/cctest/test-api-incumbent.cc".p(),
        c"IncumbentContextTest_Basic1".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INCUMBENT_CONTEXT_TEST_BASIC1.p());
}

pub unsafe fn test_incumbent_context_test_basic2() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut expected = IncumbentTestExpectations::new();
    rt::object!(LocalVector<Context>, contexts = setup_cross_context_test(isolate, expected.p()));
    let n = contexts.size() as i32;
    // Check calls and construct calls using various sequences of context to
    // context switches.
    for i in 0..n {
        let context = *contexts.index(i as usize);
        rt::object!(context_scope = ContextScope::construct(context));
        // context -> context -> context0.
        expected.incumbent_context = context;
        expected.function_context = *contexts.index(0);
        run(c"call0(realm0.f)".p());
        run(c"call0_via_call(realm0.f, realm0)".p());
        run(c"call_via_apply(realm0.f, [realm0])".p());
        run(c"call_via_reflect(realm0.f, [realm0])".p());
        run(c"call_spread(realm0.f, /* args */ 1, 2, 3)".p());
        run(c"construct0(realm0.f)".p());
        run(c"Reflect.construct(realm0.f, [])".p());
        run(c"construct_spread(realm0.f, /* args */ 1, 2, 3)".p());
    }
    check_lt!(0, expected.call_count, c"0 < expected.call_count");
}

pub static REGISTER_INCUMBENT_CONTEXT_TEST_BASIC2: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_incumbent_context_test_basic2() {
    REGISTER_INCUMBENT_CONTEXT_TEST_BASIC2
        .p()
        .construct(Some(test_incumbent_context_test_basic2), c"IncumbentContextTest_Basic2".p());
}

pub static REGISTER_TEST_INCUMBENT_CONTEXT_TEST_BASIC2: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_incumbent_context_test_basic2() {
    REGISTER_TEST_INCUMBENT_CONTEXT_TEST_BASIC2.p().construct(
        Some(test_incumbent_context_test_basic2),
        c"../../test/cctest/test-api-incumbent.cc".p(),
        c"IncumbentContextTest_Basic2".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INCUMBENT_CONTEXT_TEST_BASIC2.p());
}

pub unsafe fn test_incumbent_context_test_with_builtins3() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut expected = IncumbentTestExpectations::new();
    rt::object!(LocalVector<Context>, contexts = setup_cross_context_test(isolate, expected.p()));
    let n = contexts.size() as i32;
    // Check calls and construct calls using various sequences of context to
    // context switches.
    for i in 0..n {
        let context = *contexts.index(i as usize);
        rt::object!(context_scope = ContextScope::construct(context));
        // context -> context2 -> context1 -> context.
        expected.incumbent_context = *contexts.index(1);
        expected.function_context = context;
        run(c"realm2.call1(realm1.call0, f)".p());
        run(c"realm2.call1_via_call(realm1.call0, realm1, f)".p());
        run(c"realm2.call_via_apply(realm1.call0, [f])".p());
        run(c"realm2.call_via_reflect(realm1.call0, [f])".p());
        run(c"realm2.call_spread(realm1.call_spread, f, 1, 2, 3)".p());
        run(c"realm2.call1(realm1.construct0, f)".p());
        run(c"realm2.call_spread(realm1.construct_via_reflect, f, [1, 2, 3])".p());
        run(c"realm2.call_spread(realm1.construct_spread, f, 1, 2, 3)".p());
    }
    check_lt!(0, expected.call_count, c"0 < expected.call_count");
}

pub static REGISTER_INCUMBENT_CONTEXT_TEST_WITH_BUILTINS3: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_incumbent_context_test_with_builtins3() {
    REGISTER_INCUMBENT_CONTEXT_TEST_WITH_BUILTINS3
        .p()
        .construct(Some(test_incumbent_context_test_with_builtins3), c"IncumbentContextTest_WithBuiltins3".p());
}

pub static REGISTER_TEST_INCUMBENT_CONTEXT_TEST_WITH_BUILTINS3: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_incumbent_context_test_with_builtins3() {
    REGISTER_TEST_INCUMBENT_CONTEXT_TEST_WITH_BUILTINS3.p().construct(
        Some(test_incumbent_context_test_with_builtins3),
        c"../../test/cctest/test-api-incumbent.cc".p(),
        c"IncumbentContextTest_WithBuiltins3".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INCUMBENT_CONTEXT_TEST_WITH_BUILTINS3.p());
}

pub unsafe fn test_incumbent_context_test_with_builtins4() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut expected = IncumbentTestExpectations::new();
    rt::object!(LocalVector<Context>, contexts = setup_cross_context_test(isolate, expected.p()));
    let n = contexts.size() as i32;
    // Check calls and construct calls using various sequences of context to
    // context switches.
    for i in 0..n {
        let context = *contexts.index(i as usize);
        rt::object!(context_scope = ContextScope::construct(context));
        // context -> context0 -> context -> context1.
        expected.incumbent_context = context;
        expected.function_context = *contexts.index(1);
        run(c"realm0.call1(call0, realm1.f)".p());
        run(c"realm0.call1_via_call(call0, undefined, realm1.f)".p());
        run(c"realm0.call_via_apply(call0, [realm1.f])".p());
        run(c"realm0.call_via_reflect(call0, [realm1.f])".p());
        run(c"realm0.call_spread(call_spread, realm1.f, 1, 2, 3)".p());
        run(c"realm0.call1(construct0, realm1.f)".p());
        run(c"realm0.call_spread(construct_via_reflect, realm1.f, [1, 2])".p());
        run(c"realm0.call_spread(construct_spread, realm1.f, 1, 2)".p());
    }
    check_lt!(0, expected.call_count, c"0 < expected.call_count");
}

pub static REGISTER_INCUMBENT_CONTEXT_TEST_WITH_BUILTINS4: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_incumbent_context_test_with_builtins4() {
    REGISTER_INCUMBENT_CONTEXT_TEST_WITH_BUILTINS4
        .p()
        .construct(Some(test_incumbent_context_test_with_builtins4), c"IncumbentContextTest_WithBuiltins4".p());
}

pub static REGISTER_TEST_INCUMBENT_CONTEXT_TEST_WITH_BUILTINS4: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_incumbent_context_test_with_builtins4() {
    REGISTER_TEST_INCUMBENT_CONTEXT_TEST_WITH_BUILTINS4.p().construct(
        Some(test_incumbent_context_test_with_builtins4),
        c"../../test/cctest/test-api-incumbent.cc".p(),
        c"IncumbentContextTest_WithBuiltins4".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INCUMBENT_CONTEXT_TEST_WITH_BUILTINS4.p());
}
