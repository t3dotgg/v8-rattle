// Copyright 2012 the V8 project authors. All rights reserved.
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
// From test/cctest/test-accessors.cc

use crate::include::v8_container::Array;
use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_external::External;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo};
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_object::{NONE, Object, SideEffectType};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_primitive::{Boolean, Integer, Name, NewStringType, String, undefined};
use crate::include::v8_script::Script;
use crate::include::v8_template::{
    ConstructorBehavior, FunctionTemplate, Intercepted, NamedPropertyHandlerConfiguration, ObjectTemplate,
    property_handler_flags,
};
use crate::include::v8_value::Value;
use crate::src::api::api::{Utils, validate_callback_info_value_property_callback_info};
use crate::src::base::logging::{check, check_eq, cmp_eq_impl_local_2, v8_fatal};
use crate::src::base::macros::{Use, use_};
use crate::src::execution::frames::StackFrameIterator;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles;
use crate::src::handles::handle_scope_implementer::HANDLE_BLOCK_SIZE;
use crate::src::objects::heap_object::is_js_global_proxy;
use crate::src::strings::string_stream::StringStream;
use crate::test_::cctest::cctest::{
    ApiTestFuzzer, CcTest, LocalContext, RegisterThreadedTest, compile_run_context, compile_run_str, expect_int32,
    v8_compile_str, v8_num, v8_str,
};
use crate::test_::cctest::heap::heap_utils::invoke_major_gc;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn handle_property_name(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
    ApiTestFuzzer::fuzz();
    Ptr::to(&mut info.get_return_value()).set_local(v8_num(9e02));
}

pub unsafe fn handle_property_plain_name(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    handle_property_name(rt::same_bytes(p0), Ptr::new(p1))
}

pub unsafe fn handle_property_2(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
    ApiTestFuzzer::fuzz();
    Ptr::to(&mut info.get_return_value()).set_local(v8_num(902.0));
}

pub unsafe fn handle_property_2_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    handle_property_2(rt::same_bytes(p0), Ptr::new(p1))
}

pub unsafe fn handle_property(info: Ptr<FunctionCallbackInfo<Value>>) {
    ApiTestFuzzer::fuzz();
    check_eq!(0, info.length(), c"0 == info.Length()");
    Ptr::to(&mut info.get_return_value()).set_local(v8_num(907.0));
}

pub unsafe fn handle_property_plain(p0: *const FunctionCallbackInfo<Value>) { handle_property(Ptr::new(p0)) }

pub unsafe fn test_property_handler() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let fun_templ = FunctionTemplate::make(
        isolate,
        None,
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
    fun_templ.instance_template().set_native_data_property(
        Local::from_local(v8_str(c"foo".p())),
        Some(handle_property_plain_name),
        None,
        Local::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    let getter_templ = FunctionTemplate::make(
        isolate,
        Some(handle_property_plain),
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
    getter_templ.set_length(0);
    fun_templ.instance_template().set_accessor_property(
        Local::from_local(v8_str(c"bar".p())),
        getter_templ,
        Local::new(),
        NONE,
    );
    fun_templ.instance_template().set_native_data_property(
        Local::from_local(v8_str(c"instance_foo".p())),
        Some(handle_property_plain_name),
        None,
        Local::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    fun_templ.set_native_data_property(
        Local::from_local(v8_str(c"object_foo".p())),
        Some(handle_property_2_plain),
        None,
        Local::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    let fun = Ptr::to(&mut fun_templ.get_function(env.local())).to_local_checked();
    check!(
        Ptr::to(&mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"Fun".p())),
            Local::from_local_function(fun)
        ))
        .from_just_move(),
        c"env->Global()->Set(env.local(), v8_str(\"Fun\"), fun).FromJust()"
    );
    // check function instance accessors
    let mut getter = v8_compile_str(c"var obj = new Fun(); obj.instance_foo;".p());
    for _ in 0..4i32 {
        check_eq!(
            900,
            Ptr::to(&mut Ptr::to(&mut getter.run(env.local())).to_local_checked().int32_value(env.local()))
                .from_just_move(),
            c"900 == getter->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
        );
    }
    let mut setter = v8_compile_str(c"obj.instance_foo = 901;".p());
    for _ in 0..4i32 {
        check_eq!(
            901,
            Ptr::to(&mut Ptr::to(&mut setter.run(env.local())).to_local_checked().int32_value(env.local()))
                .from_just_move(),
            c"901 == setter->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
        );
    }
    getter = v8_compile_str(c"obj.bar;".p());
    for _ in 0..4i32 {
        check_eq!(
            907,
            Ptr::to(&mut Ptr::to(&mut getter.run(env.local())).to_local_checked().int32_value(env.local()))
                .from_just_move(),
            c"907 == getter->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
        );
    }
    setter = v8_compile_str(c"obj.bar = 908;".p());
    for _ in 0..4i32 {
        check_eq!(
            908,
            Ptr::to(&mut Ptr::to(&mut setter.run(env.local())).to_local_checked().int32_value(env.local()))
                .from_just_move(),
            c"908 == setter->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
        );
    }
    // check function static accessors
    getter = v8_compile_str(c"Fun.object_foo;".p());
    for _ in 0..4i32 {
        check_eq!(
            902,
            Ptr::to(&mut Ptr::to(&mut getter.run(env.local())).to_local_checked().int32_value(env.local()))
                .from_just_move(),
            c"902 == getter->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
        );
    }
    setter = v8_compile_str(c"Fun.object_foo = 903;".p());
    for _ in 0..4i32 {
        check_eq!(
            903,
            Ptr::to(&mut Ptr::to(&mut setter.run(env.local())).to_local_checked().int32_value(env.local()))
                .from_just_move(),
            c"903 == setter->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
        );
    }
    // And now with null prototype.
    compile_run_context(env.local(), c"obj.__proto__ = null;".p());
    getter = v8_compile_str(c"obj.bar;".p());
    for _ in 0..4i32 {
        check_eq!(
            907,
            Ptr::to(&mut Ptr::to(&mut getter.run(env.local())).to_local_checked().int32_value(env.local()))
                .from_just_move(),
            c"907 == getter->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
        );
    }
    setter = v8_compile_str(c"obj.bar = 908;".p());
    for _ in 0..4i32 {
        check_eq!(
            908,
            Ptr::to(&mut Ptr::to(&mut setter.run(env.local())).to_local_checked().int32_value(env.local()))
                .from_just_move(),
            c"908 == setter->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
        );
    }
}

pub static REGISTER_PROPERTY_HANDLER: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_property_handler() {
    REGISTER_PROPERTY_HANDLER.p().construct(Some(test_property_handler), c"PropertyHandler".p());
}

pub static REGISTER_TEST_PROPERTY_HANDLER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_property_handler() {
    REGISTER_TEST_PROPERTY_HANDLER.p().construct(
        Some(test_property_handler),
        c"../../test/cctest/test-accessors.cc".p(),
        c"PropertyHandler".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROPERTY_HANDLER.p());
}

/// This tag value has been picked arbitrarily between 0 and
/// V8_EXTERNAL_POINTER_TAG_COUNT.
pub const INT_POINTER_TAG: u16 = 12;

pub unsafe fn get_int_value_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    get_int_value(rt::same_bytes(p0), Ptr::new(p1))
}

