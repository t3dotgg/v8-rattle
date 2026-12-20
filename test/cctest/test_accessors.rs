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
use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_external::External;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{
    FunctionCallbackInfo, GetIsolate, GetReturnValue, PropertyCallbackInfo, ReturnValue,
};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_object::{NONE, Object, SideEffectType};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{Boolean, Integer, Name, NewStringType, Number, Primitive, String, undefined};
use crate::include::v8_script::Script;
use crate::include::v8_template::{
    ConstructorBehavior, FunctionTemplate, Intercepted, NamedPropertyHandlerConfiguration, ObjectTemplate, Signature,
    Template, property_handler_flags,
};
use crate::include::v8_value::Value;
use crate::src::api::api::{Utils, validate_callback_info_value_property_callback_info};
use crate::src::base::logging::{check, check_eq, check_eq_2, cmp_eq_impl_local, cmp_eq_impl_ptr_ptr, v8_fatal};
use crate::src::base::macros::{Use, use_2};
use crate::src::execution::isolate;
use crate::src::execution::frames::{StackFrame, StackFrameIterator, StackFrameIteratorBase};
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::handles::handles;
use crate::src::handles::handle_scope_implementer::HANDLE_BLOCK_SIZE;
use crate::src::objects::code::Code;
use crate::src::objects::heap_object::is_js_global_proxy;
use crate::src::strings::string_stream::StringStream;
use crate::test_::cctest::cctest::{
    ApiTestFuzzer, CcTest, LocalContext, RegisterThreadedTest, compile_run_context, compile_run_str, expect_int32,
    v8_compile_str, v8_num, v8_str,
};
use crate::test_::cctest::heap::heap_utils::invoke_major_gc;

pub unsafe fn handle_property_name(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
    ApiTestFuzzer::fuzz();
    ReturnValue::<Value>::set_local::<Number>(&mut PropertyCallbackInfo::<Value>::get_return_value(info), v8_num(9e02));
}

pub unsafe fn handle_property_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    handle_property_name(rt::same_bytes(p0), p1)
}

pub unsafe fn handle_property_2(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
    ApiTestFuzzer::fuzz();
    ReturnValue::<Value>::set_local::<Number>(
        &mut PropertyCallbackInfo::<Value>::get_return_value(info),
        v8_num(902.0),
    );
}

pub unsafe fn handle_property_2_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    handle_property_2(rt::same_bytes(p0), p1)
}

pub unsafe fn handle_property(info: *const FunctionCallbackInfo<Value>) {
    ApiTestFuzzer::fuzz();
    check_eq!(0, FunctionCallbackInfo::<Value>::length(info), c"0 == info.Length()");
    ReturnValue::<Value>::set_local::<Number>(
        &mut FunctionCallbackInfo::<Value>::get_return_value(info),
        v8_num(907.0),
    );
}

pub unsafe fn test_property_handler() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let fun_templ = FunctionTemplate::make(
        isolate,
        None,
        Local::<Data>::new(),
        Local::<Signature>::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    Template::set_native_data_property(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const fun_templ,
        ))) as *mut Template,
        Local::<Name>::from_local(v8_str(c"foo".as_ptr())),
        Some(handle_property_plain),
        None,
        Local::<Data>::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    let getter_templ = FunctionTemplate::make(
        isolate,
        Some(handle_property),
        Local::<Data>::new(),
        Local::<Signature>::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    FunctionTemplate::set_length(Local::<FunctionTemplate>::arrow(&raw const getter_templ), 0);
    Template::set_accessor_property(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const fun_templ,
        ))) as *mut Template,
        Local::<Name>::from_local(v8_str(c"bar".as_ptr())),
        getter_templ,
        Local::<FunctionTemplate>::new(),
        NONE,
    );
    Template::set_native_data_property(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const fun_templ,
        ))) as *mut Template,
        Local::<Name>::from_local(v8_str(c"instance_foo".as_ptr())),
        Some(handle_property_plain),
        None,
        Local::<Data>::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    Template::set_native_data_property(
        Local::<FunctionTemplate>::arrow(&raw const fun_templ) as *mut Template,
        Local::<Name>::from_local(v8_str(c"object_foo".as_ptr())),
        Some(handle_property_2_plain),
        None,
        Local::<Data>::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    let fun = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
        Local::<FunctionTemplate>::arrow(&raw const fun_templ),
        LocalContext::local(env),
    ));
    check!(
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"Fun".as_ptr())),
            Local::<Value>::from_local_function(fun)
        )),
        c"env->Global()->Set(env.local(), v8_str(\"Fun\"), fun).FromJust()"
    );
    // check function instance accessors
    let mut getter = v8_compile_str(c"var obj = new Fun(); obj.instance_foo;".as_ptr());
    for _ in 0..4i32 {
        check_eq!(
            900,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(
                Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                    Local::<Script>::arrow(&raw const getter),
                    LocalContext::local(env)
                ))),
                LocalContext::local(env)
            )),
            c"900 == getter->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
        );
    }
    let mut setter = v8_compile_str(c"obj.instance_foo = 901;".as_ptr());
    for _ in 0..4i32 {
        check_eq!(
            901,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(
                Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                    Local::<Script>::arrow(&raw const setter),
                    LocalContext::local(env)
                ))),
                LocalContext::local(env)
            )),
            c"901 == setter->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
        );
    }
    getter = v8_compile_str(c"obj.bar;".as_ptr());
    for _ in 0..4i32 {
        check_eq!(
            907,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(
                Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                    Local::<Script>::arrow(&raw const getter),
                    LocalContext::local(env)
                ))),
                LocalContext::local(env)
            )),
            c"907 == getter->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
        );
    }
    setter = v8_compile_str(c"obj.bar = 908;".as_ptr());
    for _ in 0..4i32 {
        check_eq!(
            908,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(
                Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                    Local::<Script>::arrow(&raw const setter),
                    LocalContext::local(env)
                ))),
                LocalContext::local(env)
            )),
            c"908 == setter->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
        );
    }
    // check function static accessors
    getter = v8_compile_str(c"Fun.object_foo;".as_ptr());
    for _ in 0..4i32 {
        check_eq!(
            902,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(
                Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                    Local::<Script>::arrow(&raw const getter),
                    LocalContext::local(env)
                ))),
                LocalContext::local(env)
            )),
            c"902 == getter->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
        );
    }
    setter = v8_compile_str(c"Fun.object_foo = 903;".as_ptr());
    for _ in 0..4i32 {
        check_eq!(
            903,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(
                Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                    Local::<Script>::arrow(&raw const setter),
                    LocalContext::local(env)
                ))),
                LocalContext::local(env)
            )),
            c"903 == setter->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
        );
    }
    // And now with null prototype.
    compile_run_context(LocalContext::local(env), c"obj.__proto__ = null;".as_ptr());
    getter = v8_compile_str(c"obj.bar;".as_ptr());
    for _ in 0..4i32 {
        check_eq!(
            907,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(
                Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                    Local::<Script>::arrow(&raw const getter),
                    LocalContext::local(env)
                ))),
                LocalContext::local(env)
            )),
            c"907 == getter->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
        );
    }
    setter = v8_compile_str(c"obj.bar = 908;".as_ptr());
    for _ in 0..4i32 {
        check_eq!(
            908,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(
                Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                    Local::<Script>::arrow(&raw const setter),
                    LocalContext::local(env)
                ))),
                LocalContext::local(env)
            )),
            c"908 == setter->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
        );
    }
}

pub static REGISTER_PROPERTY_HANDLER: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_property_handler() {
    RegisterThreadedTest::construct(
        REGISTER_PROPERTY_HANDLER.p(),
        Some(test_property_handler),
        c"PropertyHandler".as_ptr(),
    );
}

pub static REGISTER_TEST_PROPERTY_HANDLER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_property_handler() {
    CcTest::construct(
        REGISTER_TEST_PROPERTY_HANDLER.p(),
        Some(test_property_handler),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"PropertyHandler".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROPERTY_HANDLER.p());
}

/// This tag value has been picked arbitrarily between 0 and
/// V8_EXTERNAL_POINTER_TAG_COUNT.
pub const INT_POINTER_TAG: u16 = 12;

pub unsafe fn get_int_value_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    get_int_value(rt::same_bytes(p0), p1)
}