pub unsafe fn get_int_value(property: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
    ApiTestFuzzer::fuzz();
    let value = info
        .data_v2::<{ PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>()
        .as_external()
        .value(INT_POINTER_TAG)
        .cast::<i32>();
    Ptr::to(&mut info.get_return_value()).set_local(v8_num(*value as f64));
}

pub unsafe fn set_int_value_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
    set_int_value(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
}

pub unsafe fn set_int_value(property: Local<Name>, value: Local<Value>, info: Ptr<PropertyCallbackInfo<Boolean>>) {
    let field = info
        .data_v2::<{ PropertyCallbackInfo::<Boolean>::CALLBACK_INFO_INDEX }>()
        .as_external()
        .value(INT_POINTER_TAG)
        .cast::<i32>();
    *field.m() = Ptr::to(&mut value.int32_value(info.get_isolate().get_current_context())).from_just_move();
}

pub static BAR: rt::Global<i32> = rt::Global::zeroed();

pub static BAZ: rt::Global<i32> = rt::Global::zeroed();

pub static FOO: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn test_global_variable_access() {
    *FOO.p().m() = 0;
    *BAR.p().m() = -4;
    *BAZ.p().m() = 10;
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = FunctionTemplate::make(
        isolate,
        None,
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
    templ.instance_template().set_native_data_property(
        Local::from_local(v8_str(c"foo".p())),
        Some(get_int_value_plain),
        Some(set_int_value_plain),
        Local::from_local_external(External::make(isolate, FOO.p().cast(), INT_POINTER_TAG)),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    templ.instance_template().set_native_data_property(
        Local::from_local(v8_str(c"bar".p())),
        Some(get_int_value_plain),
        Some(set_int_value_plain),
        Local::from_local_external(External::make(isolate, BAR.p().cast(), INT_POINTER_TAG)),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    templ.instance_template().set_native_data_property(
        Local::from_local(v8_str(c"baz".p())),
        Some(get_int_value_plain),
        Some(set_int_value_plain),
        Local::from_local_external(External::make(isolate, BAZ.p().cast(), INT_POINTER_TAG)),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    rt::object!(env = LocalContext::construct(Ptr::null(), templ.instance_template(), Local::new()));
    Ptr::to(&mut v8_compile_str(c"foo = (++bar) + baz".p()).run(env.local())).to_local_checked();
    check_eq!(-3, *BAR.p(), c"-3 == bar");
    check_eq!(7, *FOO.p(), c"7 == foo");
}

pub static REGISTER_GLOBAL_VARIABLE_ACCESS: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_global_variable_access() {
    REGISTER_GLOBAL_VARIABLE_ACCESS.p().construct(Some(test_global_variable_access), c"GlobalVariableAccess".p());
}

pub static REGISTER_TEST_GLOBAL_VARIABLE_ACCESS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_global_variable_access() {
    REGISTER_TEST_GLOBAL_VARIABLE_ACCESS.p().construct(
        Some(test_global_variable_access),
        c"../../test/cctest/test-accessors.cc".p(),
        c"GlobalVariableAccess".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_GLOBAL_VARIABLE_ACCESS.p());
}

pub static X_REGISTER: rt::Global<[i32; 2]> = rt::Global::zeroed();

pub static X_RECEIVER_GLOBAL: rt::Global<Global<Object>> = rt::Global::zeroed();

pub unsafe fn start_x_receiver_global() {
    rt::at_exit!(X_RECEIVER_GLOBAL.p());
}

pub static X_HOLDER_GLOBAL: rt::Global<Global<Object>> = rt::Global::zeroed();

pub unsafe fn start_x_holder_global() {
    rt::at_exit!(X_HOLDER_GLOBAL.p());
}

pub unsafe fn x_getter_info_function_callback_info(info: Ptr<FunctionCallbackInfo<Value>>, offset: i32) {
    ApiTestFuzzer::fuzz();
    let isolate = CcTest::isolate();
    check_eq!(isolate, info.get_isolate(), c"isolate == info.GetIsolate()");
    Ptr::to(&mut info.get_return_value())
        .set_local(v8_num(*X_REGISTER.p().cast::<i32>().offset(offset as isize) as f64));
}

pub unsafe fn x_getter_info_property_callback_info(info: Ptr<PropertyCallbackInfo<Value>>, offset: i32) {
    ApiTestFuzzer::fuzz();
    let isolate = CcTest::isolate();
    check_eq!(isolate, info.get_isolate(), c"isolate == info.GetIsolate()");
    Ptr::to(&mut info.get_return_value())
        .set_local(v8_num(*X_REGISTER.p().cast::<i32>().offset(offset as isize) as f64));
}

pub unsafe fn x_getter_name(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
    let isolate = info.get_isolate();
    check!(
        Ptr::to(
            &mut X_HOLDER_GLOBAL
                .p()
                .get(isolate)
                .equals(isolate.get_current_context(), Local::from_local_object(info.holder()))
        )
        .from_just_move(),
        c"x_holder_global.Get(isolate) ->Equals(isolate->GetCurrentContext(), info.Holder()) .FromJust()"
    );
    x_getter_info_property_callback_info(info, 0);
}

pub unsafe fn x_getter_plain_name(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    x_getter_name(rt::same_bytes(p0), Ptr::new(p1))
}

pub unsafe fn x_getter(info: Ptr<FunctionCallbackInfo<Value>>) {
    let isolate = info.get_isolate();
    check!(
        Ptr::to(
            &mut X_RECEIVER_GLOBAL
                .p()
                .get(isolate)
                .equals(isolate.get_current_context(), Local::from_local_object(info.this_()))
        )
        .from_just_move(),
        c"x_receiver_global.Get(isolate) ->Equals(isolate->GetCurrentContext(), info.This()) .FromJust()"
    );
    x_getter_info_function_callback_info(info, 1);
}

pub unsafe fn x_getter_plain(p0: *const FunctionCallbackInfo<Value>) { x_getter(Ptr::new(p0)) }

pub unsafe fn get_holder(info: Ptr<PropertyCallbackInfo<Boolean>>) -> Local<Object> { info.holder() }

pub unsafe fn get_holder_value(info: Ptr<FunctionCallbackInfo<Value>>) -> Local<Object> { info.this_() }

pub unsafe fn x_setter_local_value(value: Local<Value>, info: Ptr<FunctionCallbackInfo<Value>>, offset: i32) {
    let isolate = CcTest::isolate();
    check_eq!(isolate, info.get_isolate(), c"isolate == info.GetIsolate()");
    check!(
        Ptr::to(
            &mut X_HOLDER_GLOBAL
                .p()
                .get(isolate)
                .equals(isolate.get_current_context(), Local::from_local_object(get_holder_value(info)))
        )
        .from_just_move(),
        c"x_holder_global.Get(isolate) ->Equals(isolate->GetCurrentContext(), GetHolder(info)) .FromJust()"
    );
    *X_REGISTER.p().cast::<i32>().offset(offset as isize).m() =
        Ptr::to(&mut value.int32_value(isolate.get_current_context())).from_just_move();
}

pub unsafe fn x_setter_local_boolean(value: Local<Value>, info: Ptr<PropertyCallbackInfo<Boolean>>, offset: i32) {
    let isolate = CcTest::isolate();
    check_eq!(isolate, info.get_isolate(), c"isolate == info.GetIsolate()");
    check!(
        Ptr::to(
            &mut X_HOLDER_GLOBAL
                .p()
                .get(isolate)
                .equals(isolate.get_current_context(), Local::from_local_object(get_holder(info)))
        )
        .from_just_move(),
        c"x_holder_global.Get(isolate) ->Equals(isolate->GetCurrentContext(), GetHolder(info)) .FromJust()"
    );
    *X_REGISTER.p().cast::<i32>().offset(offset as isize).m() =
        Ptr::to(&mut value.int32_value(isolate.get_current_context())).from_just_move();
}

pub unsafe fn x_setter_name(name: Local<Name>, value: Local<Value>, info: Ptr<PropertyCallbackInfo<Boolean>>) {
    x_setter_local_boolean(value, info, 0);
}

pub unsafe fn x_setter_plain_name(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
    x_setter_name(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
}

pub unsafe fn x_setter(info: Ptr<FunctionCallbackInfo<Value>>) {
    check_eq!(1, info.length(), c"1 == info.Length()");
    x_setter_local_value(info.index(0), info, 1);
    Ptr::to(&mut info.get_return_value()).set_local(v8_num(-1.0));
}

pub unsafe fn x_setter_plain(p0: *const FunctionCallbackInfo<Value>) { x_setter(Ptr::new(p0)) }

pub unsafe fn test_accessor_ic() {
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = context.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::make(isolate, Local::new());
    obj.set_native_data_property(
        Local::from_local(v8_str(c"x0".p())),
        Some(x_getter_plain_name),
        Some(x_setter_plain_name),
        Local::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    obj.set_accessor_property(
        Local::from_local(v8_str(c"x1".p())),
        FunctionTemplate::make(
            isolate,
            Some(x_getter_plain),
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        ),
        FunctionTemplate::make(
            isolate,
            Some(x_setter_plain),
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        ),
        NONE,
    );
    let x_holder = Ptr::to(&mut obj.new_instance(context.local())).to_local_checked();
    X_HOLDER_GLOBAL.p().reset_with_isolate(isolate, x_holder.p());
    check!(
        Ptr::to(&mut context.arrow().global().set(
            context.local(),
            Local::from_local(v8_str(c"holder".p())),
            Local::from_local_object(x_holder)
        ))
        .from_just_move(),
        c"context->Global() ->Set(context.local(), v8_str(\"holder\"), x_holder) .FromJust()"
    );
    let x_receiver = Object::make(isolate);
    X_RECEIVER_GLOBAL.p().reset_with_isolate(isolate, x_receiver.p());
    check!(
        Ptr::to(&mut context.arrow().global().set(
            context.local(),
            Local::from_local(v8_str(c"obj".p())),
            Local::from_local_object(x_receiver)
        ))
        .from_just_move(),
        c"context->Global() ->Set(context.local(), v8_str(\"obj\"), x_receiver) .FromJust()"
    );
    let array = Local::<Array>::cast(compile_run_str(c"obj.__proto__ = holder;var result = [];var key_0 = 'x0';var key_1 = 'x1';for (var j = 0; j < 10; j++) {  var i = 4*j;  result.push(holder.x0 = i);  result.push(obj.x0);  result.push(holder.x1 = i + 1);  result.push(obj.x1);  result.push(holder[key_0] = i + 2);  result.push(obj[key_0]);  result.push(holder[key_1] = i + 3);  result.push(obj[key_1]);}result".p()));
    check_eq!(80, array.length(), c"80u == array->Length()");
    for i in 0..80i32 {
        let entry = Ptr::to(&mut array.get(context.local(), Local::from_local_integer(Integer::make(isolate, i))))
            .to_local_checked();
        check!(
            Ptr::to(&mut Integer::make(isolate, i / 2).equals(context.local(), entry)).from_just_move(),
            c"v8::Integer::New(isolate, i / 2) ->Equals(context.local(), entry) .FromJust()"
        );
    }
    X_HOLDER_GLOBAL.p().reset();
    X_RECEIVER_GLOBAL.p().reset();
}

pub static REGISTER_ACCESSOR_IC: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_accessor_ic() {
    REGISTER_ACCESSOR_IC.p().construct(Some(test_accessor_ic), c"AccessorIC".p());
}

pub static REGISTER_TEST_ACCESSOR_IC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_accessor_ic() {
    REGISTER_TEST_ACCESSOR_IC.p().construct(
        Some(test_accessor_ic),
        c"../../test/cctest/test-accessors.cc".p(),
        c"AccessorIC".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ACCESSOR_IC.p());
}

pub unsafe fn handle_allocating_getter_1024(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
    ApiTestFuzzer::fuzz();
    for _ in 0..1024i32 {
        use_!(Use::new(Ptr::to(&mut String::new_from_utf8_literal_with_type::<4, 4>(
            info.get_isolate(),
            Ptr::new(rt::literal(b"foo\0")),
            NewStringType::Normal
        ))));
    }
    Ptr::to(&mut info.get_return_value()).set_local(String::new_from_utf8_literal_with_type::<4, 4>(
        info.get_isolate(),
        Ptr::new(rt::literal(b"foo\0")),
        NewStringType::Normal,
    ));
}

pub unsafe fn handle_allocating_getter_plain_1024(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    handle_allocating_getter_1024(rt::same_bytes(p0), Ptr::new(p1))
}

pub unsafe fn handle_allocating_getter_1(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
    ApiTestFuzzer::fuzz();
    {
        use_!(Use::new(Ptr::to(&mut String::new_from_utf8_literal_with_type::<4, 4>(
            info.get_isolate(),
            Ptr::new(rt::literal(b"foo\0")),
            NewStringType::Normal
        ))));
    }
    Ptr::to(&mut info.get_return_value()).set_local(String::new_from_utf8_literal_with_type::<4, 4>(
        info.get_isolate(),
        Ptr::new(rt::literal(b"foo\0")),
        NewStringType::Normal,
    ));
}

pub unsafe fn handle_allocating_getter_plain_1(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    handle_allocating_getter_1(rt::same_bytes(p0), Ptr::new(p1))
}

pub unsafe fn test_handle_scope_pop() {
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = context.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::make(isolate, Local::new());
    obj.set_native_data_property(
        Local::from_local(v8_str(c"one".p())),
        Some(handle_allocating_getter_plain_1),
        None,
        Local::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    obj.set_native_data_property(
        Local::from_local(v8_str(c"many".p())),
        Some(handle_allocating_getter_plain_1024),
        None,
        Local::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    let inst = Ptr::to(&mut obj.new_instance(context.local())).to_local_checked();
    check!(
        Ptr::to(&mut context.arrow().global().set(
            context.local(),
            Local::from_local(v8_str(c"obj".p())),
            Local::from_local_object(inst)
        ))
        .from_just_move(),
        c"context->Global()->Set(context.local(), v8_str(\"obj\"), inst).FromJust()"
    );
    let count_before = handles::HandleScope::number_of_handles(isolate.cast());
    {
        let _inner_scope = rt::scoped(HandleScope::new(isolate));
        compile_run_str(c"for (var i = 0; i < 1000; i++) {  obj.one;  obj.many;}".p());
    }
    let count_after = handles::HandleScope::number_of_handles(isolate.cast());
    check_eq!(count_before, count_after, c"count_before == count_after");
}

pub static REGISTER_HANDLE_SCOPE_POP: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_handle_scope_pop() {
    REGISTER_HANDLE_SCOPE_POP.p().construct(Some(test_handle_scope_pop), c"HandleScopePop".p());
}

pub static REGISTER_TEST_HANDLE_SCOPE_POP: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_handle_scope_pop() {
    REGISTER_TEST_HANDLE_SCOPE_POP.p().construct(
        Some(test_handle_scope_pop),
        c"../../test/cctest/test-accessors.cc".p(),
        c"HandleScopePop".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HANDLE_SCOPE_POP.p());
}

pub unsafe fn check_accessor_args_correct(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
    validate_callback_info_value_property_callback_info(info);
    check!(info.get_isolate() == CcTest::isolate(), c"info.GetIsolate() == CcTest::isolate()");
    check!(Ptr::to(&mut info.data_v2::<{ PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>().as_value().equals(info.get_isolate().get_current_context(), Local::from_local(v8_str(c"data".p())))).from_just_move(), c"info.DataV2() .As<v8::Value>() ->Equals(info.GetIsolate()->GetCurrentContext(), v8_str(\"data\")) .FromJust()");
    ApiTestFuzzer::fuzz();
    check!(info.get_isolate() == CcTest::isolate(), c"info.GetIsolate() == CcTest::isolate()");
    check!(Ptr::to(&mut info.data_v2::<{ PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>().as_value().equals(info.get_isolate().get_current_context(), Local::from_local(v8_str(c"data".p())))).from_just_move(), c"info.DataV2() .As<v8::Value>() ->Equals(info.GetIsolate()->GetCurrentContext(), v8_str(\"data\")) .FromJust()");
    check!(info.get_isolate() == CcTest::isolate(), c"info.GetIsolate() == CcTest::isolate()");
    invoke_major_gc(CcTest::heap());
    check!(Ptr::to(&mut info.data_v2::<{ PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>().as_value().equals(info.get_isolate().get_current_context(), Local::from_local(v8_str(c"data".p())))).from_just_move(), c"info.DataV2() .As<v8::Value>() ->Equals(info.GetIsolate()->GetCurrentContext(), v8_str(\"data\")) .FromJust()");
    Ptr::to(&mut info.get_return_value()).set_i32(17);
}

pub unsafe fn check_accessor_args_correct_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    check_accessor_args_correct(rt::same_bytes(p0), Ptr::new(p1))
}

pub unsafe fn test_direct_call() {
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = context.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::make(isolate, Local::new());
    obj.set_native_data_property(
        Local::from_local(v8_str(c"xxx".p())),
        Some(check_accessor_args_correct_plain),
        None,
        Local::from_local(v8_str(c"data".p())),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    let inst = Ptr::to(&mut obj.new_instance(context.local())).to_local_checked();
    check!(
        Ptr::to(&mut context.arrow().global().set(
            context.local(),
            Local::from_local(v8_str(c"obj".p())),
            Local::from_local_object(inst)
        ))
        .from_just_move(),
        c"context->Global()->Set(context.local(), v8_str(\"obj\"), inst).FromJust()"
    );
    let scr = Ptr::to(&mut Script::compile(context.local(), v8_str(c"obj.xxx".p()), Ptr::null())).to_local_checked();
    for _ in 0..10i32 {
        let result = Ptr::to(&mut scr.run(context.local())).to_local_checked();
        check!(!result.base.is_empty(), c"!result.IsEmpty()");
        check_eq!(
            17,
            Ptr::to(&mut result.int32_value(context.local())).from_just_move(),
            c"17 == result->Int32Value(context.local()).FromJust()"
        );
    }
}

pub static REGISTER_DIRECT_CALL: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_direct_call() {
    REGISTER_DIRECT_CALL.p().construct(Some(test_direct_call), c"DirectCall".p());
}

pub static REGISTER_TEST_DIRECT_CALL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_direct_call() {
    REGISTER_TEST_DIRECT_CALL.p().construct(
        Some(test_direct_call),
        c"../../test/cctest/test-accessors.cc".p(),
        c"DirectCall".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DIRECT_CALL.p());
}

pub unsafe fn empty_getter(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
    check_accessor_args_correct(name, info);
    ApiTestFuzzer::fuzz();
    check_accessor_args_correct(name, info);
    Ptr::to(&mut info.get_return_value()).set_local(Local::<Value>::new());
}

pub unsafe fn empty_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    empty_getter(rt::same_bytes(p0), Ptr::new(p1))
}

pub unsafe fn test_empty_result() {
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = context.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::make(isolate, Local::new());
    obj.set_native_data_property(
        Local::from_local(v8_str(c"xxx".p())),
        Some(empty_getter_plain),
        None,
        Local::from_local(v8_str(c"data".p())),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    let inst = Ptr::to(&mut obj.new_instance(context.local())).to_local_checked();
    check!(
        Ptr::to(&mut context.arrow().global().set(
            context.local(),
            Local::from_local(v8_str(c"obj".p())),
            Local::from_local_object(inst)
        ))
        .from_just_move(),
        c"context->Global()->Set(context.local(), v8_str(\"obj\"), inst).FromJust()"
    );
    let scr = Ptr::to(&mut Script::compile(context.local(), v8_str(c"obj.xxx".p()), Ptr::null())).to_local_checked();
    for _ in 0..10i32 {
        let result = Ptr::to(&mut scr.run(context.local())).to_local_checked();
        check!(result.eq(Ptr::to(&mut undefined(isolate))), c"result == v8::Undefined(isolate)");
    }
}

pub static REGISTER_EMPTY_RESULT: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_empty_result() {
    REGISTER_EMPTY_RESULT.p().construct(Some(test_empty_result), c"EmptyResult".p());
}

pub static REGISTER_TEST_EMPTY_RESULT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_empty_result() {
    REGISTER_TEST_EMPTY_RESULT.p().construct(
        Some(test_empty_result),
        c"../../test/cctest/test-accessors.cc".p(),
        c"EmptyResult".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EMPTY_RESULT.p());
}

pub unsafe fn test_no_reuse_regress() {
    // Check that the IC generated for the one test doesn't get reused
    // for the other.
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    {
        let obj = ObjectTemplate::make(isolate, Local::new());
        obj.set_native_data_property(
            Local::from_local(v8_str(c"xxx".p())),
            Some(empty_getter_plain),
            None,
            Local::from_local(v8_str(c"data".p())),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let inst = Ptr::to(&mut obj.new_instance(context.local())).to_local_checked();
        check!(
            Ptr::to(&mut context.arrow().global().set(
                context.local(),
                Local::from_local(v8_str(c"obj".p())),
                Local::from_local_object(inst)
            ))
            .from_just_move(),
            c"context->Global() ->Set(context.local(), v8_str(\"obj\"), inst) .FromJust()"
        );
        let scr =
            Ptr::to(&mut Script::compile(context.local(), v8_str(c"obj.xxx".p()), Ptr::null())).to_local_checked();
        for _ in 0..2i32 {
            let result = Ptr::to(&mut scr.run(context.local())).to_local_checked();
            check!(result.eq(Ptr::to(&mut undefined(isolate))), c"result == v8::Undefined(isolate)");
        }
    }
    let obj = ObjectTemplate::make(isolate, Local::new());
    obj.set_native_data_property(
        Local::from_local(v8_str(c"xxx".p())),
        Some(check_accessor_args_correct_plain),
        None,
        Local::from_local(v8_str(c"data".p())),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let inst = Ptr::to(&mut obj.new_instance(context.local())).to_local_checked();
    check!(
        Ptr::to(&mut context.arrow().global().set(
            context.local(),
            Local::from_local(v8_str(c"obj".p())),
            Local::from_local_object(inst)
        ))
        .from_just_move(),
        c"context->Global() ->Set(context.local(), v8_str(\"obj\"), inst) .FromJust()"
    );
    let scr = Ptr::to(&mut Script::compile(context.local(), v8_str(c"obj.xxx".p()), Ptr::null())).to_local_checked();
    for _ in 0..10i32 {
        let result = Ptr::to(&mut scr.run(context.local())).to_local_checked();
        check!(!result.base.is_empty(), c"!result.IsEmpty()");
        check_eq!(
            17,
            Ptr::to(&mut result.int32_value(context.local())).from_just_move(),
            c"17 == result->Int32Value(context.local()).FromJust()"
        );
    }
}

pub static REGISTER_NO_REUSE_REGRESS: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_no_reuse_regress() {
    REGISTER_NO_REUSE_REGRESS.p().construct(Some(test_no_reuse_regress), c"NoReuseRegress".p());
}

pub static REGISTER_TEST_NO_REUSE_REGRESS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_no_reuse_regress() {
    REGISTER_TEST_NO_REUSE_REGRESS.p().construct(
        Some(test_no_reuse_regress),
        c"../../test/cctest/test-accessors.cc".p(),
        c"NoReuseRegress".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NO_REUSE_REGRESS.p());
}

pub unsafe fn throwing_get_accessor(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
    ApiTestFuzzer::fuzz();
    info.get_isolate().throw_exception(Local::from_local(v8_str(c"g".p())));
}

pub unsafe fn throwing_get_accessor_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    throwing_get_accessor(rt::same_bytes(p0), Ptr::new(p1))
}

pub unsafe fn throwing_set_accessor(name: Local<Name>, value: Local<Value>, info: Ptr<PropertyCallbackInfo<Boolean>>) {
    info.get_isolate().throw_exception(value);
}

pub unsafe fn throwing_set_accessor_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
    throwing_set_accessor(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
}

pub unsafe fn test_regress1054726() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::make(isolate, Local::new());
    obj.set_native_data_property(
        Local::from_local(v8_str(c"x".p())),
        Some(throwing_get_accessor_plain),
        Some(throwing_set_accessor_plain),
        Local::<Data>::from_local_value(Local::new()),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    check!(Ptr::to(&mut env.arrow().global().set(env.local(), Local::from_local(v8_str(c"obj".p())), Local::from_local_object(Ptr::to(&mut obj.new_instance(env.local())).to_local_checked()))).from_just_move(), c"env->Global() ->Set(env.local(), v8_str(\"obj\"), obj->NewInstance(env.local()).ToLocalChecked()) .FromJust()");
    // Use the throwing property setter/getter in a loop to force
    // the accessor ICs to be initialized.
    let mut result = Ptr::to(
        &mut Ptr::to(&mut Script::compile(
            env.local(),
            v8_str(
                c"var result = '';for (var i = 0; i < 5; i++) {  try { obj.x; } catch (e) { result += e; }}; result"
                    .p(),
            ),
            Ptr::null(),
        ))
        .to_local_checked()
        .run(env.local()),
    )
    .to_local_checked();
    check!(
        Ptr::to(&mut v8_str(c"ggggg".p()).equals(env.local(), result)).from_just_move(),
        c"v8_str(\"ggggg\")->Equals(env.local(), result).FromJust()"
    );
    result = Ptr::to(&mut Ptr::to(&mut Script::compile(env.local(), v8_str(c"var result = '';for (var i = 0; i < 5; i++) {  try { obj.x = i; } catch (e) { result += e; }}; result".p()), Ptr::null())).to_local_checked().run(env.local())).to_local_checked();
    check!(
        Ptr::to(&mut v8_str(c"01234".p()).equals(env.local(), result)).from_just_move(),
        c"v8_str(\"01234\")->Equals(env.local(), result).FromJust()"
    );
}

pub static REGISTER_REGRESS1054726: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_regress1054726() {
    REGISTER_REGRESS1054726.p().construct(Some(test_regress1054726), c"Regress1054726".p());
}

pub static REGISTER_TEST_REGRESS1054726: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_regress1054726() {
    REGISTER_TEST_REGRESS1054726.p().construct(
        Some(test_regress1054726),
        c"../../test/cctest/test-accessors.cc".p(),
        c"Regress1054726".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_REGRESS1054726.p());
}

pub unsafe fn alloc_getter(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
    ApiTestFuzzer::fuzz();
    Ptr::to(&mut info.get_return_value()).set_local(Array::make(info.get_isolate(), 1000));
}

pub unsafe fn alloc_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    alloc_getter(rt::same_bytes(p0), Ptr::new(p1))
}

pub unsafe fn test_gc() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::make(isolate, Local::new());
    obj.set_native_data_property(
        Local::from_local(v8_str(c"xxx".p())),
        Some(alloc_getter_plain),
        None,
        Local::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    check!(Ptr::to(&mut env.arrow().global().set(env.local(), Local::from_local(v8_str(c"obj".p())), Local::from_local_object(Ptr::to(&mut obj.new_instance(env.local())).to_local_checked()))).from_just_move(), c"env->Global() ->Set(env.local(), v8_str(\"obj\"), obj->NewInstance(env.local()).ToLocalChecked()) .FromJust()");
    Ptr::to(&mut Ptr::to(&mut Script::compile(env.local(), v8_str(c"var last = [];for (var i = 0; i < 2048; i++) {  var result = obj.xxx;  result[0] = last;  last = result;}".p()), Ptr::null())).to_local_checked().run(env.local())).to_local_checked();
}

pub static REGISTER_GC: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_gc() { REGISTER_GC.p().construct(Some(test_gc), c"Gc".p()); }

pub static REGISTER_TEST_GC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_gc() {
    REGISTER_TEST_GC.p().construct(
        Some(test_gc),
        c"../../test/cctest/test-accessors.cc".p(),
        c"Gc".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_GC.p());
}

pub unsafe fn stack_check(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
    let isolate = info.get_isolate().cast::<Isolate>();
    rt::local!(iter = StackFrameIterator::construct(isolate));
    let mut i: i32 = 0;
    while !iter.done() {
        let frame = iter.frame();
        if i == 0 {
            // The topmost frame could be either EXIT frame in case the callback
            // was called from IC miss or API_NAMED_ACCESSOR_EXIT in case the callback
            // was called via CallApiGetter builtin.
            check!(
                frame.is_exit() || frame.is_api_named_accessor_exit(),
                c"frame->is_exit() || frame->is_api_named_accessor_exit()"
            );
        }
        let code = frame.lookup_code();
        check!(code.contains(isolate, frame.pc()), c"code->contains(isolate, frame->pc())");
        iter.advance();
        i = i.wrapping_add(1);
    }
}

pub unsafe fn stack_check_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    stack_check(rt::same_bytes(p0), Ptr::new(p1))
}

pub unsafe fn test_stack_iteration() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::make(isolate, Local::new());
    StringStream::clear_mentioned_object_cache(isolate.cast());
    obj.set_native_data_property(
        Local::from_local(v8_str(c"xxx".p())),
        Some(stack_check_plain),
        None,
        Local::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    check!(Ptr::to(&mut env.arrow().global().set(env.local(), Local::from_local(v8_str(c"obj".p())), Local::from_local_object(Ptr::to(&mut obj.new_instance(env.local())).to_local_checked()))).from_just_move(), c"env->Global() ->Set(env.local(), v8_str(\"obj\"), obj->NewInstance(env.local()).ToLocalChecked()) .FromJust()");
    Ptr::to(
        &mut Ptr::to(&mut Script::compile(
            env.local(),
            v8_str(c"function foo() {  return obj.xxx;}for (var i = 0; i < 100; i++) {  foo();}".p()),
            Ptr::null(),
        ))
        .to_local_checked()
        .run(env.local()),
    )
    .to_local_checked();
}

pub static REGISTER_STACK_ITERATION: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_stack_iteration() {
    REGISTER_STACK_ITERATION.p().construct(Some(test_stack_iteration), c"StackIteration".p());
}

pub static REGISTER_TEST_STACK_ITERATION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_stack_iteration() {
    REGISTER_TEST_STACK_ITERATION.p().construct(
        Some(test_stack_iteration),
        c"../../test/cctest/test-accessors.cc".p(),
        c"StackIteration".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_STACK_ITERATION.p());
}

pub unsafe fn allocate_handles(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
    for _ in 0..HANDLE_BLOCK_SIZE + 1 {
        Local::make(info.get_isolate(), Local::<Value>::from_local_name(name));
    }
    Ptr::to(&mut info.get_return_value()).set_local(Integer::make(info.get_isolate(), 100));
}

pub unsafe fn allocate_handles_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    allocate_handles(rt::same_bytes(p0), Ptr::new(p1))
}

pub unsafe fn test_handle_scope_segment() {
    // Check that we can return values past popping of handle scope
    // segments.
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::make(isolate, Local::new());
    obj.set_native_data_property(
        Local::from_local(v8_str(c"xxx".p())),
        Some(allocate_handles_plain),
        None,
        Local::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    check!(Ptr::to(&mut env.arrow().global().set(env.local(), Local::from_local(v8_str(c"obj".p())), Local::from_local_object(Ptr::to(&mut obj.new_instance(env.local())).to_local_checked()))).from_just_move(), c"env->Global() ->Set(env.local(), v8_str(\"obj\"), obj->NewInstance(env.local()).ToLocalChecked()) .FromJust()");
    let result = Ptr::to(
        &mut Ptr::to(&mut Script::compile(
            env.local(),
            v8_str(c"var result;for (var i = 0; i < 4; i++)  result = obj.xxx;result;".p()),
            Ptr::null(),
        ))
        .to_local_checked()
        .run(env.local()),
    )
    .to_local_checked();
    check_eq!(
        100,
        Ptr::to(&mut result.int32_value(env.local())).from_just_move(),
        c"100 == result->Int32Value(env.local()).FromJust()"
    );
}

pub static REGISTER_HANDLE_SCOPE_SEGMENT: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_handle_scope_segment() {
    REGISTER_HANDLE_SCOPE_SEGMENT.p().construct(Some(test_handle_scope_segment), c"HandleScopeSegment".p());
}

pub static REGISTER_TEST_HANDLE_SCOPE_SEGMENT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_handle_scope_segment() {
    REGISTER_TEST_HANDLE_SCOPE_SEGMENT.p().construct(
        Some(test_handle_scope_segment),
        c"../../test/cctest/test-accessors.cc".p(),
        c"HandleScopeSegment".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HANDLE_SCOPE_SEGMENT.p());
}

pub unsafe fn json_stringify_enumerator(info: Ptr<PropertyCallbackInfo<Array>>) {
    let array = Array::make(info.get_isolate(), 1);
    check!(
        Ptr::to(&mut array.set_u32(
            info.get_isolate().get_current_context(),
            0,
            Local::from_local(v8_str(c"regress".p()))
        ))
        .from_just_move(),
        c"array->Set(info.GetIsolate()->GetCurrentContext(), 0, v8_str(\"regress\")) .FromJust()"
    );
    Ptr::to(&mut info.get_return_value()).set_local(array);
}

pub unsafe fn json_stringify_enumerator_plain(p0: *const PropertyCallbackInfo<Array>) {
    json_stringify_enumerator(Ptr::new(p0))
}

pub unsafe fn json_stringify_getter(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    Ptr::to(&mut info.get_return_value()).set_local(v8_str(c"crbug-161028".p()));
    Intercepted::Yes
}

pub unsafe fn json_stringify_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    json_stringify_getter(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn test_json_stringify_named_interceptor_object() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::make(isolate, Local::new());
    obj.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(json_stringify_getter_plain),
        None,
        None,
        None,
        Some(json_stringify_enumerator_plain),
        Local::new(),
        property_handler_flags::NONE,
    )));
    check!(Ptr::to(&mut env.arrow().global().set(env.local(), Local::from_local(v8_str(c"obj".p())), Local::from_local_object(Ptr::to(&mut obj.new_instance(env.local())).to_local_checked()))).from_just_move(), c"env->Global() ->Set(env.local(), v8_str(\"obj\"), obj->NewInstance(env.local()).ToLocalChecked()) .FromJust()");
    let expected = v8_str(c"{\"regress\":\"crbug-161028\"}".p());
    check!(
        Ptr::to(&mut compile_run_str(c"JSON.stringify(obj)".p()).equals(env.local(), Local::from_local(expected)))
            .from_just_move(),
        c"CompileRun(\"JSON.stringify(obj)\") ->Equals(env.local(), expected) .FromJust()"
    );
}

pub static REGISTER_JSON_STRINGIFY_NAMED_INTERCEPTOR_OBJECT: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_json_stringify_named_interceptor_object() {
    REGISTER_JSON_STRINGIFY_NAMED_INTERCEPTOR_OBJECT
        .p()
        .construct(Some(test_json_stringify_named_interceptor_object), c"JSONStringifyNamedInterceptorObject".p());
}

pub static REGISTER_TEST_JSON_STRINGIFY_NAMED_INTERCEPTOR_OBJECT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_json_stringify_named_interceptor_object() {
    REGISTER_TEST_JSON_STRINGIFY_NAMED_INTERCEPTOR_OBJECT.p().construct(
        Some(test_json_stringify_named_interceptor_object),
        c"../../test/cctest/test-accessors.cc".p(),
        c"JSONStringifyNamedInterceptorObject".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_JSON_STRINGIFY_NAMED_INTERCEPTOR_OBJECT.p());
}

pub static EXPECTED_CURRENT_CONTEXT_GLOBAL: rt::Global<Global<Context>> = rt::Global::zeroed();

pub unsafe fn start_expected_current_context_global() {
    rt::at_exit!(EXPECTED_CURRENT_CONTEXT_GLOBAL.p());
}

pub unsafe fn check_contexts(info: Ptr<FunctionCallbackInfo<Value>>) {
    ApiTestFuzzer::fuzz();
    let isolate = info.get_isolate();
    let _cmp = cmp_eq_impl_local_2(
        Ptr::to(&mut EXPECTED_CURRENT_CONTEXT_GLOBAL.p().get(isolate)),
        Ptr::to(&mut isolate.get_current_context()),
    );
    rt::check!(_cmp, v8_fatal, c"expected_current_context_global.Get(isolate) == isolate->GetCurrentContext()");
}

pub unsafe fn check_contexts_plain(p0: *const FunctionCallbackInfo<Value>) { check_contexts(Ptr::new(p0)) }

pub unsafe fn test_accessor_property_cross_context() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let fun = Ptr::to(&mut Function::make(
        env.local(),
        Some(check_contexts_plain),
        Local::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
    ))
    .to_local_checked();
    rt::object!(switch_context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    check!(
        Ptr::to(&mut switch_context.arrow().global().set(
            switch_context.local(),
            Local::from_local(v8_str(c"fun".p())),
            Local::from_local_function(fun)
        ))
        .from_just_move(),
        c"switch_context->Global() ->Set(switch_context.local(), v8_str(\"fun\"), fun) .FromJust()"
    );
    rt::object!(try_catch = TryCatch::construct(isolate));
    EXPECTED_CURRENT_CONTEXT_GLOBAL.p().reset_with_isolate(isolate, Ptr::to(&mut env.local()));
    compile_run_str(c"var o = Object.create(null, { n: { get:fun } });for (var i = 0; i < 10; i++) o.n;".p());
    check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
    EXPECTED_CURRENT_CONTEXT_GLOBAL.p().reset();
}

pub static REGISTER_ACCESSOR_PROPERTY_CROSS_CONTEXT: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_accessor_property_cross_context() {
    REGISTER_ACCESSOR_PROPERTY_CROSS_CONTEXT
        .p()
        .construct(Some(test_accessor_property_cross_context), c"AccessorPropertyCrossContext".p());
}

pub static REGISTER_TEST_ACCESSOR_PROPERTY_CROSS_CONTEXT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_accessor_property_cross_context() {
    REGISTER_TEST_ACCESSOR_PROPERTY_CROSS_CONTEXT.p().construct(
        Some(test_accessor_property_cross_context),
        c"../../test/cctest/test-accessors.cc".p(),
        c"AccessorPropertyCrossContext".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ACCESSOR_PROPERTY_CROSS_CONTEXT.p());
}

pub unsafe fn test_global_object_accessor() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    compile_run_str(c"var set_value = 1;Object.defineProperty(this.__proto__, 'x', {    get : function() { return this; },    set : function() { set_value = this; }});function getter() { return x; }function setter() { x = 1; }".p());
    let check_getter = v8_compile_str(c"getter()".p());
    let check_setter = v8_compile_str(c"setter(); set_value".p());
    // Ensure that LoadGlobalICs in getter and StoreGlobalICs setter get
    // JSGlobalProxy as a receiver regardless of the current IC state and
    // the order in which ICs are executed.
    for _ in 0..10i32 {
        check!(
            is_js_global_proxy(
                Utils::open_direct_handle_data(
                    Ptr::to(&mut check_getter.run(env.local())).to_local_checked().deref().cast()
                )
                .deref_object()
            ),
            c"IsJSGlobalProxy(*v8::Utils::OpenDirectHandle( *check_getter->Run(env.local()).ToLocalChecked()))"
        );
    }
    for _ in 0..10i32 {
        check!(
            is_js_global_proxy(
                Utils::open_direct_handle_data(
                    Ptr::to(&mut check_setter.run(env.local())).to_local_checked().deref().cast()
                )
                .deref_object()
            ),
            c"IsJSGlobalProxy(*v8::Utils::OpenDirectHandle( *check_setter->Run(env.local()).ToLocalChecked()))"
        );
    }
    for _ in 0..10i32 {
        check!(
            is_js_global_proxy(
                Utils::open_direct_handle_data(
                    Ptr::to(&mut check_getter.run(env.local())).to_local_checked().deref().cast()
                )
                .deref_object()
            ),
            c"IsJSGlobalProxy(*v8::Utils::OpenDirectHandle( *check_getter->Run(env.local()).ToLocalChecked()))"
        );
        check!(
            is_js_global_proxy(
                Utils::open_direct_handle_data(
                    Ptr::to(&mut check_setter.run(env.local())).to_local_checked().deref().cast()
                )
                .deref_object()
            ),
            c"IsJSGlobalProxy(*v8::Utils::OpenDirectHandle( *check_setter->Run(env.local()).ToLocalChecked()))"
        );
    }
}

pub static REGISTER_GLOBAL_OBJECT_ACCESSOR: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_global_object_accessor() {
    REGISTER_GLOBAL_OBJECT_ACCESSOR.p().construct(Some(test_global_object_accessor), c"GlobalObjectAccessor".p());
}

pub static REGISTER_TEST_GLOBAL_OBJECT_ACCESSOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_global_object_accessor() {
    REGISTER_TEST_GLOBAL_OBJECT_ACCESSOR.p().construct(
        Some(test_global_object_accessor),
        c"../../test/cctest/test-accessors.cc".p(),
        c"GlobalObjectAccessor".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_GLOBAL_OBJECT_ACCESSOR.p());
}

pub unsafe fn empty_generic_getter(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    // The request is not intercepted so don't call ApiTestFuzzer::fuzz() here.
    Intercepted::No
}

pub unsafe fn empty_generic_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    empty_generic_getter(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn one_property(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
    ApiTestFuzzer::fuzz();
    Ptr::to(&mut info.get_return_value()).set_local(v8_num(1.0));
}

pub unsafe fn one_property_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    one_property(rt::same_bytes(p0), Ptr::new(p1))
}

pub unsafe fn test_regress433458() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::make(isolate, Local::new());
    obj.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(empty_generic_getter_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    obj.set_native_data_property(
        Local::from_local(v8_str(c"prop".p())),
        Some(one_property_plain),
        None,
        Local::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    check!(Ptr::to(&mut env.arrow().global().set(env.local(), Local::from_local(v8_str(c"obj".p())), Local::from_local_object(Ptr::to(&mut obj.new_instance(env.local())).to_local_checked()))).from_just_move(), c"env->Global() ->Set(env.local(), v8_str(\"obj\"), obj->NewInstance(env.local()).ToLocalChecked()) .FromJust()");
    compile_run_str(c"Object.defineProperty(obj, 'prop', { writable: false });Object.defineProperty(obj, 'prop', { writable: true });".p());
}

pub static REGISTER_REGRESS433458: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_regress433458() {
    REGISTER_REGRESS433458.p().construct(Some(test_regress433458), c"Regress433458".p());
}

pub static REGISTER_TEST_REGRESS433458: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_regress433458() {
    REGISTER_TEST_REGRESS433458.p().construct(
        Some(test_regress433458),
        c"../../test/cctest/test-accessors.cc".p(),
        c"Regress433458".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_REGRESS433458.p());
}

pub static SECURITY_CHECK_VALUE: rt::Global<bool> = rt::Global::new(false);

pub unsafe fn security_test_callback(
    accessing_context: Local<Context>,
    accessed_object: Local<Object>,
    data: Local<Value>,
) -> bool {
    *SECURITY_CHECK_VALUE.p()
}

pub unsafe fn security_test_callback_plain(p0: usize, p1: usize, p2: usize) -> bool {
    security_test_callback(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe fn test_prototype_getter_access_check() {
    V8_FLAGS.allow_natives_syntax.set(true);
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let fun_templ = FunctionTemplate::make(
        isolate,
        None,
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
    let getter_templ = FunctionTemplate::make(
        isolate,
        Some(handle_property_plain),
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
    getter_templ.set_accept_any_receiver(false);
    fun_templ.instance_template().set_accessor_property(
        Local::from_local(v8_str(c"foo".p())),
        getter_templ,
        Local::new(),
        NONE,
    );
    let obj_templ = ObjectTemplate::make(isolate, Local::new());
    obj_templ.set_access_check_callback(Some(security_test_callback_plain), Local::new());
    check!(Ptr::to(&mut env.arrow().global().set(env.local(), Local::from_local(v8_str(c"Fun".p())), Local::from_local_function(Ptr::to(&mut fun_templ.get_function(env.local())).to_local_checked()))).from_just_move(), c"env->Global() ->Set(env.local(), v8_str(\"Fun\"), fun_templ->GetFunction(env.local()).ToLocalChecked()) .FromJust()");
    check!(Ptr::to(&mut env.arrow().global().set(env.local(), Local::from_local(v8_str(c"obj".p())), Local::from_local_object(Ptr::to(&mut obj_templ.new_instance(env.local())).to_local_checked()))).from_just_move(), c"env->Global() ->Set(env.local(), v8_str(\"obj\"), obj_templ->NewInstance(env.local()).ToLocalChecked()) .FromJust()");
    check!(Ptr::to(&mut env.arrow().global().set(env.local(), Local::from_local(v8_str(c"obj2".p())), Local::from_local_object(Ptr::to(&mut obj_templ.new_instance(env.local())).to_local_checked()))).from_just_move(), c"env->Global() ->Set(env.local(), v8_str(\"obj2\"), obj_templ->NewInstance(env.local()).ToLocalChecked()) .FromJust()");
    *SECURITY_CHECK_VALUE.p().m() = true;
    compile_run_str(c"var proto = new Fun();".p());
    compile_run_str(c"obj.__proto__ = proto;".p());
    expect_int32(c"proto.foo".p(), 907);
    // Test direct.
    *SECURITY_CHECK_VALUE.p().m() = true;
    expect_int32(c"obj.foo".p(), 907);
    *SECURITY_CHECK_VALUE.p().m() = false;
    {
        rt::object!(try_catch = TryCatch::construct(isolate));
        compile_run_str(c"obj.foo".p());
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
    }
    // Test through call.
    *SECURITY_CHECK_VALUE.p().m() = true;
    expect_int32(c"proto.__lookupGetter__('foo').call(obj)".p(), 907);
    *SECURITY_CHECK_VALUE.p().m() = false;
    {
        rt::object!(try_catch = TryCatch::construct(isolate));
        compile_run_str(c"proto.__lookupGetter__('foo').call(obj)".p());
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
    }
    // Test ics.
    compile_run_str(c"function f() {   var x;  for (var i = 0; i < 4; i++) {    x = obj.foo;  }  return x;};%PrepareFunctionForOptimization(f);".p());
    *SECURITY_CHECK_VALUE.p().m() = true;
    expect_int32(c"f()".p(), 907);
    *SECURITY_CHECK_VALUE.p().m() = false;
    {
        rt::object!(try_catch = TryCatch::construct(isolate));
        compile_run_str(c"f();".p());
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
    }
    // Test TurboFan.
    compile_run_str(c"%OptimizeFunctionOnNextCall(f);".p());
    *SECURITY_CHECK_VALUE.p().m() = true;
    expect_int32(c"f()".p(), 907);
    *SECURITY_CHECK_VALUE.p().m() = false;
    rt::object!(try_catch = TryCatch::construct(isolate));
    compile_run_str(c"f();".p());
    check!(try_catch.has_caught(), c"try_catch.HasCaught()");
}

pub static REGISTER_TEST_PROTOTYPE_GETTER_ACCESS_CHECK: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_prototype_getter_access_check() {
    REGISTER_TEST_PROTOTYPE_GETTER_ACCESS_CHECK.p().construct(
        Some(test_prototype_getter_access_check),
        c"../../test/cctest/test-accessors.cc".p(),
        c"PrototypeGetterAccessCheck".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROTOTYPE_GETTER_ACCESS_CHECK.p());
}

pub unsafe fn test_object_set_lazy_data_property() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = Object::make(isolate);
    check!(
        Ptr::to(&mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"obj".p())),
            Local::from_local_object(obj)
        ))
        .from_just_move(),
        c"env->Global()->Set(env.local(), v8_str(\"obj\"), obj).FromJust()"
    );
    // Despite getting the property multiple times, the getter should only be
    // called once and data property reads should continue to produce the same
    // value.
    *GETTER_CALL_COUNT.p().m() = 0;
    let mut result = obj.set_lazy_data_property(
        env.local(),
        Local::from_local(v8_str(c"foo".p())),
        Some(move |name: usize, info: *const PropertyCallbackInfo<Value>| {
            rt::same_bytes::<_, Local<Name>>(name);
            let info = Ptr::new(info);
            *GETTER_CALL_COUNT.p().m() = (*GETTER_CALL_COUNT.p()).wrapping_add(1);
            Ptr::to(&mut info.get_return_value()).set_i32(*GETTER_CALL_COUNT.p());
        }),
        Local::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    check!(result.from_just(), c"result.FromJust()");
    check_eq!(0, *GETTER_CALL_COUNT.p(), c"0 == getter_call_count");
    for _ in 0..2i32 {
        expect_int32(c"obj.foo".p(), 1);
        check_eq!(1, *GETTER_CALL_COUNT.p(), c"1 == getter_call_count");
    }
    // Setting should overwrite the data property.
    result = obj.set_lazy_data_property(
        env.local(),
        Local::from_local(v8_str(c"bar".p())),
        Some(|name: usize, info: *const PropertyCallbackInfo<Value>| {
            rt::same_bytes::<_, Local<Name>>(name);
            check!(false, c"false");
        }),
        Local::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    check!(result.from_just(), c"result.FromJust()");
    expect_int32(c"obj.bar = -1; obj.bar;".p(), -1);
}

pub static REGISTER_TEST_OBJECT_SET_LAZY_DATA_PROPERTY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_object_set_lazy_data_property() {
    REGISTER_TEST_OBJECT_SET_LAZY_DATA_PROPERTY.p().construct(
        Some(test_object_set_lazy_data_property),
        c"../../test/cctest/test-accessors.cc".p(),
        c"ObjectSetLazyDataProperty".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OBJECT_SET_LAZY_DATA_PROPERTY.p());
}

/// Despite getting the property multiple times, the getter should only be
/// called once and data property reads should continue to produce the same
/// value.
pub static GETTER_CALL_COUNT: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn test_global_object_set_lazy_data_property() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = env.arrow().global();
    check!(
        Ptr::to(&mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"obj".p())),
            Local::from_local_object(obj)
        ))
        .from_just_move(),
        c"env->Global()->Set(env.local(), v8_str(\"obj\"), obj).FromJust()"
    );
    // Despite getting the property multiple times, the getter should only be
    // called once and data property reads should continue to produce the same
    // value.
    *TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY_GETTER_CALL_COUNT.p().m() = 0;
    let mut result = obj.set_lazy_data_property(
        env.local(),
        Local::from_local(v8_str(c"foo".p())),
        Some(move |name: usize, info: *const PropertyCallbackInfo<Value>| {
            rt::same_bytes::<_, Local<Name>>(name);
            let info = Ptr::new(info);
            *TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY_GETTER_CALL_COUNT.p().m() =
                (*TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY_GETTER_CALL_COUNT.p()).wrapping_add(1);
            Ptr::to(&mut info.get_return_value())
                .set_i32(*TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY_GETTER_CALL_COUNT.p());
        }),
        Local::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    check!(result.from_just(), c"result.FromJust()");
    check_eq!(0, *TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY_GETTER_CALL_COUNT.p(), c"0 == getter_call_count");
    for _ in 0..2i32 {
        expect_int32(c"obj.foo".p(), 1);
        check_eq!(1, *TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY_GETTER_CALL_COUNT.p(), c"1 == getter_call_count");
    }
    // Try with contextful access.
    *TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY_GETTER_CALL_COUNT.p().m() = 0;
    result = obj.set_lazy_data_property(
        env.local(),
        Local::from_local(v8_str(c"foo2".p())),
        Some(move |name: usize, info: *const PropertyCallbackInfo<Value>| {
            rt::same_bytes::<_, Local<Name>>(name);
            let info = Ptr::new(info);
            *TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY_GETTER_CALL_COUNT.p().m() =
                (*TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY_GETTER_CALL_COUNT.p()).wrapping_add(1);
            Ptr::to(&mut info.get_return_value())
                .set_i32(*TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY_GETTER_CALL_COUNT.p());
        }),
        Local::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    check!(result.from_just(), c"result.FromJust()");
    check_eq!(0, *TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY_GETTER_CALL_COUNT.p(), c"0 == getter_call_count");
    for _ in 0..2i32 {
        expect_int32(c"var foo2; foo2".p(), 1);
        check_eq!(1, *TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY_GETTER_CALL_COUNT.p(), c"1 == getter_call_count");
    }
    // Setting should overwrite the data property.
    result = obj.set_lazy_data_property(
        env.local(),
        Local::from_local(v8_str(c"bar".p())),
        Some(|name: usize, info: *const PropertyCallbackInfo<Value>| {
            rt::same_bytes::<_, Local<Name>>(name);
            check!(false, c"false");
        }),
        Local::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    check!(result.from_just(), c"result.FromJust()");
    expect_int32(c"obj.bar = -1; obj.bar;".p(), -1);
    // Try with contextful access.
    result = obj.set_lazy_data_property(
        env.local(),
        Local::from_local(v8_str(c"bar2".p())),
        Some(|name: usize, info: *const PropertyCallbackInfo<Value>| {
            rt::same_bytes::<_, Local<Name>>(name);
            check!(false, c"false");
        }),
        Local::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    check!(result.from_just(), c"result.FromJust()");
    expect_int32(c"var bar2; bar2 = -11; bar2;".p(), -11);
}

pub static REGISTER_TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_global_object_set_lazy_data_property() {
    REGISTER_TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY.p().construct(
        Some(test_global_object_set_lazy_data_property),
        c"../../test/cctest/test-accessors.cc".p(),
        c"GlobalObjectSetLazyDataProperty".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY.p());
}

/// Despite getting the property multiple times, the getter should only be
/// called once and data property reads should continue to produce the same
/// value.
pub static TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY_GETTER_CALL_COUNT: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn test_object_set_lazy_data_property_for_index_with_env(env: Ptr<LocalContext>, obj: Local<Object>) {
    check!(
        Ptr::to(&mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"obj".p())),
            Local::from_local_object(obj)
        ))
        .from_just_move(),
        c"env->Global()->Set(env.local(), v8_str(\"obj\"), obj).FromJust()"
    );
    *TEST_OBJECT_SET_LAZY_DATA_PROPERTY_FOR_INDEX_GETTER_CALL_COUNT.p().m() = 0;
    let result = obj.set_lazy_data_property(
        env.local(),
        Local::from_local(v8_str(c"1".p())),
        Some(move |name: usize, info: *const PropertyCallbackInfo<Value>| {
            rt::same_bytes::<_, Local<Name>>(name);
            let info = Ptr::new(info);
            *TEST_OBJECT_SET_LAZY_DATA_PROPERTY_FOR_INDEX_GETTER_CALL_COUNT.p().m() =
                (*TEST_OBJECT_SET_LAZY_DATA_PROPERTY_FOR_INDEX_GETTER_CALL_COUNT.p()).wrapping_add(1);
            Ptr::to(&mut info.get_return_value())
                .set_i32(*TEST_OBJECT_SET_LAZY_DATA_PROPERTY_FOR_INDEX_GETTER_CALL_COUNT.p());
        }),
        Local::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    check!(result.from_just(), c"result.FromJust()");
    check_eq!(0, *TEST_OBJECT_SET_LAZY_DATA_PROPERTY_FOR_INDEX_GETTER_CALL_COUNT.p(), c"0 == getter_call_count");
    for _ in 0..2i32 {
        expect_int32(c"obj[1]".p(), 1);
        check_eq!(1, *TEST_OBJECT_SET_LAZY_DATA_PROPERTY_FOR_INDEX_GETTER_CALL_COUNT.p(), c"1 == getter_call_count");
    }
}

pub static TEST_OBJECT_SET_LAZY_DATA_PROPERTY_FOR_INDEX_GETTER_CALL_COUNT: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn test_object_set_lazy_data_property_for_index() {
    // Regression test for http://crbug.com/1136800.
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = Object::make(isolate);
    test_object_set_lazy_data_property_for_index_with_env(env, obj);
}

pub static REGISTER_TEST_OBJECT_SET_LAZY_DATA_PROPERTY_FOR_INDEX: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_object_set_lazy_data_property_for_index() {
    REGISTER_TEST_OBJECT_SET_LAZY_DATA_PROPERTY_FOR_INDEX.p().construct(
        Some(test_object_set_lazy_data_property_for_index),
        c"../../test/cctest/test-accessors.cc".p(),
        c"ObjectSetLazyDataPropertyForIndex".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OBJECT_SET_LAZY_DATA_PROPERTY_FOR_INDEX.p());
}

pub unsafe fn test_global_object_set_lazy_data_property_for_index() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    test_object_set_lazy_data_property_for_index_with_env(env, env.arrow().global());
}

pub static REGISTER_TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY_FOR_INDEX: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_global_object_set_lazy_data_property_for_index() {
    REGISTER_TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY_FOR_INDEX.p().construct(
        Some(test_global_object_set_lazy_data_property_for_index),
        c"../../test/cctest/test-accessors.cc".p(),
        c"GlobalObjectSetLazyDataPropertyForIndex".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY_FOR_INDEX.p());
}

pub unsafe fn test_object_template_set_lazy_property_survives_ic() {
    V8_FLAGS.allow_natives_syntax.set(true);
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = isolate.get_current_context();
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_lazy_data_property(
        Local::from_local(v8_str(c"foo".p())),
        Some(move |name: usize, info: *const PropertyCallbackInfo<Value>| {
            rt::same_bytes::<_, Local<Name>>(name);
            let info = Ptr::new(info);
            *TEST_OBJECT_TEMPLATE_SET_LAZY_PROPERTY_SURVIVES_IC_GETTER_CALL_COUNT.p().m() =
                (*TEST_OBJECT_TEMPLATE_SET_LAZY_PROPERTY_SURVIVES_IC_GETTER_CALL_COUNT.p()).wrapping_add(1);
            Ptr::to(&mut info.get_return_value())
                .set_i32(*TEST_OBJECT_TEMPLATE_SET_LAZY_PROPERTY_SURVIVES_IC_GETTER_CALL_COUNT.p());
        }),
        Local::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    let f = compile_run_str(c"function f(obj) {  obj.foo;  obj.foo;};%PrepareFunctionForOptimization(f);f".p())
        .as_function();
    let mut obj = Local::<Value>::from_local_object(Ptr::to(&mut templ.new_instance(context)).to_local_checked());
    Ptr::to(&mut f.call(context, Local::from_local_object(context.global()), 1, obj.p())).to_local_checked();
    check_eq!(*TEST_OBJECT_TEMPLATE_SET_LAZY_PROPERTY_SURVIVES_IC_GETTER_CALL_COUNT.p(), 1, c"getter_call_count == 1");
    obj = Local::<Value>::from_local_object(Ptr::to(&mut templ.new_instance(context)).to_local_checked());
    Ptr::to(&mut f.call(context, Local::from_local_object(context.global()), 1, obj.p())).to_local_checked();
    check_eq!(*TEST_OBJECT_TEMPLATE_SET_LAZY_PROPERTY_SURVIVES_IC_GETTER_CALL_COUNT.p(), 2, c"getter_call_count == 2");
}

pub static REGISTER_TEST_OBJECT_TEMPLATE_SET_LAZY_PROPERTY_SURVIVES_IC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_object_template_set_lazy_property_survives_ic() {
    REGISTER_TEST_OBJECT_TEMPLATE_SET_LAZY_PROPERTY_SURVIVES_IC.p().construct(
        Some(test_object_template_set_lazy_property_survives_ic),
        c"../../test/cctest/test-accessors.cc".p(),
        c"ObjectTemplateSetLazyPropertySurvivesIC".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OBJECT_TEMPLATE_SET_LAZY_PROPERTY_SURVIVES_IC.p());
}

pub static TEST_OBJECT_TEMPLATE_SET_LAZY_PROPERTY_SURVIVES_IC_GETTER_CALL_COUNT: rt::Global<i32> = rt::Global::new(0);