pub unsafe fn get_int_value(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
    ApiTestFuzzer::fuzz();
    let value = External::value(
        Local::<External>::arrow(
            &PropertyCallbackInfo::<Value>::data_v2::<{ PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>(info)
                .as_external(),
        ),
        INT_POINTER_TAG,
    ) as *mut i32;
    ReturnValue::<Value>::set_local::<Number>(
        &mut PropertyCallbackInfo::<Value>::get_return_value(info),
        v8_num(*value as f64),
    );
}

pub unsafe fn set_int_value_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
    set_int_value(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

pub unsafe fn set_int_value(property: Local<Name>, value: Local<Value>, info: *const PropertyCallbackInfo<Boolean>) {
    let field = External::value(
        Local::<External>::arrow(
            &PropertyCallbackInfo::<Boolean>::data_v2::<{ PropertyCallbackInfo::<Boolean>::CALLBACK_INFO_INDEX }>(info)
                .as_external(),
        ),
        INT_POINTER_TAG,
    ) as *mut i32;
    *field = Maybe::<i32>::from_just_mut(&mut Value::int32_value(
        Local::<Value>::arrow(&raw const value),
        Isolate::get_current_context(PropertyCallbackInfo::<Boolean>::get_isolate(info)),
    ));
}

pub static BAR: rt::Global<i32> = rt::Global::zeroed();

pub static BAZ: rt::Global<i32> = rt::Global::zeroed();

pub static FOO: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn test_global_variable_access() {
    *FOO.p() = 0;
    *BAR.p() = -4;
    *BAZ.p() = 10;
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = FunctionTemplate::make(
        isolate,
        None,
        Local::<Data>::new(),
        Local::<Signature>::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    Template::set_native_data_property(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const templ,
        ))) as *mut Template,
        Local::<Name>::from_local(v8_str(c"foo".as_ptr())),
        Some(get_int_value_plain),
        Some(set_int_value_plain),
        Local::<Data>::from_local_external(External::make(isolate, FOO.p() as *mut rt::c_void, INT_POINTER_TAG)),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    Template::set_native_data_property(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const templ,
        ))) as *mut Template,
        Local::<Name>::from_local(v8_str(c"bar".as_ptr())),
        Some(get_int_value_plain),
        Some(set_int_value_plain),
        Local::<Data>::from_local_external(External::make(isolate, BAR.p() as *mut rt::c_void, INT_POINTER_TAG)),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    Template::set_native_data_property(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const templ,
        ))) as *mut Template,
        Local::<Name>::from_local(v8_str(c"baz".as_ptr())),
        Some(get_int_value_plain),
        Some(set_int_value_plain),
        Local::<Data>::from_local_external(External::make(isolate, BAZ.p() as *mut rt::c_void, INT_POINTER_TAG)),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const templ)),
            Local::<Value>::new()
        )
    );
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&v8_compile_str(c"foo = (++bar) + baz".as_ptr())),
        LocalContext::local(env),
    ));
    check_eq!(-3, *BAR.p(), c"-3 == bar");
    check_eq!(7, *FOO.p(), c"7 == foo");
}

pub static REGISTER_GLOBAL_VARIABLE_ACCESS: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_global_variable_access() {
    RegisterThreadedTest::construct(
        REGISTER_GLOBAL_VARIABLE_ACCESS.p(),
        Some(test_global_variable_access),
        c"GlobalVariableAccess".as_ptr(),
    );
}

pub static REGISTER_TEST_GLOBAL_VARIABLE_ACCESS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_global_variable_access() {
    CcTest::construct(
        REGISTER_TEST_GLOBAL_VARIABLE_ACCESS.p(),
        Some(test_global_variable_access),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"GlobalVariableAccess".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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

pub unsafe fn x_getter_info<Info: Copy>(info: *const Info, offset: i32)
where
    Info: GetIsolate + GetReturnValue<Value>,
{
    ApiTestFuzzer::fuzz();
    let isolate = CcTest::isolate();
    let _cmp = cmp_eq_impl_ptr_ptr::<Isolate>(isolate, <Info as GetIsolate>::get_isolate(info));
    rt::check!(_cmp, v8_fatal, c"isolate == info.GetIsolate()");
    ReturnValue::<Value>::set_local::<Number>(
        &mut <Info as GetReturnValue<Value>>::get_return_value(info),
        v8_num(*(X_REGISTER.p() as *mut i32).offset(offset as isize) as f64),
    );
}

pub unsafe fn x_getter_name(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
    let isolate = PropertyCallbackInfo::<Value>::get_isolate(info);
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<Object>::arrow(&PersistentBase::<Object>::get(
                X_HOLDER_GLOBAL.p() as *const PersistentBase<Object>,
                isolate
            )) as *const Value,
            Isolate::get_current_context(isolate),
            Local::<Value>::from_local_object(PropertyCallbackInfo::<Value>::holder(info))
        )),
        c"x_holder_global.Get(isolate) ->Equals(isolate->GetCurrentContext(), info.Holder()) .FromJust()"
    );
    x_getter_info::<PropertyCallbackInfo<Value>>(info, 0);
}

pub unsafe fn x_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    x_getter_name(rt::same_bytes(p0), p1)
}

pub unsafe fn x_getter(info: *const FunctionCallbackInfo<Value>) {
    let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<Object>::arrow(&PersistentBase::<Object>::get(
                X_RECEIVER_GLOBAL.p() as *const PersistentBase<Object>,
                isolate
            )) as *const Value,
            Isolate::get_current_context(isolate),
            Local::<Value>::from_local_object(FunctionCallbackInfo::<Value>::this_(info))
        )),
        c"x_receiver_global.Get(isolate) ->Equals(isolate->GetCurrentContext(), info.This()) .FromJust()"
    );
    x_getter_info::<FunctionCallbackInfo<Value>>(info, 1);
}

pub trait GetHolder: Sized {
    unsafe fn get_holder(info: Self) -> Local<Object>;
}

pub unsafe fn get_holder(info: *const PropertyCallbackInfo<Boolean>) -> Local<Object> {
    PropertyCallbackInfo::<Boolean>::holder(info)
}

impl GetHolder for *const PropertyCallbackInfo<Boolean> {
    #[inline(always)]
    unsafe fn get_holder(info: Self) -> Local<Object> { get_holder(info) }
}

pub unsafe fn get_holder_value(info: *const FunctionCallbackInfo<Value>) -> Local<Object> {
    FunctionCallbackInfo::<Value>::this_(info)
}

impl GetHolder for *const FunctionCallbackInfo<Value> {
    #[inline(always)]
    unsafe fn get_holder(info: Self) -> Local<Object> { get_holder_value(info) }
}

pub unsafe fn x_setter_local<Info: Copy>(value: Local<Value>, info: *const Info, offset: i32)
where
    Info: GetIsolate,
    *const Info: GetHolder,
{
    let isolate = CcTest::isolate();
    let _cmp = cmp_eq_impl_ptr_ptr::<Isolate>(isolate, <Info as GetIsolate>::get_isolate(info));
    rt::check!(_cmp, v8_fatal, c"isolate == info.GetIsolate()");
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<Object>::arrow(&PersistentBase::<Object>::get(
                X_HOLDER_GLOBAL.p() as *const PersistentBase<Object>,
                isolate
            )) as *const Value,
            Isolate::get_current_context(isolate),
            Local::<Value>::from_local_object(<*const Info as GetHolder>::get_holder(info))
        )),
        c"x_holder_global.Get(isolate) ->Equals(isolate->GetCurrentContext(), GetHolder(info)) .FromJust()"
    );
    *(X_REGISTER.p() as *mut i32).offset(offset as isize) = Maybe::<i32>::from_just_mut(&mut Value::int32_value(
        Local::<Value>::arrow(&raw const value),
        Isolate::get_current_context(isolate),
    ));
}

pub unsafe fn x_setter_name(name: Local<Name>, value: Local<Value>, info: *const PropertyCallbackInfo<Boolean>) {
    x_setter_local::<PropertyCallbackInfo<Boolean>>(value, info, 0);
}

pub unsafe fn x_setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
    x_setter_name(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

pub unsafe fn x_setter(info: *const FunctionCallbackInfo<Value>) {
    check_eq!(1, FunctionCallbackInfo::<Value>::length(info), c"1 == info.Length()");
    x_setter_local::<FunctionCallbackInfo<Value>>(FunctionCallbackInfo::<Value>::index(info, 0), info, 1);
    ReturnValue::<Value>::set_local::<Number>(&mut FunctionCallbackInfo::<Value>::get_return_value(info), v8_num(-1.0));
}

pub unsafe fn test_accessor_ic() {
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(context);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_native_data_property(
        Local::<ObjectTemplate>::arrow(&raw const obj) as *mut Template,
        Local::<Name>::from_local(v8_str(c"x0".as_ptr())),
        Some(x_getter_plain),
        Some(x_setter_plain),
        Local::<Data>::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    Template::set_accessor_property(
        Local::<ObjectTemplate>::arrow(&raw const obj) as *mut Template,
        Local::<Name>::from_local(v8_str(c"x1".as_ptr())),
        FunctionTemplate::make(
            isolate,
            Some(x_getter),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        ),
        FunctionTemplate::make(
            isolate,
            Some(x_setter),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        ),
        NONE,
    );
    let x_holder = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const obj),
        LocalContext::local(context),
    ));
    PersistentBase::<Object>::reset_with_isolate(
        X_HOLDER_GLOBAL.p() as *mut PersistentBase<Object>,
        isolate,
        &raw const x_holder,
    );
    check!(
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
            LocalContext::local(context),
            Local::<Value>::from_local(v8_str(c"holder".as_ptr())),
            Local::<Value>::from_local_object(x_holder)
        )),
        c"context->Global() ->Set(context.local(), v8_str(\"holder\"), x_holder) .FromJust()"
    );
    let x_receiver = Object::make(isolate);
    PersistentBase::<Object>::reset_with_isolate(
        X_RECEIVER_GLOBAL.p() as *mut PersistentBase<Object>,
        isolate,
        &raw const x_receiver,
    );
    check!(
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
            LocalContext::local(context),
            Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
            Local::<Value>::from_local_object(x_receiver)
        )),
        c"context->Global() ->Set(context.local(), v8_str(\"obj\"), x_receiver) .FromJust()"
    );
    let array = Local::<Array>::cast(compile_run_str(c"obj.__proto__ = holder;var result = [];var key_0 = 'x0';var key_1 = 'x1';for (var j = 0; j < 10; j++) {  var i = 4*j;  result.push(holder.x0 = i);  result.push(obj.x0);  result.push(holder.x1 = i + 1);  result.push(obj.x1);  result.push(holder[key_0] = i + 2);  result.push(obj[key_0]);  result.push(holder[key_1] = i + 3);  result.push(obj[key_1]);}result".as_ptr()));
    check_eq_2!(80, Array::length(Local::<Array>::arrow(&raw const array)), c"80u == array->Length()");
    for i in 0..80i32 {
        let entry = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Array>::arrow(&raw const array) as *mut Object,
            LocalContext::local(context),
            Local::<Value>::from_local_integer(Integer::make(isolate, i)),
        ));
        check!(
            Maybe::<bool>::from_just_mut(&mut Value::equals(
                Local::<Integer>::arrow(&Integer::make(isolate, i / 2)) as *const Value,
                LocalContext::local(context),
                entry
            )),
            c"v8::Integer::New(isolate, i / 2) ->Equals(context.local(), entry) .FromJust()"
        );
    }
    PersistentBase::<Object>::reset(X_HOLDER_GLOBAL.p() as *mut PersistentBase<Object>);
    PersistentBase::<Object>::reset(X_RECEIVER_GLOBAL.p() as *mut PersistentBase<Object>);
}

pub static REGISTER_ACCESSOR_IC: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_accessor_ic() {
    RegisterThreadedTest::construct(REGISTER_ACCESSOR_IC.p(), Some(test_accessor_ic), c"AccessorIC".as_ptr());
}

pub static REGISTER_TEST_ACCESSOR_IC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_accessor_ic() {
    CcTest::construct(
        REGISTER_TEST_ACCESSOR_IC.p(),
        Some(test_accessor_ic),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"AccessorIC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ACCESSOR_IC.p());
}

pub unsafe fn handle_allocating_getter<const C: i32>(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
    ApiTestFuzzer::fuzz();
    for _ in 0..C {
        use_2!(Use::new::<Local<String>>(&mut String::new_from_utf8_literal_with_type::<4, 4>(
            PropertyCallbackInfo::<Value>::get_isolate(info),
            rt::literal(b"foo\0"),
            NewStringType::Normal
        )));
    }
    ReturnValue::<Value>::set_local::<String>(
        &mut PropertyCallbackInfo::<Value>::get_return_value(info),
        String::new_from_utf8_literal_with_type::<4, 4>(
            PropertyCallbackInfo::<Value>::get_isolate(info),
            rt::literal(b"foo\0"),
            NewStringType::Normal,
        ),
    );
}

pub unsafe fn handle_allocating_getter_plain_1024(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    handle_allocating_getter::<1024>(rt::same_bytes(p0), p1)
}

pub unsafe fn handle_allocating_getter_plain_1(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    handle_allocating_getter::<1>(rt::same_bytes(p0), p1)
}

pub unsafe fn test_handle_scope_pop() {
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(context);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_native_data_property(
        Local::<ObjectTemplate>::arrow(&raw const obj) as *mut Template,
        Local::<Name>::from_local(v8_str(c"one".as_ptr())),
        Some(handle_allocating_getter_plain_1),
        None,
        Local::<Data>::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    Template::set_native_data_property(
        Local::<ObjectTemplate>::arrow(&raw const obj) as *mut Template,
        Local::<Name>::from_local(v8_str(c"many".as_ptr())),
        Some(handle_allocating_getter_plain_1024),
        None,
        Local::<Data>::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    let inst = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const obj),
        LocalContext::local(context),
    ));
    check!(
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
            LocalContext::local(context),
            Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
            Local::<Value>::from_local_object(inst)
        )),
        c"context->Global()->Set(context.local(), v8_str(\"obj\"), inst).FromJust()"
    );
    let count_before = handles::HandleScope::number_of_handles(isolate as *mut isolate::Isolate);
    {
        let _inner_scope = rt::scoped(HandleScope::new(isolate));
        compile_run_str(c"for (var i = 0; i < 1000; i++) {  obj.one;  obj.many;}".as_ptr());
    }
    let count_after = handles::HandleScope::number_of_handles(isolate as *mut isolate::Isolate);
    check_eq!(count_before, count_after, c"count_before == count_after");
}

pub static REGISTER_HANDLE_SCOPE_POP: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_handle_scope_pop() {
    RegisterThreadedTest::construct(
        REGISTER_HANDLE_SCOPE_POP.p(),
        Some(test_handle_scope_pop),
        c"HandleScopePop".as_ptr(),
    );
}

pub static REGISTER_TEST_HANDLE_SCOPE_POP: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_handle_scope_pop() {
    CcTest::construct(
        REGISTER_TEST_HANDLE_SCOPE_POP.p(),
        Some(test_handle_scope_pop),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"HandleScopePop".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HANDLE_SCOPE_POP.p());
}

pub unsafe fn check_accessor_args_correct(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
    validate_callback_info_value_property_callback_info(info);
    check!(
        PropertyCallbackInfo::<Value>::get_isolate(info) == CcTest::isolate(),
        c"info.GetIsolate() == CcTest::isolate()"
    );
    check!(Maybe::<bool>::from_just_mut(&mut Value::equals(Local::<Value>::arrow(&PropertyCallbackInfo::<Value>::data_v2::<{ PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>(info).as_value()), Isolate::get_current_context(PropertyCallbackInfo::<Value>::get_isolate(info)), Local::<Value>::from_local(v8_str(c"data".as_ptr())))), c"info.DataV2() .As<v8::Value>() ->Equals(info.GetIsolate()->GetCurrentContext(), v8_str(\"data\")) .FromJust()");
    ApiTestFuzzer::fuzz();
    check!(
        PropertyCallbackInfo::<Value>::get_isolate(info) == CcTest::isolate(),
        c"info.GetIsolate() == CcTest::isolate()"
    );
    check!(Maybe::<bool>::from_just_mut(&mut Value::equals(Local::<Value>::arrow(&PropertyCallbackInfo::<Value>::data_v2::<{ PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>(info).as_value()), Isolate::get_current_context(PropertyCallbackInfo::<Value>::get_isolate(info)), Local::<Value>::from_local(v8_str(c"data".as_ptr())))), c"info.DataV2() .As<v8::Value>() ->Equals(info.GetIsolate()->GetCurrentContext(), v8_str(\"data\")) .FromJust()");
    check!(
        PropertyCallbackInfo::<Value>::get_isolate(info) == CcTest::isolate(),
        c"info.GetIsolate() == CcTest::isolate()"
    );
    invoke_major_gc(CcTest::heap());
    check!(Maybe::<bool>::from_just_mut(&mut Value::equals(Local::<Value>::arrow(&PropertyCallbackInfo::<Value>::data_v2::<{ PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>(info).as_value()), Isolate::get_current_context(PropertyCallbackInfo::<Value>::get_isolate(info)), Local::<Value>::from_local(v8_str(c"data".as_ptr())))), c"info.DataV2() .As<v8::Value>() ->Equals(info.GetIsolate()->GetCurrentContext(), v8_str(\"data\")) .FromJust()");
    ReturnValue::<Value>::set_i32(&mut PropertyCallbackInfo::<Value>::get_return_value(info), 17);
}

pub unsafe fn check_accessor_args_correct_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    check_accessor_args_correct(rt::same_bytes(p0), p1)
}

pub unsafe fn test_direct_call() {
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(context);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_native_data_property(
        Local::<ObjectTemplate>::arrow(&raw const obj) as *mut Template,
        Local::<Name>::from_local(v8_str(c"xxx".as_ptr())),
        Some(check_accessor_args_correct_plain),
        None,
        Local::<Data>::from_local(v8_str(c"data".as_ptr())),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    let inst = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const obj),
        LocalContext::local(context),
    ));
    check!(
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
            LocalContext::local(context),
            Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
            Local::<Value>::from_local_object(inst)
        )),
        c"context->Global()->Set(context.local(), v8_str(\"obj\"), inst).FromJust()"
    );
    let scr = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
        LocalContext::local(context),
        v8_str(c"obj.xxx".as_ptr()),
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    for _ in 0..10i32 {
        let result = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
            Local::<Script>::arrow(&raw const scr),
            LocalContext::local(context),
        ));
        check!(!result.base.base.is_empty(), c"!result.IsEmpty()");
        check_eq!(
            17,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(
                Local::<Value>::arrow(&raw const result),
                LocalContext::local(context)
            )),
            c"17 == result->Int32Value(context.local()).FromJust()"
        );
    }
}

pub static REGISTER_DIRECT_CALL: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_direct_call() {
    RegisterThreadedTest::construct(REGISTER_DIRECT_CALL.p(), Some(test_direct_call), c"DirectCall".as_ptr());
}

pub static REGISTER_TEST_DIRECT_CALL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_direct_call() {
    CcTest::construct(
        REGISTER_TEST_DIRECT_CALL.p(),
        Some(test_direct_call),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"DirectCall".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DIRECT_CALL.p());
}

pub unsafe fn empty_getter(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
    check_accessor_args_correct(name, info);
    ApiTestFuzzer::fuzz();
    check_accessor_args_correct(name, info);
    ReturnValue::<Value>::set_local::<Value>(
        &mut PropertyCallbackInfo::<Value>::get_return_value(info),
        Local::<Value>::new(),
    );
}

pub unsafe fn empty_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    empty_getter(rt::same_bytes(p0), p1)
}

pub unsafe fn test_empty_result() {
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(context);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_native_data_property(
        Local::<ObjectTemplate>::arrow(&raw const obj) as *mut Template,
        Local::<Name>::from_local(v8_str(c"xxx".as_ptr())),
        Some(empty_getter_plain),
        None,
        Local::<Data>::from_local(v8_str(c"data".as_ptr())),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    let inst = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const obj),
        LocalContext::local(context),
    ));
    check!(
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
            LocalContext::local(context),
            Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
            Local::<Value>::from_local_object(inst)
        )),
        c"context->Global()->Set(context.local(), v8_str(\"obj\"), inst).FromJust()"
    );
    let scr = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
        LocalContext::local(context),
        v8_str(c"obj.xxx".as_ptr()),
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    for _ in 0..10i32 {
        let result = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
            Local::<Script>::arrow(&raw const scr),
            LocalContext::local(context),
        ));
        check!(
            Local::<Value>::eq::<Primitive>(&raw const result, &undefined(isolate)),
            c"result == v8::Undefined(isolate)"
        );
    }
}

pub static REGISTER_EMPTY_RESULT: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_empty_result() {
    RegisterThreadedTest::construct(REGISTER_EMPTY_RESULT.p(), Some(test_empty_result), c"EmptyResult".as_ptr());
}

pub static REGISTER_TEST_EMPTY_RESULT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_empty_result() {
    CcTest::construct(
        REGISTER_TEST_EMPTY_RESULT.p(),
        Some(test_empty_result),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"EmptyResult".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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
        let obj = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        Template::set_native_data_property(
            Local::<ObjectTemplate>::arrow(&raw const obj) as *mut Template,
            Local::<Name>::from_local(v8_str(c"xxx".as_ptr())),
            Some(empty_getter_plain),
            None,
            Local::<Data>::from_local(v8_str(c"data".as_ptr())),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        rt::object!(
            context = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let inst = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const obj),
            LocalContext::local(context),
        ));
        check!(
            Maybe::<bool>::from_just_mut(&mut Object::set(
                Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
                LocalContext::local(context),
                Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
                Local::<Value>::from_local_object(inst)
            )),
            c"context->Global() ->Set(context.local(), v8_str(\"obj\"), inst) .FromJust()"
        );
        let scr = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
            LocalContext::local(context),
            v8_str(c"obj.xxx".as_ptr()),
            std::ptr::null_mut::<ScriptOrigin>(),
        ));
        for _ in 0..2i32 {
            let result = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&raw const scr),
                LocalContext::local(context),
            ));
            check!(
                Local::<Value>::eq::<Primitive>(&raw const result, &undefined(isolate)),
                c"result == v8::Undefined(isolate)"
            );
        }
    }
    {
        let obj = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        Template::set_native_data_property(
            Local::<ObjectTemplate>::arrow(&raw const obj) as *mut Template,
            Local::<Name>::from_local(v8_str(c"xxx".as_ptr())),
            Some(check_accessor_args_correct_plain),
            None,
            Local::<Data>::from_local(v8_str(c"data".as_ptr())),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        rt::object!(
            context = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let inst = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const obj),
            LocalContext::local(context),
        ));
        check!(
            Maybe::<bool>::from_just_mut(&mut Object::set(
                Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
                LocalContext::local(context),
                Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
                Local::<Value>::from_local_object(inst)
            )),
            c"context->Global() ->Set(context.local(), v8_str(\"obj\"), inst) .FromJust()"
        );
        let scr = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
            LocalContext::local(context),
            v8_str(c"obj.xxx".as_ptr()),
            std::ptr::null_mut::<ScriptOrigin>(),
        ));
        for _ in 0..10i32 {
            let result = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&raw const scr),
                LocalContext::local(context),
            ));
            check!(!result.base.base.is_empty(), c"!result.IsEmpty()");
            check_eq!(
                17,
                Maybe::<i32>::from_just_mut(&mut Value::int32_value(
                    Local::<Value>::arrow(&raw const result),
                    LocalContext::local(context)
                )),
                c"17 == result->Int32Value(context.local()).FromJust()"
            );
        }
    }
}

pub static REGISTER_NO_REUSE_REGRESS: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_no_reuse_regress() {
    RegisterThreadedTest::construct(
        REGISTER_NO_REUSE_REGRESS.p(),
        Some(test_no_reuse_regress),
        c"NoReuseRegress".as_ptr(),
    );
}

pub static REGISTER_TEST_NO_REUSE_REGRESS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_no_reuse_regress() {
    CcTest::construct(
        REGISTER_TEST_NO_REUSE_REGRESS.p(),
        Some(test_no_reuse_regress),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"NoReuseRegress".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NO_REUSE_REGRESS.p());
}

pub unsafe fn throwing_get_accessor(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
    ApiTestFuzzer::fuzz();
    Isolate::throw_exception(
        PropertyCallbackInfo::<Value>::get_isolate(info),
        Local::<Value>::from_local(v8_str(c"g".as_ptr())),
    );
}

pub unsafe fn throwing_get_accessor_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    throwing_get_accessor(rt::same_bytes(p0), p1)
}

pub unsafe fn throwing_set_accessor(
    name: Local<Name>,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) {
    Isolate::throw_exception(PropertyCallbackInfo::<Boolean>::get_isolate(info), value);
}

pub unsafe fn throwing_set_accessor_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
    throwing_set_accessor(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

pub unsafe fn test_regress1054726() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_native_data_property(
        Local::<ObjectTemplate>::arrow(&raw const obj) as *mut Template,
        Local::<Name>::from_local(v8_str(c"x".as_ptr())),
        Some(throwing_get_accessor_plain),
        Some(throwing_set_accessor_plain),
        Local::<Data>::from_local_value(Local::<Value>::new()),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    check!(Maybe::<bool>::from_just_mut(&mut Object::set(Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))), LocalContext::local(env), Local::<Value>::from_local(v8_str(c"obj".as_ptr())), Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(Local::<ObjectTemplate>::arrow(&raw const obj), LocalContext::local(env)))))), c"env->Global() ->Set(env.local(), v8_str(\"obj\"), obj->NewInstance(env.local()).ToLocalChecked()) .FromJust()");
    // Use the throwing property setter/getter in a loop to force
    // the accessor ICs to be initialized.
    let mut result = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
            LocalContext::local(env),
            v8_str(
                c"var result = '';for (var i = 0; i < 5; i++) {  try { obj.x; } catch (e) { result += e; }}; result"
                    .as_ptr(),
            ),
            std::ptr::null_mut::<ScriptOrigin>(),
        ))),
        LocalContext::local(env),
    ));
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<String>::arrow(&v8_str(c"ggggg".as_ptr())) as *const Value,
            LocalContext::local(env),
            result
        )),
        c"v8_str(\"ggggg\")->Equals(env.local(), result).FromJust()"
    );
    result = MaybeLocal::<Value>::to_local_checked(&mut Script::run(Local::<Script>::arrow(&MaybeLocal::<Script>::to_local_checked(&mut Script::compile(LocalContext::local(env), v8_str(c"var result = '';for (var i = 0; i < 5; i++) {  try { obj.x = i; } catch (e) { result += e; }}; result".as_ptr()), std::ptr::null_mut::<ScriptOrigin>()))), LocalContext::local(env)));
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<String>::arrow(&v8_str(c"01234".as_ptr())) as *const Value,
            LocalContext::local(env),
            result
        )),
        c"v8_str(\"01234\")->Equals(env.local(), result).FromJust()"
    );
}

pub static REGISTER_REGRESS1054726: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_regress1054726() {
    RegisterThreadedTest::construct(REGISTER_REGRESS1054726.p(), Some(test_regress1054726), c"Regress1054726".as_ptr());
}

pub static REGISTER_TEST_REGRESS1054726: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_regress1054726() {
    CcTest::construct(
        REGISTER_TEST_REGRESS1054726.p(),
        Some(test_regress1054726),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"Regress1054726".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_REGRESS1054726.p());
}

pub unsafe fn alloc_getter(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
    ApiTestFuzzer::fuzz();
    ReturnValue::<Value>::set_local::<Array>(
        &mut PropertyCallbackInfo::<Value>::get_return_value(info),
        Array::make(PropertyCallbackInfo::<Value>::get_isolate(info), 1000),
    );
}

pub unsafe fn alloc_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    alloc_getter(rt::same_bytes(p0), p1)
}

pub unsafe fn test_gc() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_native_data_property(
        Local::<ObjectTemplate>::arrow(&raw const obj) as *mut Template,
        Local::<Name>::from_local(v8_str(c"xxx".as_ptr())),
        Some(alloc_getter_plain),
        None,
        Local::<Data>::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    check!(Maybe::<bool>::from_just_mut(&mut Object::set(Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))), LocalContext::local(env), Local::<Value>::from_local(v8_str(c"obj".as_ptr())), Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(Local::<ObjectTemplate>::arrow(&raw const obj), LocalContext::local(env)))))), c"env->Global() ->Set(env.local(), v8_str(\"obj\"), obj->NewInstance(env.local()).ToLocalChecked()) .FromJust()");
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(Local::<Script>::arrow(&MaybeLocal::<Script>::to_local_checked(&mut Script::compile(LocalContext::local(env), v8_str(c"var last = [];for (var i = 0; i < 2048; i++) {  var result = obj.xxx;  result[0] = last;  last = result;}".as_ptr()), std::ptr::null_mut::<ScriptOrigin>()))), LocalContext::local(env)));
}

pub static REGISTER_GC: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_gc() { RegisterThreadedTest::construct(REGISTER_GC.p(), Some(test_gc), c"Gc".as_ptr()); }

pub static REGISTER_TEST_GC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_gc() {
    CcTest::construct(
        REGISTER_TEST_GC.p(),
        Some(test_gc),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"Gc".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_GC.p());
}

pub unsafe fn stack_check(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
    let isolate = PropertyCallbackInfo::<Value>::get_isolate(info) as *mut isolate::Isolate;
    rt::local!(iter = StackFrameIterator::construct(isolate));
    let mut i: i32 = 0;
    while !StackFrameIteratorBase::done(iter as *const StackFrameIteratorBase) {
        let frame = StackFrameIterator::frame(iter);
        if i == 0 {
            // The topmost frame could be either EXIT frame in case the callback
            // was called from IC miss or API_NAMED_ACCESSOR_EXIT in case the callback
            // was called via CallApiGetter builtin.
            check!(
                StackFrame::is_exit(frame) || StackFrame::is_api_named_accessor_exit(frame),
                c"frame->is_exit() || frame->is_api_named_accessor_exit()"
            );
        }
        let code = StackFrame::lookup_code(frame);
        check!(Code::contains(code.arrow(), isolate, StackFrame::pc(frame)), c"code->contains(isolate, frame->pc())");
        StackFrameIterator::advance(iter);
        i = i.wrapping_add(1);
    }
}

pub unsafe fn stack_check_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    stack_check(rt::same_bytes(p0), p1)
}

pub unsafe fn test_stack_iteration() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    StringStream::clear_mentioned_object_cache(isolate as *mut isolate::Isolate);
    Template::set_native_data_property(
        Local::<ObjectTemplate>::arrow(&raw const obj) as *mut Template,
        Local::<Name>::from_local(v8_str(c"xxx".as_ptr())),
        Some(stack_check_plain),
        None,
        Local::<Data>::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    check!(Maybe::<bool>::from_just_mut(&mut Object::set(Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))), LocalContext::local(env), Local::<Value>::from_local(v8_str(c"obj".as_ptr())), Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(Local::<ObjectTemplate>::arrow(&raw const obj), LocalContext::local(env)))))), c"env->Global() ->Set(env.local(), v8_str(\"obj\"), obj->NewInstance(env.local()).ToLocalChecked()) .FromJust()");
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
            LocalContext::local(env),
            v8_str(c"function foo() {  return obj.xxx;}for (var i = 0; i < 100; i++) {  foo();}".as_ptr()),
            std::ptr::null_mut::<ScriptOrigin>(),
        ))),
        LocalContext::local(env),
    ));
}

pub static REGISTER_STACK_ITERATION: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_stack_iteration() {
    RegisterThreadedTest::construct(
        REGISTER_STACK_ITERATION.p(),
        Some(test_stack_iteration),
        c"StackIteration".as_ptr(),
    );
}

pub static REGISTER_TEST_STACK_ITERATION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_stack_iteration() {
    CcTest::construct(
        REGISTER_TEST_STACK_ITERATION.p(),
        Some(test_stack_iteration),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"StackIteration".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_STACK_ITERATION.p());
}

pub unsafe fn allocate_handles(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
    for _ in 0..HANDLE_BLOCK_SIZE + 1 {
        Local::<Value>::make(PropertyCallbackInfo::<Value>::get_isolate(info), Local::<Value>::from_local_name(name));
    }
    ReturnValue::<Value>::set_local::<Integer>(
        &mut PropertyCallbackInfo::<Value>::get_return_value(info),
        Integer::make(PropertyCallbackInfo::<Value>::get_isolate(info), 100),
    );
}

pub unsafe fn allocate_handles_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    allocate_handles(rt::same_bytes(p0), p1)
}

pub unsafe fn test_handle_scope_segment() {
    // Check that we can return values past popping of handle scope
    // segments.
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_native_data_property(
        Local::<ObjectTemplate>::arrow(&raw const obj) as *mut Template,
        Local::<Name>::from_local(v8_str(c"xxx".as_ptr())),
        Some(allocate_handles_plain),
        None,
        Local::<Data>::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    check!(Maybe::<bool>::from_just_mut(&mut Object::set(Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))), LocalContext::local(env), Local::<Value>::from_local(v8_str(c"obj".as_ptr())), Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(Local::<ObjectTemplate>::arrow(&raw const obj), LocalContext::local(env)))))), c"env->Global() ->Set(env.local(), v8_str(\"obj\"), obj->NewInstance(env.local()).ToLocalChecked()) .FromJust()");
    let result = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
            LocalContext::local(env),
            v8_str(c"var result;for (var i = 0; i < 4; i++)  result = obj.xxx;result;".as_ptr()),
            std::ptr::null_mut::<ScriptOrigin>(),
        ))),
        LocalContext::local(env),
    ));
    check_eq!(
        100,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const result),
            LocalContext::local(env)
        )),
        c"100 == result->Int32Value(env.local()).FromJust()"
    );
}

pub static REGISTER_HANDLE_SCOPE_SEGMENT: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_handle_scope_segment() {
    RegisterThreadedTest::construct(
        REGISTER_HANDLE_SCOPE_SEGMENT.p(),
        Some(test_handle_scope_segment),
        c"HandleScopeSegment".as_ptr(),
    );
}

pub static REGISTER_TEST_HANDLE_SCOPE_SEGMENT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_handle_scope_segment() {
    CcTest::construct(
        REGISTER_TEST_HANDLE_SCOPE_SEGMENT.p(),
        Some(test_handle_scope_segment),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"HandleScopeSegment".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HANDLE_SCOPE_SEGMENT.p());
}

pub unsafe fn json_stringify_enumerator(info: *const PropertyCallbackInfo<Array>) {
    let array = Array::make(PropertyCallbackInfo::<Array>::get_isolate(info), 1);
    check!(
        Maybe::<bool>::from_just_mut(&mut Object::set_u32(
            Local::<Array>::arrow(&raw const array) as *mut Object,
            Isolate::get_current_context(PropertyCallbackInfo::<Array>::get_isolate(info)),
            0,
            Local::<Value>::from_local(v8_str(c"regress".as_ptr()))
        )),
        c"array->Set(info.GetIsolate()->GetCurrentContext(), 0, v8_str(\"regress\")) .FromJust()"
    );
    ReturnValue::<Array>::set_local::<Array>(&mut PropertyCallbackInfo::<Array>::get_return_value(info), array);
}

pub unsafe fn json_stringify_getter(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    ReturnValue::<Value>::set_local::<String>(
        &mut PropertyCallbackInfo::<Value>::get_return_value(info),
        v8_str(c"crbug-161028".as_ptr()),
    );
    Intercepted::Yes
}

pub unsafe fn json_stringify_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    json_stringify_getter(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn test_json_stringify_named_interceptor_object() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const obj),
        &NamedPropertyHandlerConfiguration::new(
            Some(json_stringify_getter_plain),
            None,
            None,
            None,
            Some(json_stringify_enumerator),
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    check!(Maybe::<bool>::from_just_mut(&mut Object::set(Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))), LocalContext::local(env), Local::<Value>::from_local(v8_str(c"obj".as_ptr())), Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(Local::<ObjectTemplate>::arrow(&raw const obj), LocalContext::local(env)))))), c"env->Global() ->Set(env.local(), v8_str(\"obj\"), obj->NewInstance(env.local()).ToLocalChecked()) .FromJust()");
    let expected = v8_str(c"{\"regress\":\"crbug-161028\"}".as_ptr());
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<Value>::arrow(&compile_run_str(c"JSON.stringify(obj)".as_ptr())),
            LocalContext::local(env),
            Local::<Value>::from_local(expected)
        )),
        c"CompileRun(\"JSON.stringify(obj)\") ->Equals(env.local(), expected) .FromJust()"
    );
}

pub static REGISTER_JSON_STRINGIFY_NAMED_INTERCEPTOR_OBJECT: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_json_stringify_named_interceptor_object() {
    RegisterThreadedTest::construct(
        REGISTER_JSON_STRINGIFY_NAMED_INTERCEPTOR_OBJECT.p(),
        Some(test_json_stringify_named_interceptor_object),
        c"JSONStringifyNamedInterceptorObject".as_ptr(),
    );
}

pub static REGISTER_TEST_JSON_STRINGIFY_NAMED_INTERCEPTOR_OBJECT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_json_stringify_named_interceptor_object() {
    CcTest::construct(
        REGISTER_TEST_JSON_STRINGIFY_NAMED_INTERCEPTOR_OBJECT.p(),
        Some(test_json_stringify_named_interceptor_object),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"JSONStringifyNamedInterceptorObject".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_JSON_STRINGIFY_NAMED_INTERCEPTOR_OBJECT.p());
}

pub static EXPECTED_CURRENT_CONTEXT_GLOBAL: rt::Global<Global<Context>> = rt::Global::zeroed();

pub unsafe fn start_expected_current_context_global() {
    rt::at_exit!(EXPECTED_CURRENT_CONTEXT_GLOBAL.p());
}

pub unsafe fn check_contexts(info: *const FunctionCallbackInfo<Value>) {
    ApiTestFuzzer::fuzz();
    let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
    let _cmp = cmp_eq_impl_local::<Context, Context>(
        &PersistentBase::<Context>::get(EXPECTED_CURRENT_CONTEXT_GLOBAL.p() as *const PersistentBase<Context>, isolate),
        &Isolate::get_current_context(isolate),
    );
    rt::check!(_cmp, v8_fatal, c"expected_current_context_global.Get(isolate) == isolate->GetCurrentContext()");
}

pub unsafe fn test_accessor_property_cross_context() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let fun = MaybeLocal::<Function>::to_local_checked(&mut Function::make(
        LocalContext::local(env),
        Some(check_contexts),
        Local::<Data>::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
    ));
    rt::object!(
        switch_context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    check!(
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Object>::arrow(&Context::global(LocalContext::arrow(switch_context))),
            LocalContext::local(switch_context),
            Local::<Value>::from_local(v8_str(c"fun".as_ptr())),
            Local::<Value>::from_local_function(fun)
        )),
        c"switch_context->Global() ->Set(switch_context.local(), v8_str(\"fun\"), fun) .FromJust()"
    );
    rt::object!(try_catch = TryCatch::construct(isolate));
    PersistentBase::<Context>::reset_with_isolate(
        EXPECTED_CURRENT_CONTEXT_GLOBAL.p() as *mut PersistentBase<Context>,
        isolate,
        &LocalContext::local(env),
    );
    compile_run_str(c"var o = Object.create(null, { n: { get:fun } });for (var i = 0; i < 10; i++) o.n;".as_ptr());
    check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
    PersistentBase::<Context>::reset(EXPECTED_CURRENT_CONTEXT_GLOBAL.p() as *mut PersistentBase<Context>);
}

pub static REGISTER_ACCESSOR_PROPERTY_CROSS_CONTEXT: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_accessor_property_cross_context() {
    RegisterThreadedTest::construct(
        REGISTER_ACCESSOR_PROPERTY_CROSS_CONTEXT.p(),
        Some(test_accessor_property_cross_context),
        c"AccessorPropertyCrossContext".as_ptr(),
    );
}

pub static REGISTER_TEST_ACCESSOR_PROPERTY_CROSS_CONTEXT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_accessor_property_cross_context() {
    CcTest::construct(
        REGISTER_TEST_ACCESSOR_PROPERTY_CROSS_CONTEXT.p(),
        Some(test_accessor_property_cross_context),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"AccessorPropertyCrossContext".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ACCESSOR_PROPERTY_CROSS_CONTEXT.p());
}

pub unsafe fn test_global_object_accessor() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    compile_run_str(c"var set_value = 1;Object.defineProperty(this.__proto__, 'x', {    get : function() { return this; },    set : function() { set_value = this; }});function getter() { return x; }function setter() { x = 1; }".as_ptr());
    let check_getter = v8_compile_str(c"getter()".as_ptr());
    let check_setter = v8_compile_str(c"setter(); set_value".as_ptr());
    // Ensure that LoadGlobalICs in getter and StoreGlobalICs setter get
    // JSGlobalProxy as a receiver regardless of the current IC state and
    // the order in which ICs are executed.
    for _ in 0..10i32 {
        check!(
            is_js_global_proxy(
                Utils::open_direct_handle_data(Local::<Value>::deref(&MaybeLocal::<Value>::to_local_checked(
                    &mut Script::run(Local::<Script>::arrow(&raw const check_getter), LocalContext::local(env))
                )) as *const Data)
                .deref_object()
            ),
            c"IsJSGlobalProxy(*v8::Utils::OpenDirectHandle( *check_getter->Run(env.local()).ToLocalChecked()))"
        );
    }
    for _ in 0..10i32 {
        check!(
            is_js_global_proxy(
                Utils::open_direct_handle_data(Local::<Value>::deref(&MaybeLocal::<Value>::to_local_checked(
                    &mut Script::run(Local::<Script>::arrow(&raw const check_setter), LocalContext::local(env))
                )) as *const Data)
                .deref_object()
            ),
            c"IsJSGlobalProxy(*v8::Utils::OpenDirectHandle( *check_setter->Run(env.local()).ToLocalChecked()))"
        );
    }
    for _ in 0..10i32 {
        check!(
            is_js_global_proxy(
                Utils::open_direct_handle_data(Local::<Value>::deref(&MaybeLocal::<Value>::to_local_checked(
                    &mut Script::run(Local::<Script>::arrow(&raw const check_getter), LocalContext::local(env))
                )) as *const Data)
                .deref_object()
            ),
            c"IsJSGlobalProxy(*v8::Utils::OpenDirectHandle( *check_getter->Run(env.local()).ToLocalChecked()))"
        );
        check!(
            is_js_global_proxy(
                Utils::open_direct_handle_data(Local::<Value>::deref(&MaybeLocal::<Value>::to_local_checked(
                    &mut Script::run(Local::<Script>::arrow(&raw const check_setter), LocalContext::local(env))
                )) as *const Data)
                .deref_object()
            ),
            c"IsJSGlobalProxy(*v8::Utils::OpenDirectHandle( *check_setter->Run(env.local()).ToLocalChecked()))"
        );
    }
}

pub static REGISTER_GLOBAL_OBJECT_ACCESSOR: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_global_object_accessor() {
    RegisterThreadedTest::construct(
        REGISTER_GLOBAL_OBJECT_ACCESSOR.p(),
        Some(test_global_object_accessor),
        c"GlobalObjectAccessor".as_ptr(),
    );
}

pub static REGISTER_TEST_GLOBAL_OBJECT_ACCESSOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_global_object_accessor() {
    CcTest::construct(
        REGISTER_TEST_GLOBAL_OBJECT_ACCESSOR.p(),
        Some(test_global_object_accessor),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"GlobalObjectAccessor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_GLOBAL_OBJECT_ACCESSOR.p());
}

pub unsafe fn empty_generic_getter(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    // The request is not intercepted so don't call ApiTestFuzzer::fuzz() here.
    Intercepted::No
}

pub unsafe fn empty_generic_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    empty_generic_getter(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn one_property(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
    ApiTestFuzzer::fuzz();
    ReturnValue::<Value>::set_local::<Number>(&mut PropertyCallbackInfo::<Value>::get_return_value(info), v8_num(1.0));
}

pub unsafe fn one_property_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    one_property(rt::same_bytes(p0), p1)
}

pub unsafe fn test_regress433458() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const obj),
        &NamedPropertyHandlerConfiguration::new(
            Some(empty_generic_getter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    Template::set_native_data_property(
        Local::<ObjectTemplate>::arrow(&raw const obj) as *mut Template,
        Local::<Name>::from_local(v8_str(c"prop".as_ptr())),
        Some(one_property_plain),
        None,
        Local::<Data>::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    check!(Maybe::<bool>::from_just_mut(&mut Object::set(Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))), LocalContext::local(env), Local::<Value>::from_local(v8_str(c"obj".as_ptr())), Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(Local::<ObjectTemplate>::arrow(&raw const obj), LocalContext::local(env)))))), c"env->Global() ->Set(env.local(), v8_str(\"obj\"), obj->NewInstance(env.local()).ToLocalChecked()) .FromJust()");
    compile_run_str(c"Object.defineProperty(obj, 'prop', { writable: false });Object.defineProperty(obj, 'prop', { writable: true });".as_ptr());
}

pub static REGISTER_REGRESS433458: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_regress433458() {
    RegisterThreadedTest::construct(REGISTER_REGRESS433458.p(), Some(test_regress433458), c"Regress433458".as_ptr());
}

pub static REGISTER_TEST_REGRESS433458: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_regress433458() {
    CcTest::construct(
        REGISTER_TEST_REGRESS433458.p(),
        Some(test_regress433458),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"Regress433458".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let fun_templ = FunctionTemplate::make(
        isolate,
        None,
        Local::<Data>::new(),
        Local::<Signature>::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    let getter_templ = FunctionTemplate::make(
        isolate,
        Some(handle_property),
        Local::<Data>::new(),
        Local::<Signature>::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    FunctionTemplate::set_accept_any_receiver(Local::<FunctionTemplate>::arrow(&raw const getter_templ), false);
    Template::set_accessor_property(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const fun_templ,
        ))) as *mut Template,
        Local::<Name>::from_local(v8_str(c"foo".as_ptr())),
        getter_templ,
        Local::<FunctionTemplate>::new(),
        NONE,
    );
    let obj_templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_access_check_callback(
        Local::<ObjectTemplate>::arrow(&raw const obj_templ),
        Some(security_test_callback_plain),
        Local::<Value>::new(),
    );
    check!(Maybe::<bool>::from_just_mut(&mut Object::set(Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))), LocalContext::local(env), Local::<Value>::from_local(v8_str(c"Fun".as_ptr())), Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(Local::<FunctionTemplate>::arrow(&raw const fun_templ), LocalContext::local(env)))))), c"env->Global() ->Set(env.local(), v8_str(\"Fun\"), fun_templ->GetFunction(env.local()).ToLocalChecked()) .FromJust()");
    check!(Maybe::<bool>::from_just_mut(&mut Object::set(Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))), LocalContext::local(env), Local::<Value>::from_local(v8_str(c"obj".as_ptr())), Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(Local::<ObjectTemplate>::arrow(&raw const obj_templ), LocalContext::local(env)))))), c"env->Global() ->Set(env.local(), v8_str(\"obj\"), obj_templ->NewInstance(env.local()).ToLocalChecked()) .FromJust()");
    check!(Maybe::<bool>::from_just_mut(&mut Object::set(Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))), LocalContext::local(env), Local::<Value>::from_local(v8_str(c"obj2".as_ptr())), Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(Local::<ObjectTemplate>::arrow(&raw const obj_templ), LocalContext::local(env)))))), c"env->Global() ->Set(env.local(), v8_str(\"obj2\"), obj_templ->NewInstance(env.local()).ToLocalChecked()) .FromJust()");
    *SECURITY_CHECK_VALUE.p() = true;
    compile_run_str(c"var proto = new Fun();".as_ptr());
    compile_run_str(c"obj.__proto__ = proto;".as_ptr());
    expect_int32(c"proto.foo".as_ptr(), 907);
    // Test direct.
    *SECURITY_CHECK_VALUE.p() = true;
    expect_int32(c"obj.foo".as_ptr(), 907);
    *SECURITY_CHECK_VALUE.p() = false;
    {
        rt::object!(try_catch = TryCatch::construct(isolate));
        compile_run_str(c"obj.foo".as_ptr());
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
    }
    // Test through call.
    *SECURITY_CHECK_VALUE.p() = true;
    expect_int32(c"proto.__lookupGetter__('foo').call(obj)".as_ptr(), 907);
    *SECURITY_CHECK_VALUE.p() = false;
    {
        rt::object!(try_catch = TryCatch::construct(isolate));
        compile_run_str(c"proto.__lookupGetter__('foo').call(obj)".as_ptr());
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
    }
    // Test ics.
    compile_run_str(c"function f() {   var x;  for (var i = 0; i < 4; i++) {    x = obj.foo;  }  return x;};%PrepareFunctionForOptimization(f);".as_ptr());
    *SECURITY_CHECK_VALUE.p() = true;
    expect_int32(c"f()".as_ptr(), 907);
    *SECURITY_CHECK_VALUE.p() = false;
    {
        rt::object!(try_catch = TryCatch::construct(isolate));
        compile_run_str(c"f();".as_ptr());
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
    }
    // Test TurboFan.
    compile_run_str(c"%OptimizeFunctionOnNextCall(f);".as_ptr());
    *SECURITY_CHECK_VALUE.p() = true;
    expect_int32(c"f()".as_ptr(), 907);
    *SECURITY_CHECK_VALUE.p() = false;
    {
        rt::object!(try_catch = TryCatch::construct(isolate));
        compile_run_str(c"f();".as_ptr());
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
    }
}

pub static REGISTER_TEST_PROTOTYPE_GETTER_ACCESS_CHECK: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_prototype_getter_access_check() {
    CcTest::construct(
        REGISTER_TEST_PROTOTYPE_GETTER_ACCESS_CHECK.p(),
        Some(test_prototype_getter_access_check),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"PrototypeGetterAccessCheck".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROTOTYPE_GETTER_ACCESS_CHECK.p());
}

pub unsafe fn test_object_set_lazy_data_property() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = Object::make(isolate);
    check!(
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
            Local::<Value>::from_local_object(obj)
        )),
        c"env->Global()->Set(env.local(), v8_str(\"obj\"), obj).FromJust()"
    );
    // Despite getting the property multiple times, the getter should only be
    // called once and data property reads should continue to produce the same
    // value.
    *GETTER_CALL_COUNT.p() = 0;
    let mut result = Object::set_lazy_data_property(
        Local::<Object>::arrow(&raw const obj),
        LocalContext::local(env),
        Local::<Name>::from_local(v8_str(c"foo".as_ptr())),
        TestObjectSetLazyDataPropertyClosure::to_fn(&TestObjectSetLazyDataPropertyClosure { _empty: 0 }),
        Local::<Data>::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    check!(Maybe::<bool>::from_just(&raw const result), c"result.FromJust()");
    check_eq!(0, *GETTER_CALL_COUNT.p(), c"0 == getter_call_count");
    for _ in 0..2i32 {
        expect_int32(c"obj.foo".as_ptr(), 1);
        check_eq!(1, *GETTER_CALL_COUNT.p(), c"1 == getter_call_count");
    }
    // Setting should overwrite the data property.
    result = Object::set_lazy_data_property(
        Local::<Object>::arrow(&raw const obj),
        LocalContext::local(env),
        Local::<Name>::from_local(v8_str(c"bar".as_ptr())),
        TestObjectSetLazyDataPropertyClosure_2::to_fn(&TestObjectSetLazyDataPropertyClosure_2 { _empty: 0 }),
        Local::<Data>::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    check!(Maybe::<bool>::from_just(&raw const result), c"result.FromJust()");
    expect_int32(c"obj.bar = -1; obj.bar;".as_ptr(), -1);
}

pub static REGISTER_TEST_OBJECT_SET_LAZY_DATA_PROPERTY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_object_set_lazy_data_property() {
    CcTest::construct(
        REGISTER_TEST_OBJECT_SET_LAZY_DATA_PROPERTY.p(),
        Some(test_object_set_lazy_data_property),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"ObjectSetLazyDataProperty".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OBJECT_SET_LAZY_DATA_PROPERTY.p());
}

/// Despite getting the property multiple times, the getter should only be
/// called once and data property reads should continue to produce the same
/// value.
pub static GETTER_CALL_COUNT: rt::Global<i32> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestObjectSetLazyDataPropertyClosure {
    pub _empty: u8,
}

impl TestObjectSetLazyDataPropertyClosure {
    #[inline]
    pub unsafe fn __invoke(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        Self::call(std::ptr::null::<Self>(), name, info);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::__invoke(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        *GETTER_CALL_COUNT.p() = (*GETTER_CALL_COUNT.p()).wrapping_add(1);
        ReturnValue::<Value>::set_i32(
            &mut PropertyCallbackInfo::<Value>::get_return_value(info),
            *GETTER_CALL_COUNT.p(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestObjectSetLazyDataPropertyClosure_2 {
    pub _empty: u8,
}

impl TestObjectSetLazyDataPropertyClosure_2 {
    #[inline]
    pub unsafe fn __invoke(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        Self::call(std::ptr::null::<Self>(), name, info);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::__invoke(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        check!(false, c"false");
    }
}

pub unsafe fn test_global_object_set_lazy_data_property() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = Context::global(LocalContext::arrow(env));
    check!(
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
            Local::<Value>::from_local_object(obj)
        )),
        c"env->Global()->Set(env.local(), v8_str(\"obj\"), obj).FromJust()"
    );
    // Despite getting the property multiple times, the getter should only be
    // called once and data property reads should continue to produce the same
    // value.
    *TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY_GETTER_CALL_COUNT.p() = 0;
    let mut result = Object::set_lazy_data_property(
        Local::<Object>::arrow(&raw const obj),
        LocalContext::local(env),
        Local::<Name>::from_local(v8_str(c"foo".as_ptr())),
        TestGlobalObjectSetLazyDataPropertyClosure::to_fn(&TestGlobalObjectSetLazyDataPropertyClosure { _empty: 0 }),
        Local::<Data>::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    check!(Maybe::<bool>::from_just(&raw const result), c"result.FromJust()");
    check_eq!(0, *TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY_GETTER_CALL_COUNT.p(), c"0 == getter_call_count");
    for _ in 0..2i32 {
        expect_int32(c"obj.foo".as_ptr(), 1);
        check_eq!(1, *TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY_GETTER_CALL_COUNT.p(), c"1 == getter_call_count");
    }
    // Try with contextful access.
    *TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY_GETTER_CALL_COUNT.p() = 0;
    result = Object::set_lazy_data_property(
        Local::<Object>::arrow(&raw const obj),
        LocalContext::local(env),
        Local::<Name>::from_local(v8_str(c"foo2".as_ptr())),
        TestGlobalObjectSetLazyDataPropertyClosure_2::to_fn(&TestGlobalObjectSetLazyDataPropertyClosure_2 {
            _empty: 0,
        }),
        Local::<Data>::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    check!(Maybe::<bool>::from_just(&raw const result), c"result.FromJust()");
    check_eq!(0, *TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY_GETTER_CALL_COUNT.p(), c"0 == getter_call_count");
    for _ in 0..2i32 {
        expect_int32(c"var foo2; foo2".as_ptr(), 1);
        check_eq!(1, *TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY_GETTER_CALL_COUNT.p(), c"1 == getter_call_count");
    }
    // Setting should overwrite the data property.
    result = Object::set_lazy_data_property(
        Local::<Object>::arrow(&raw const obj),
        LocalContext::local(env),
        Local::<Name>::from_local(v8_str(c"bar".as_ptr())),
        TestGlobalObjectSetLazyDataPropertyClosure_3::to_fn(&TestGlobalObjectSetLazyDataPropertyClosure_3 {
            _empty: 0,
        }),
        Local::<Data>::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    check!(Maybe::<bool>::from_just(&raw const result), c"result.FromJust()");
    expect_int32(c"obj.bar = -1; obj.bar;".as_ptr(), -1);
    // Try with contextful access.
    result = Object::set_lazy_data_property(
        Local::<Object>::arrow(&raw const obj),
        LocalContext::local(env),
        Local::<Name>::from_local(v8_str(c"bar2".as_ptr())),
        TestGlobalObjectSetLazyDataPropertyClosure_4::to_fn(&TestGlobalObjectSetLazyDataPropertyClosure_4 {
            _empty: 0,
        }),
        Local::<Data>::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    check!(Maybe::<bool>::from_just(&raw const result), c"result.FromJust()");
    expect_int32(c"var bar2; bar2 = -11; bar2;".as_ptr(), -11);
}

pub static REGISTER_TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_global_object_set_lazy_data_property() {
    CcTest::construct(
        REGISTER_TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY.p(),
        Some(test_global_object_set_lazy_data_property),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"GlobalObjectSetLazyDataProperty".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY.p());
}

/// Despite getting the property multiple times, the getter should only be
/// called once and data property reads should continue to produce the same
/// value.
pub static TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY_GETTER_CALL_COUNT: rt::Global<i32> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestGlobalObjectSetLazyDataPropertyClosure {
    pub _empty: u8,
}

impl TestGlobalObjectSetLazyDataPropertyClosure {
    #[inline]
    pub unsafe fn __invoke(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        Self::call(std::ptr::null::<Self>(), name, info);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::__invoke(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        *TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY_GETTER_CALL_COUNT.p() =
            (*TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY_GETTER_CALL_COUNT.p()).wrapping_add(1);
        ReturnValue::<Value>::set_i32(
            &mut PropertyCallbackInfo::<Value>::get_return_value(info),
            *TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY_GETTER_CALL_COUNT.p(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestGlobalObjectSetLazyDataPropertyClosure_2 {
    pub _empty: u8,
}

impl TestGlobalObjectSetLazyDataPropertyClosure_2 {
    #[inline]
    pub unsafe fn __invoke(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        Self::call(std::ptr::null::<Self>(), name, info);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::__invoke(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        *TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY_GETTER_CALL_COUNT.p() =
            (*TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY_GETTER_CALL_COUNT.p()).wrapping_add(1);
        ReturnValue::<Value>::set_i32(
            &mut PropertyCallbackInfo::<Value>::get_return_value(info),
            *TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY_GETTER_CALL_COUNT.p(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestGlobalObjectSetLazyDataPropertyClosure_3 {
    pub _empty: u8,
}

impl TestGlobalObjectSetLazyDataPropertyClosure_3 {
    #[inline]
    pub unsafe fn __invoke(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        Self::call(std::ptr::null::<Self>(), name, info);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::__invoke(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        check!(false, c"false");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestGlobalObjectSetLazyDataPropertyClosure_4 {
    pub _empty: u8,
}

impl TestGlobalObjectSetLazyDataPropertyClosure_4 {
    #[inline]
    pub unsafe fn __invoke(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        Self::call(std::ptr::null::<Self>(), name, info);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::__invoke(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        check!(false, c"false");
    }
}

pub unsafe fn test_object_set_lazy_data_property_for_index_with_env(env: *mut LocalContext, obj: Local<Object>) {
    check!(
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
            Local::<Value>::from_local_object(obj)
        )),
        c"env->Global()->Set(env.local(), v8_str(\"obj\"), obj).FromJust()"
    );
    *TEST_OBJECT_SET_LAZY_DATA_PROPERTY_FOR_INDEX_GETTER_CALL_COUNT.p() = 0;
    let result = Object::set_lazy_data_property(
        Local::<Object>::arrow(&raw const obj),
        LocalContext::local(env),
        Local::<Name>::from_local(v8_str(c"1".as_ptr())),
        TestObjectSetLazyDataPropertyForIndexClosure::to_fn(&TestObjectSetLazyDataPropertyForIndexClosure {
            _empty: 0,
        }),
        Local::<Data>::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    check!(Maybe::<bool>::from_just(&raw const result), c"result.FromJust()");
    check_eq!(0, *TEST_OBJECT_SET_LAZY_DATA_PROPERTY_FOR_INDEX_GETTER_CALL_COUNT.p(), c"0 == getter_call_count");
    for _ in 0..2i32 {
        expect_int32(c"obj[1]".as_ptr(), 1);
        check_eq!(1, *TEST_OBJECT_SET_LAZY_DATA_PROPERTY_FOR_INDEX_GETTER_CALL_COUNT.p(), c"1 == getter_call_count");
    }
}

pub static TEST_OBJECT_SET_LAZY_DATA_PROPERTY_FOR_INDEX_GETTER_CALL_COUNT: rt::Global<i32> = rt::Global::zeroed();

impl TestObjectSetLazyDataPropertyForIndexClosure {
    #[inline]
    pub unsafe fn __invoke(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        Self::call(std::ptr::null::<Self>(), name, info);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::__invoke(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        *TEST_OBJECT_SET_LAZY_DATA_PROPERTY_FOR_INDEX_GETTER_CALL_COUNT.p() =
            (*TEST_OBJECT_SET_LAZY_DATA_PROPERTY_FOR_INDEX_GETTER_CALL_COUNT.p()).wrapping_add(1);
        ReturnValue::<Value>::set_i32(
            &mut PropertyCallbackInfo::<Value>::get_return_value(info),
            *TEST_OBJECT_SET_LAZY_DATA_PROPERTY_FOR_INDEX_GETTER_CALL_COUNT.p(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestObjectSetLazyDataPropertyForIndexClosure {
    pub _empty: u8,
}

pub unsafe fn test_object_set_lazy_data_property_for_index() {
    // Regression test for http://crbug.com/1136800.
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = Object::make(isolate);
    test_object_set_lazy_data_property_for_index_with_env(env, obj);
}

pub static REGISTER_TEST_OBJECT_SET_LAZY_DATA_PROPERTY_FOR_INDEX: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_object_set_lazy_data_property_for_index() {
    CcTest::construct(
        REGISTER_TEST_OBJECT_SET_LAZY_DATA_PROPERTY_FOR_INDEX.p(),
        Some(test_object_set_lazy_data_property_for_index),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"ObjectSetLazyDataPropertyForIndex".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OBJECT_SET_LAZY_DATA_PROPERTY_FOR_INDEX.p());
}

pub unsafe fn test_global_object_set_lazy_data_property_for_index() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    test_object_set_lazy_data_property_for_index_with_env(env, Context::global(LocalContext::arrow(env)));
}

pub static REGISTER_TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY_FOR_INDEX: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_global_object_set_lazy_data_property_for_index() {
    CcTest::construct(
        REGISTER_TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY_FOR_INDEX.p(),
        Some(test_global_object_set_lazy_data_property_for_index),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"GlobalObjectSetLazyDataPropertyForIndex".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_GLOBAL_OBJECT_SET_LAZY_DATA_PROPERTY_FOR_INDEX.p());
}

pub unsafe fn test_object_template_set_lazy_property_survives_ic() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Isolate::get_current_context(isolate);
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_lazy_data_property(
        Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
        Local::<Name>::from_local(v8_str(c"foo".as_ptr())),
        TestObjectTemplateSetLazyPropertySurvivesICClosure::to_fn(
            &TestObjectTemplateSetLazyPropertySurvivesICClosure { _empty: 0 },
        ),
        Local::<Data>::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    let f = compile_run_str(c"function f(obj) {  obj.foo;  obj.foo;};%PrepareFunctionForOptimization(f);f".as_ptr())
        .as_function();
    let mut obj = Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(
        &mut ObjectTemplate::new_instance(Local::<ObjectTemplate>::arrow(&raw const templ), context),
    ));
    MaybeLocal::<Value>::to_local_checked(&mut Function::call(
        Local::<Function>::arrow(&raw const f),
        context,
        Local::<Value>::from_local_object(Context::global(Local::<Context>::arrow(&raw const context))),
        1,
        &raw mut obj,
    ));
    check_eq!(*TEST_OBJECT_TEMPLATE_SET_LAZY_PROPERTY_SURVIVES_IC_GETTER_CALL_COUNT.p(), 1, c"getter_call_count == 1");
    obj = Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        context,
    )));
    MaybeLocal::<Value>::to_local_checked(&mut Function::call(
        Local::<Function>::arrow(&raw const f),
        context,
        Local::<Value>::from_local_object(Context::global(Local::<Context>::arrow(&raw const context))),
        1,
        &raw mut obj,
    ));
    check_eq!(*TEST_OBJECT_TEMPLATE_SET_LAZY_PROPERTY_SURVIVES_IC_GETTER_CALL_COUNT.p(), 2, c"getter_call_count == 2");
}

pub static REGISTER_TEST_OBJECT_TEMPLATE_SET_LAZY_PROPERTY_SURVIVES_IC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_object_template_set_lazy_property_survives_ic() {
    CcTest::construct(
        REGISTER_TEST_OBJECT_TEMPLATE_SET_LAZY_PROPERTY_SURVIVES_IC.p(),
        Some(test_object_template_set_lazy_property_survives_ic),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"ObjectTemplateSetLazyPropertySurvivesIC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OBJECT_TEMPLATE_SET_LAZY_PROPERTY_SURVIVES_IC.p());
}

pub static TEST_OBJECT_TEMPLATE_SET_LAZY_PROPERTY_SURVIVES_IC_GETTER_CALL_COUNT: rt::Global<i32> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestObjectTemplateSetLazyPropertySurvivesICClosure {
    pub _empty: u8,
}

impl TestObjectTemplateSetLazyPropertySurvivesICClosure {
    #[inline]
    pub unsafe fn __invoke(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        Self::call(std::ptr::null::<Self>(), name, info);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::__invoke(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        *TEST_OBJECT_TEMPLATE_SET_LAZY_PROPERTY_SURVIVES_IC_GETTER_CALL_COUNT.p() =
            (*TEST_OBJECT_TEMPLATE_SET_LAZY_PROPERTY_SURVIVES_IC_GETTER_CALL_COUNT.p()).wrapping_add(1);
        ReturnValue::<Value>::set_i32(
            &mut PropertyCallbackInfo::<Value>::get_return_value(info),
            *TEST_OBJECT_TEMPLATE_SET_LAZY_PROPERTY_SURVIVES_IC_GETTER_CALL_COUNT.p(),
        );
    }
}
