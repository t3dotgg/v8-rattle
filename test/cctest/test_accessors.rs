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
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo, ReturnValue};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_object::{None_, Object, side_effect_type};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{Boolean, Integer, Name, Number, Primitive, String_, Undefined, new_string_type};
use crate::include::v8_script::Script;
use crate::include::v8_template::{
    FunctionTemplate, Intercepted, NamedPropertyHandlerConfiguration, ObjectTemplate, Signature, Template,
    constructor_behavior, intercepted, property_handler_flags,
};
use crate::include::v8_value::Value;
use crate::src::api::api::{Utils, ValidateCallbackInfo_Value_PropertyCallbackInfo_Value_ref};
use crate::src::base::logging::{
    V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_5d25d, base_CmpEQImpl_T_T_424_88ed3,
    base_CmpEQImpl_T_T_424_8b9dd,
};
use crate::src::base::macros::Use;
use crate::src::execution::frames::{StackFrame, StackFrameIterator, StackFrameIteratorBase};
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::handles::handle_scope_implementer::kHandleBlockSize;
use crate::src::objects::code::Code;
use crate::src::objects::heap_object::IsJSGlobalProxy;
use crate::src::strings::string_stream::StringStream;
use crate::test_::cctest::cctest::{
    ApiTestFuzzer, CcTest, CompileRun, CompileRun_Local_Context_i8_ptr, ExpectInt32, LocalContext,
    RegisterThreadedTest, v8_compile, v8_num, v8_str,
};
use crate::test_::cctest::heap::heap_utils::InvokeMajorGC;

pub unsafe fn handle_property_Local_Name(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
    ApiTestFuzzer::Fuzz();
    ReturnValue::<Value>::Set_T::<Number>(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        v8_num(9e02),
    );
}

pub unsafe fn handle_property_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    handle_property_Local_Name(rt::same_bytes(p0), p1)
}

pub unsafe fn handle_property_2(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
    ApiTestFuzzer::Fuzz();
    ReturnValue::<Value>::Set_T::<Number>(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        v8_num(902.0),
    );
}

pub unsafe fn handle_property_2_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    handle_property_2(rt::same_bytes(p0), p1)
}

pub unsafe fn handle_property(info: *const FunctionCallbackInfo<Value>) {
    ApiTestFuzzer::Fuzz();
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, FunctionCallbackInfo::<Value>::Length(info));
    rt::check!(_cmp, V8_Fatal, c"0 == info.Length()");
    ReturnValue::<Value>::Set_T::<Number>(
        &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        v8_num(907.0),
    );
}

pub unsafe fn TestPropertyHandler() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let fun_templ = FunctionTemplate::New(
        isolate,
        None,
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
    Template::SetNativeDataProperty(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const fun_templ,
        ))) as *mut Template,
        Local::<Name>::new_T_373::<String_>(v8_str(c"foo".as_ptr())),
        Some(handle_property_plain),
        None,
        Local::<Data>::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    let getter_templ = FunctionTemplate::New(
        isolate,
        Some(handle_property),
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
    FunctionTemplate::SetLength(Local::<FunctionTemplate>::op_arrow(&raw const getter_templ), 0);
    Template::SetAccessorProperty(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const fun_templ,
        ))) as *mut Template,
        Local::<Name>::new_T_373::<String_>(v8_str(c"bar".as_ptr())),
        getter_templ,
        Local::<FunctionTemplate>::new(),
        None_,
    );
    Template::SetNativeDataProperty(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const fun_templ,
        ))) as *mut Template,
        Local::<Name>::new_T_373::<String_>(v8_str(c"instance_foo".as_ptr())),
        Some(handle_property_plain),
        None,
        Local::<Data>::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    Template::SetNativeDataProperty(
        Local::<FunctionTemplate>::op_arrow(&raw const fun_templ) as *mut Template,
        Local::<Name>::new_T_373::<String_>(v8_str(c"object_foo".as_ptr())),
        Some(handle_property_2_plain),
        None,
        Local::<Data>::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    let fun = MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
        Local::<FunctionTemplate>::op_arrow(&raw const fun_templ),
        LocalContext::local(env),
    ));
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
            LocalContext::local(env),
            Local::<Value>::new_T_373::<String_>(v8_str(c"Fun".as_ptr())),
            Local::<Value>::new_T_373::<Function>(fun)
        )),
        V8_Fatal,
        c"env->Global()->Set(env.local(), v8_str(\"Fun\"), fun).FromJust()"
    );
    // check function instance accessors
    let mut getter = v8_compile(c"var obj = new Fun(); obj.instance_foo;".as_ptr());
    for _ in 0..4i32 {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            900,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                    Local::<Script>::op_arrow(&raw const getter),
                    LocalContext::local(env),
                ))),
                LocalContext::local(env),
            )),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"900 == getter->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
        );
    }
    let mut setter = v8_compile(c"obj.instance_foo = 901;".as_ptr());
    for _ in 0..4i32 {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            901,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                    Local::<Script>::op_arrow(&raw const setter),
                    LocalContext::local(env),
                ))),
                LocalContext::local(env),
            )),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"901 == setter->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
        );
    }
    getter = v8_compile(c"obj.bar;".as_ptr());
    for _ in 0..4i32 {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            907,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                    Local::<Script>::op_arrow(&raw const getter),
                    LocalContext::local(env),
                ))),
                LocalContext::local(env),
            )),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"907 == getter->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
        );
    }
    setter = v8_compile(c"obj.bar = 908;".as_ptr());
    for _ in 0..4i32 {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            908,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                    Local::<Script>::op_arrow(&raw const setter),
                    LocalContext::local(env),
                ))),
                LocalContext::local(env),
            )),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"908 == setter->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
        );
    }
    // check function static accessors
    getter = v8_compile(c"Fun.object_foo;".as_ptr());
    for _ in 0..4i32 {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            902,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                    Local::<Script>::op_arrow(&raw const getter),
                    LocalContext::local(env),
                ))),
                LocalContext::local(env),
            )),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"902 == getter->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
        );
    }
    setter = v8_compile(c"Fun.object_foo = 903;".as_ptr());
    for _ in 0..4i32 {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            903,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                    Local::<Script>::op_arrow(&raw const setter),
                    LocalContext::local(env),
                ))),
                LocalContext::local(env),
            )),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"903 == setter->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
        );
    }
    // And now with null prototype.
    CompileRun_Local_Context_i8_ptr(LocalContext::local(env), c"obj.__proto__ = null;".as_ptr());
    getter = v8_compile(c"obj.bar;".as_ptr());
    for _ in 0..4i32 {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            907,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                    Local::<Script>::op_arrow(&raw const getter),
                    LocalContext::local(env),
                ))),
                LocalContext::local(env),
            )),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"907 == getter->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
        );
    }
    setter = v8_compile(c"obj.bar = 908;".as_ptr());
    for _ in 0..4i32 {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            908,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                    Local::<Script>::op_arrow(&raw const setter),
                    LocalContext::local(env),
                ))),
                LocalContext::local(env),
            )),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"908 == setter->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
        );
    }
}

pub static register_PropertyHandler: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_PropertyHandler() {
    RegisterThreadedTest::ctor(register_PropertyHandler.p(), Some(TestPropertyHandler), c"PropertyHandler".as_ptr());
}

pub static register_test_PropertyHandler: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_PropertyHandler() {
    CcTest::ctor(
        register_test_PropertyHandler.p(),
        Some(TestPropertyHandler),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"PropertyHandler".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_PropertyHandler.p());
}

/// This tag value has been picked arbitrarily between 0 and
/// V8_EXTERNAL_POINTER_TAG_COUNT.
pub const kIntPointerTag: u16 = 12;

pub unsafe fn GetIntValue_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    GetIntValue(rt::same_bytes(p0), p1)
}

pub unsafe fn GetIntValue(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
    ApiTestFuzzer::Fuzz();
    let value = External::Value(
        Local::<External>::op_arrow(
            &PropertyCallbackInfo::<Value>::DataV2::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kCallbackInfoIndex },
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            >(info)
            .v8_As_const_432_fa655::<External>(),
        ),
        kIntPointerTag,
    ) as *mut i32;
    ReturnValue::<Value>::Set_T::<Number>(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        v8_num(*value as f64),
    );
}

pub unsafe fn SetIntValue_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
    SetIntValue(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

pub unsafe fn SetIntValue(property: Local<Name>, value: Local<Value>, info: *const PropertyCallbackInfo<Boolean>) {
    let field = External::Value(
        Local::<External>::op_arrow(
            &PropertyCallbackInfo::<Boolean>::DataV2::<
                { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kCallbackInfoIndex },
                { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
            >(info)
            .v8_As_const_432_fa655::<External>(),
        ),
        kIntPointerTag,
    ) as *mut i32;
    *field = Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
        Local::<Value>::op_arrow(&raw const value),
        Isolate::GetCurrentContext(PropertyCallbackInfo::<Boolean>::GetIsolate::<
            { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
        >(info)),
    ));
}

pub static bar: rt::Global<i32> = rt::Global::zeroed();

pub static baz: rt::Global<i32> = rt::Global::zeroed();

pub static foo: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn TestGlobalVariableAccess() {
    *foo.p() = 0;
    *bar.p() = -4;
    *baz.p() = 10;
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = FunctionTemplate::New(
        isolate,
        None,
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
    Template::SetNativeDataProperty(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const templ,
        ))) as *mut Template,
        Local::<Name>::new_T_373::<String_>(v8_str(c"foo".as_ptr())),
        Some(GetIntValue_plain),
        Some(SetIntValue_plain),
        Local::<Data>::new_T_373::<External>(External::New(isolate, foo.p() as *mut rt::c_void, kIntPointerTag)),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    Template::SetNativeDataProperty(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const templ,
        ))) as *mut Template,
        Local::<Name>::new_T_373::<String_>(v8_str(c"bar".as_ptr())),
        Some(GetIntValue_plain),
        Some(SetIntValue_plain),
        Local::<Data>::new_T_373::<External>(External::New(isolate, bar.p() as *mut rt::c_void, kIntPointerTag)),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    Template::SetNativeDataProperty(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const templ,
        ))) as *mut Template,
        Local::<Name>::new_T_373::<String_>(v8_str(c"baz".as_ptr())),
        Some(GetIntValue_plain),
        Some(SetIntValue_plain),
        Local::<Data>::new_T_373::<External>(External::New(isolate, baz.p() as *mut rt::c_void, kIntPointerTag)),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const templ)),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&v8_compile(c"foo = (++bar) + baz".as_ptr())),
        LocalContext::local(env),
    ));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(-3, *bar.p());
    rt::check!(_cmp, V8_Fatal, c"-3 == bar");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(7, *foo.p());
    rt::check!(_cmp, V8_Fatal, c"7 == foo");
}

pub static register_GlobalVariableAccess: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_GlobalVariableAccess() {
    RegisterThreadedTest::ctor(
        register_GlobalVariableAccess.p(),
        Some(TestGlobalVariableAccess),
        c"GlobalVariableAccess".as_ptr(),
    );
}

pub static register_test_GlobalVariableAccess: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_GlobalVariableAccess() {
    CcTest::ctor(
        register_test_GlobalVariableAccess.p(),
        Some(TestGlobalVariableAccess),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"GlobalVariableAccess".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_GlobalVariableAccess.p());
}

pub static x_register: rt::Global<[i32; 2]> = rt::Global::zeroed();

pub static x_receiver_global: rt::Global<Global<Object>> = rt::Global::zeroed();

pub unsafe fn start_x_receiver_global() {
    rt::at_exit!(x_receiver_global.p());
}

pub static x_holder_global: rt::Global<Global<Object>> = rt::Global::zeroed();

pub unsafe fn start_x_holder_global() {
    rt::at_exit!(x_holder_global.p());
}

pub unsafe fn XGetter_FunctionCallbackInfo_Value(info: *const FunctionCallbackInfo<Value>, offset: i32) {
    ApiTestFuzzer::Fuzz();
    let isolate = CcTest::isolate();
    let _cmp = base_CmpEQImpl_T_T_424_5d25d::<Isolate>(
        isolate,
        FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info),
    );
    rt::check!(_cmp, V8_Fatal, c"isolate == info.GetIsolate()");
    ReturnValue::<Value>::Set_T::<Number>(
        &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        v8_num(*(x_register.p() as *mut i32).offset(offset as isize) as f64),
    );
}

pub unsafe fn XGetter_PropertyCallbackInfo_Value(info: *const PropertyCallbackInfo<Value>, offset: i32) {
    ApiTestFuzzer::Fuzz();
    let isolate = CcTest::isolate();
    let _cmp = base_CmpEQImpl_T_T_424_5d25d::<Isolate>(
        isolate,
        PropertyCallbackInfo::<Value>::GetIsolate::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info),
    );
    rt::check!(_cmp, V8_Fatal, c"isolate == info.GetIsolate()");
    ReturnValue::<Value>::Set_T::<Number>(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        v8_num(*(x_register.p() as *mut i32).offset(offset as isize) as f64),
    );
}

pub unsafe fn XGetter_Local_Name(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
    let isolate = PropertyCallbackInfo::<Value>::GetIsolate::<
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<Object>::op_arrow(&PersistentBase::<Object>::Get(
                x_holder_global.p() as *const PersistentBase<Object>,
                isolate
            )) as *const Value,
            Isolate::GetCurrentContext(isolate),
            Local::<Value>::new_T_373::<Object>(PropertyCallbackInfo::<Value>::Holder::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
            >(info))
        )),
        V8_Fatal,
        c"x_holder_global.Get(isolate) ->Equals(isolate->GetCurrentContext(), info.Holder()) .FromJust()"
    );
    XGetter_PropertyCallbackInfo_Value(info, 0);
}

pub unsafe fn XGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    XGetter_Local_Name(rt::same_bytes(p0), p1)
}

pub unsafe fn XGetter(info: *const FunctionCallbackInfo<Value>) {
    let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<Object>::op_arrow(&PersistentBase::<Object>::Get(
                x_receiver_global.p() as *const PersistentBase<Object>,
                isolate
            )) as *const Value,
            Isolate::GetCurrentContext(isolate),
            Local::<Value>::new_T_373::<Object>(FunctionCallbackInfo::<Value>::This::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
            >(info))
        )),
        V8_Fatal,
        c"x_receiver_global.Get(isolate) ->Equals(isolate->GetCurrentContext(), info.This()) .FromJust()"
    );
    XGetter_FunctionCallbackInfo_Value(info, 1);
}

pub unsafe fn GetHolder_PropertyCallbackInfo_Boolean(info: *const PropertyCallbackInfo<Boolean>) -> Local<Object> {
    PropertyCallbackInfo::<Boolean>::Holder::<
        { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kHolderIndex },
    >(info)
}

pub unsafe fn GetHolder_FunctionCallbackInfo_Value(info: *const FunctionCallbackInfo<Value>) -> Local<Object> {
    FunctionCallbackInfo::<Value>::This::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
    >(info)
}

pub unsafe fn XSetter_FunctionCallbackInfo_Value(
    value: Local<Value>,
    info: *const FunctionCallbackInfo<Value>,
    offset: i32,
) {
    let isolate = CcTest::isolate();
    let _cmp = base_CmpEQImpl_T_T_424_5d25d::<Isolate>(
        isolate,
        FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info),
    );
    rt::check!(_cmp, V8_Fatal, c"isolate == info.GetIsolate()");
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<Object>::op_arrow(&PersistentBase::<Object>::Get(
                x_holder_global.p() as *const PersistentBase<Object>,
                isolate
            )) as *const Value,
            Isolate::GetCurrentContext(isolate),
            Local::<Value>::new_T_373::<Object>(GetHolder_FunctionCallbackInfo_Value(info))
        )),
        V8_Fatal,
        c"x_holder_global.Get(isolate) ->Equals(isolate->GetCurrentContext(), GetHolder(info)) .FromJust()"
    );
    *(x_register.p() as *mut i32).offset(offset as isize) = Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
        Local::<Value>::op_arrow(&raw const value),
        Isolate::GetCurrentContext(isolate),
    ));
}

pub unsafe fn XSetter_PropertyCallbackInfo_Boolean(
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
    offset: i32,
) {
    let isolate = CcTest::isolate();
    let _cmp = base_CmpEQImpl_T_T_424_5d25d::<Isolate>(
        isolate,
        PropertyCallbackInfo::<Boolean>::GetIsolate::<
            { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
        >(info),
    );
    rt::check!(_cmp, V8_Fatal, c"isolate == info.GetIsolate()");
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<Object>::op_arrow(&PersistentBase::<Object>::Get(
                x_holder_global.p() as *const PersistentBase<Object>,
                isolate
            )) as *const Value,
            Isolate::GetCurrentContext(isolate),
            Local::<Value>::new_T_373::<Object>(GetHolder_PropertyCallbackInfo_Boolean(info))
        )),
        V8_Fatal,
        c"x_holder_global.Get(isolate) ->Equals(isolate->GetCurrentContext(), GetHolder(info)) .FromJust()"
    );
    *(x_register.p() as *mut i32).offset(offset as isize) = Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
        Local::<Value>::op_arrow(&raw const value),
        Isolate::GetCurrentContext(isolate),
    ));
}

pub unsafe fn XSetter_Local_Name(name: Local<Name>, value: Local<Value>, info: *const PropertyCallbackInfo<Boolean>) {
    XSetter_PropertyCallbackInfo_Boolean(value, info, 0);
}

pub unsafe fn XSetter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
    XSetter_Local_Name(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

pub unsafe fn XSetter(info: *const FunctionCallbackInfo<Value>) {
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, FunctionCallbackInfo::<Value>::Length(info));
    rt::check!(_cmp, V8_Fatal, c"1 == info.Length()");
    XSetter_FunctionCallbackInfo_Value(
        FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0),
        info,
        1,
    );
    ReturnValue::<Value>::Set_T::<Number>(
        &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        v8_num(-1.0),
    );
}

pub unsafe fn TestAccessorIC() {
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    let isolate = LocalContext::isolate(context);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::SetNativeDataProperty(
        Local::<ObjectTemplate>::op_arrow(&raw const obj) as *mut Template,
        Local::<Name>::new_T_373::<String_>(v8_str(c"x0".as_ptr())),
        Some(XGetter_plain),
        Some(XSetter_plain),
        Local::<Data>::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    Template::SetAccessorProperty(
        Local::<ObjectTemplate>::op_arrow(&raw const obj) as *mut Template,
        Local::<Name>::new_T_373::<String_>(v8_str(c"x1".as_ptr())),
        FunctionTemplate::New(
            isolate,
            Some(XGetter),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        ),
        FunctionTemplate::New(
            isolate,
            Some(XSetter),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        ),
        None_,
    );
    let x_holder = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
        Local::<ObjectTemplate>::op_arrow(&raw const obj),
        LocalContext::local(context),
    ));
    PersistentBase::<Object>::v8_Reset_Isolate_ptr_T_465_379b9(
        x_holder_global.p() as *mut PersistentBase<Object>,
        isolate,
        &raw const x_holder,
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
            LocalContext::local(context),
            Local::<Value>::new_T_373::<String_>(v8_str(c"holder".as_ptr())),
            Local::<Value>::new_T_373::<Object>(x_holder)
        )),
        V8_Fatal,
        c"context->Global() ->Set(context.local(), v8_str(\"holder\"), x_holder) .FromJust()"
    );
    let x_receiver = Object::New(isolate);
    PersistentBase::<Object>::v8_Reset_Isolate_ptr_T_465_379b9(
        x_receiver_global.p() as *mut PersistentBase<Object>,
        isolate,
        &raw const x_receiver,
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
            LocalContext::local(context),
            Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
            Local::<Value>::new_T_373::<Object>(x_receiver)
        )),
        V8_Fatal,
        c"context->Global() ->Set(context.local(), v8_str(\"obj\"), x_receiver) .FromJust()"
    );
    let array = Local::<Array>::v8_Cast_T_416_d5435::<Value>(CompileRun(c"obj.__proto__ = holder;var result = [];var key_0 = 'x0';var key_1 = 'x1';for (var j = 0; j < 10; j++) {  var i = 4*j;  result.push(holder.x0 = i);  result.push(obj.x0);  result.push(holder.x1 = i + 1);  result.push(obj.x1);  result.push(holder[key_0] = i + 2);  result.push(obj[key_0]);  result.push(holder[key_1] = i + 3);  result.push(obj[key_1]);}result".as_ptr()));
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(80, Array::Length(Local::<Array>::op_arrow(&raw const array)));
    rt::check!(_cmp, V8_Fatal, c"80u == array->Length()");
    for i in 0..80i32 {
        let entry = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Array>::op_arrow(&raw const array) as *mut Object,
            LocalContext::local(context),
            Local::<Value>::new_T_373::<Integer>(Integer::New(isolate, i)),
        ));
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
                Local::<Integer>::op_arrow(&Integer::New(isolate, i / 2)) as *const Value,
                LocalContext::local(context),
                entry
            )),
            V8_Fatal,
            c"v8::Integer::New(isolate, i / 2) ->Equals(context.local(), entry) .FromJust()"
        );
    }
    PersistentBase::<Object>::Reset(x_holder_global.p() as *mut PersistentBase<Object>);
    PersistentBase::<Object>::Reset(x_receiver_global.p() as *mut PersistentBase<Object>);
}

pub static register_AccessorIC: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_AccessorIC() {
    RegisterThreadedTest::ctor(register_AccessorIC.p(), Some(TestAccessorIC), c"AccessorIC".as_ptr());
}

pub static register_test_AccessorIC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_AccessorIC() {
    CcTest::ctor(
        register_test_AccessorIC.p(),
        Some(TestAccessorIC),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"AccessorIC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_AccessorIC.p());
}

pub unsafe fn HandleAllocatingGetter<const C: i32>(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
    ApiTestFuzzer::Fuzz();
    for _ in 0..C {
        let unused_tmp_array_for_use_macro: [Use; 1] =
            [Use::new::<Local<String_>>(&mut String_::NewFromUtf8Literal_i8_array_ref::<4, 4>(
                PropertyCallbackInfo::<Value>::GetIsolate::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"foo".as_ptr() as *const [i8; 4],
                new_string_type::kNormal,
            ))];
    }
    ReturnValue::<Value>::Set_T::<String_>(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        String_::NewFromUtf8Literal_i8_array_ref::<4, 4>(
            PropertyCallbackInfo::<Value>::GetIsolate::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            c"foo".as_ptr() as *const [i8; 4],
            new_string_type::kNormal,
        ),
    );
}

pub unsafe fn HandleAllocatingGetter_1024_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    HandleAllocatingGetter::<1024>(rt::same_bytes(p0), p1)
}

pub unsafe fn HandleAllocatingGetter_1_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    HandleAllocatingGetter::<1>(rt::same_bytes(p0), p1)
}

pub unsafe fn TestHandleScopePop() {
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    let isolate = LocalContext::isolate(context);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::SetNativeDataProperty(
        Local::<ObjectTemplate>::op_arrow(&raw const obj) as *mut Template,
        Local::<Name>::new_T_373::<String_>(v8_str(c"one".as_ptr())),
        Some(HandleAllocatingGetter_1_plain),
        None,
        Local::<Data>::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    Template::SetNativeDataProperty(
        Local::<ObjectTemplate>::op_arrow(&raw const obj) as *mut Template,
        Local::<Name>::new_T_373::<String_>(v8_str(c"many".as_ptr())),
        Some(HandleAllocatingGetter_1024_plain),
        None,
        Local::<Data>::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    let inst = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
        Local::<ObjectTemplate>::op_arrow(&raw const obj),
        LocalContext::local(context),
    ));
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
            LocalContext::local(context),
            Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
            Local::<Value>::new_T_373::<Object>(inst)
        )),
        V8_Fatal,
        c"context->Global()->Set(context.local(), v8_str(\"obj\"), inst).FromJust()"
    );
    let count_before = crate::src::handles::handles::HandleScope::NumberOfHandles(
        isolate as *mut crate::src::execution::isolate::Isolate,
    );
    {
        let _inner_scope = rt::scoped(HandleScope::new(isolate));
        CompileRun(c"for (var i = 0; i < 1000; i++) {  obj.one;  obj.many;}".as_ptr());
    }
    let count_after = crate::src::handles::handles::HandleScope::NumberOfHandles(
        isolate as *mut crate::src::execution::isolate::Isolate,
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(count_before, count_after);
    rt::check!(_cmp, V8_Fatal, c"count_before == count_after");
}

pub static register_HandleScopePop: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_HandleScopePop() {
    RegisterThreadedTest::ctor(register_HandleScopePop.p(), Some(TestHandleScopePop), c"HandleScopePop".as_ptr());
}

pub static register_test_HandleScopePop: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HandleScopePop() {
    CcTest::ctor(
        register_test_HandleScopePop.p(),
        Some(TestHandleScopePop),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"HandleScopePop".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_HandleScopePop.p());
}

pub unsafe fn CheckAccessorArgsCorrect(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
    ValidateCallbackInfo_Value_PropertyCallbackInfo_Value_ref(info);
    rt::check!(
        PropertyCallbackInfo::<Value>::GetIsolate::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info)
            == CcTest::isolate(),
        V8_Fatal,
        c"info.GetIsolate() == CcTest::isolate()"
    );
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(Local::<Value>::op_arrow(&PropertyCallbackInfo::<Value>::DataV2::<{ PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kCallbackInfoIndex }, { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex }>(info).v8_As_const_432_fa655::<Value>()), Isolate::GetCurrentContext(PropertyCallbackInfo::<Value>::GetIsolate::<{ PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex }>(info)), Local::<Value>::new_T_373::<String_>(v8_str(c"data".as_ptr())))), V8_Fatal, c"info.DataV2() .As<v8::Value>() ->Equals(info.GetIsolate()->GetCurrentContext(), v8_str(\"data\")) .FromJust()");
    ApiTestFuzzer::Fuzz();
    rt::check!(
        PropertyCallbackInfo::<Value>::GetIsolate::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info)
            == CcTest::isolate(),
        V8_Fatal,
        c"info.GetIsolate() == CcTest::isolate()"
    );
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(Local::<Value>::op_arrow(&PropertyCallbackInfo::<Value>::DataV2::<{ PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kCallbackInfoIndex }, { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex }>(info).v8_As_const_432_fa655::<Value>()), Isolate::GetCurrentContext(PropertyCallbackInfo::<Value>::GetIsolate::<{ PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex }>(info)), Local::<Value>::new_T_373::<String_>(v8_str(c"data".as_ptr())))), V8_Fatal, c"info.DataV2() .As<v8::Value>() ->Equals(info.GetIsolate()->GetCurrentContext(), v8_str(\"data\")) .FromJust()");
    rt::check!(
        PropertyCallbackInfo::<Value>::GetIsolate::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info)
            == CcTest::isolate(),
        V8_Fatal,
        c"info.GetIsolate() == CcTest::isolate()"
    );
    InvokeMajorGC(CcTest::heap());
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(Local::<Value>::op_arrow(&PropertyCallbackInfo::<Value>::DataV2::<{ PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kCallbackInfoIndex }, { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex }>(info).v8_As_const_432_fa655::<Value>()), Isolate::GetCurrentContext(PropertyCallbackInfo::<Value>::GetIsolate::<{ PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex }>(info)), Local::<Value>::new_T_373::<String_>(v8_str(c"data".as_ptr())))), V8_Fatal, c"info.DataV2() .As<v8::Value>() ->Equals(info.GetIsolate()->GetCurrentContext(), v8_str(\"data\")) .FromJust()");
    ReturnValue::<Value>::Set_i32(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        17,
    );
}

pub unsafe fn CheckAccessorArgsCorrect_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    CheckAccessorArgsCorrect(rt::same_bytes(p0), p1)
}

pub unsafe fn TestDirectCall() {
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    let isolate = LocalContext::isolate(context);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::SetNativeDataProperty(
        Local::<ObjectTemplate>::op_arrow(&raw const obj) as *mut Template,
        Local::<Name>::new_T_373::<String_>(v8_str(c"xxx".as_ptr())),
        Some(CheckAccessorArgsCorrect_plain),
        None,
        Local::<Data>::new_T_373::<String_>(v8_str(c"data".as_ptr())),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    let inst = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
        Local::<ObjectTemplate>::op_arrow(&raw const obj),
        LocalContext::local(context),
    ));
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
            LocalContext::local(context),
            Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
            Local::<Value>::new_T_373::<Object>(inst)
        )),
        V8_Fatal,
        c"context->Global()->Set(context.local(), v8_str(\"obj\"), inst).FromJust()"
    );
    let scr = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
        LocalContext::local(context),
        v8_str(c"obj.xxx".as_ptr()),
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    for _ in 0..10i32 {
        let result = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
            Local::<Script>::op_arrow(&raw const scr),
            LocalContext::local(context),
        ));
        rt::check!(!result.base.base.IsEmpty(), V8_Fatal, c"!result.IsEmpty()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            17,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const result),
                LocalContext::local(context),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"17 == result->Int32Value(context.local()).FromJust()");
    }
}

pub static register_DirectCall: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_DirectCall() {
    RegisterThreadedTest::ctor(register_DirectCall.p(), Some(TestDirectCall), c"DirectCall".as_ptr());
}

pub static register_test_DirectCall: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_DirectCall() {
    CcTest::ctor(
        register_test_DirectCall.p(),
        Some(TestDirectCall),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"DirectCall".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_DirectCall.p());
}

pub unsafe fn EmptyGetter(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
    CheckAccessorArgsCorrect(name, info);
    ApiTestFuzzer::Fuzz();
    CheckAccessorArgsCorrect(name, info);
    ReturnValue::<Value>::Set_T::<Value>(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        Local::<Value>::new(),
    );
}

pub unsafe fn EmptyGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    EmptyGetter(rt::same_bytes(p0), p1)
}

pub unsafe fn TestEmptyResult() {
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    let isolate = LocalContext::isolate(context);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::SetNativeDataProperty(
        Local::<ObjectTemplate>::op_arrow(&raw const obj) as *mut Template,
        Local::<Name>::new_T_373::<String_>(v8_str(c"xxx".as_ptr())),
        Some(EmptyGetter_plain),
        None,
        Local::<Data>::new_T_373::<String_>(v8_str(c"data".as_ptr())),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    let inst = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
        Local::<ObjectTemplate>::op_arrow(&raw const obj),
        LocalContext::local(context),
    ));
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
            LocalContext::local(context),
            Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
            Local::<Value>::new_T_373::<Object>(inst)
        )),
        V8_Fatal,
        c"context->Global()->Set(context.local(), v8_str(\"obj\"), inst).FromJust()"
    );
    let scr = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
        LocalContext::local(context),
        v8_str(c"obj.xxx".as_ptr()),
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    for _ in 0..10i32 {
        let result = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
            Local::<Script>::op_arrow(&raw const scr),
            LocalContext::local(context),
        ));
        rt::check!(
            Local::<Value>::op_eq::<Primitive>(&raw const result, &Undefined(isolate)),
            V8_Fatal,
            c"result == v8::Undefined(isolate)"
        );
    }
}

pub static register_EmptyResult: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_EmptyResult() {
    RegisterThreadedTest::ctor(register_EmptyResult.p(), Some(TestEmptyResult), c"EmptyResult".as_ptr());
}

pub static register_test_EmptyResult: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_EmptyResult() {
    CcTest::ctor(
        register_test_EmptyResult.p(),
        Some(TestEmptyResult),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"EmptyResult".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_EmptyResult.p());
}

pub unsafe fn TestNoReuseRegress() {
    // Check that the IC generated for the one test doesn't get reused
    // for the other.
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    {
        let obj = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
        Template::SetNativeDataProperty(
            Local::<ObjectTemplate>::op_arrow(&raw const obj) as *mut Template,
            Local::<Name>::new_T_373::<String_>(v8_str(c"xxx".as_ptr())),
            Some(EmptyGetter_plain),
            None,
            Local::<Data>::new_T_373::<String_>(v8_str(c"data".as_ptr())),
            None_,
            side_effect_type::kHasSideEffect,
            side_effect_type::kHasSideEffect,
        );
        rt::local!(context, LocalContext);
        LocalContext::ctor(
            context,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new(),
        );
        let _context = rt::guard(context);
        let inst = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const obj),
            LocalContext::local(context),
        ));
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
                LocalContext::local(context),
                Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
                Local::<Value>::new_T_373::<Object>(inst)
            )),
            V8_Fatal,
            c"context->Global() ->Set(context.local(), v8_str(\"obj\"), inst) .FromJust()"
        );
        let scr = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
            LocalContext::local(context),
            v8_str(c"obj.xxx".as_ptr()),
            std::ptr::null_mut::<ScriptOrigin>(),
        ));
        for _ in 0..2i32 {
            let result = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&raw const scr),
                LocalContext::local(context),
            ));
            rt::check!(
                Local::<Value>::op_eq::<Primitive>(&raw const result, &Undefined(isolate)),
                V8_Fatal,
                c"result == v8::Undefined(isolate)"
            );
        }
    }
    {
        let obj = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
        Template::SetNativeDataProperty(
            Local::<ObjectTemplate>::op_arrow(&raw const obj) as *mut Template,
            Local::<Name>::new_T_373::<String_>(v8_str(c"xxx".as_ptr())),
            Some(CheckAccessorArgsCorrect_plain),
            None,
            Local::<Data>::new_T_373::<String_>(v8_str(c"data".as_ptr())),
            None_,
            side_effect_type::kHasSideEffect,
            side_effect_type::kHasSideEffect,
        );
        rt::local!(context, LocalContext);
        LocalContext::ctor(
            context,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new(),
        );
        let _context_2 = rt::guard(context);
        let inst = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const obj),
            LocalContext::local(context),
        ));
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
                LocalContext::local(context),
                Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
                Local::<Value>::new_T_373::<Object>(inst)
            )),
            V8_Fatal,
            c"context->Global() ->Set(context.local(), v8_str(\"obj\"), inst) .FromJust()"
        );
        let scr = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
            LocalContext::local(context),
            v8_str(c"obj.xxx".as_ptr()),
            std::ptr::null_mut::<ScriptOrigin>(),
        ));
        for _ in 0..10i32 {
            let result = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&raw const scr),
                LocalContext::local(context),
            ));
            rt::check!(!result.base.base.IsEmpty(), V8_Fatal, c"!result.IsEmpty()");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                17,
                Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                    Local::<Value>::op_arrow(&raw const result),
                    LocalContext::local(context),
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"17 == result->Int32Value(context.local()).FromJust()");
        }
    }
}

pub static register_NoReuseRegress: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_NoReuseRegress() {
    RegisterThreadedTest::ctor(register_NoReuseRegress.p(), Some(TestNoReuseRegress), c"NoReuseRegress".as_ptr());
}

pub static register_test_NoReuseRegress: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NoReuseRegress() {
    CcTest::ctor(
        register_test_NoReuseRegress.p(),
        Some(TestNoReuseRegress),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"NoReuseRegress".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_NoReuseRegress.p());
}

pub unsafe fn ThrowingGetAccessor(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
    ApiTestFuzzer::Fuzz();
    Isolate::ThrowException(
        PropertyCallbackInfo::<Value>::GetIsolate::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info),
        Local::<Value>::new_T_373::<String_>(v8_str(c"g".as_ptr())),
    );
}

pub unsafe fn ThrowingGetAccessor_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    ThrowingGetAccessor(rt::same_bytes(p0), p1)
}

pub unsafe fn ThrowingSetAccessor(name: Local<Name>, value: Local<Value>, info: *const PropertyCallbackInfo<Boolean>) {
    Isolate::ThrowException(
        PropertyCallbackInfo::<Boolean>::GetIsolate::<
            { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
        >(info),
        value,
    );
}

pub unsafe fn ThrowingSetAccessor_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
    ThrowingSetAccessor(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

pub unsafe fn TestRegress1054726() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::SetNativeDataProperty(
        Local::<ObjectTemplate>::op_arrow(&raw const obj) as *mut Template,
        Local::<Name>::new_T_373::<String_>(v8_str(c"x".as_ptr())),
        Some(ThrowingGetAccessor_plain),
        Some(ThrowingSetAccessor_plain),
        Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))), LocalContext::local(env), Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())), Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(Local::<ObjectTemplate>::op_arrow(&raw const obj), LocalContext::local(env)))))), V8_Fatal, c"env->Global() ->Set(env.local(), v8_str(\"obj\"), obj->NewInstance(env.local()).ToLocalChecked()) .FromJust()");
    // Use the throwing property setter/getter in a loop to force
    // the accessor ICs to be initialized.
    let mut result = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
            LocalContext::local(env),
            v8_str(
                c"var result = '';for (var i = 0; i < 5; i++) {  try { obj.x; } catch (e) { result += e; }}; result"
                    .as_ptr(),
            ),
            std::ptr::null_mut::<ScriptOrigin>(),
        ))),
        LocalContext::local(env),
    ));
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<String_>::op_arrow(&v8_str(c"ggggg".as_ptr())) as *const Value,
            LocalContext::local(env),
            result
        )),
        V8_Fatal,
        c"v8_str(\"ggggg\")->Equals(env.local(), result).FromJust()"
    );
    result = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(Local::<Script>::op_arrow(&MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(LocalContext::local(env), v8_str(c"var result = '';for (var i = 0; i < 5; i++) {  try { obj.x = i; } catch (e) { result += e; }}; result".as_ptr()), std::ptr::null_mut::<ScriptOrigin>()))), LocalContext::local(env)));
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<String_>::op_arrow(&v8_str(c"01234".as_ptr())) as *const Value,
            LocalContext::local(env),
            result
        )),
        V8_Fatal,
        c"v8_str(\"01234\")->Equals(env.local(), result).FromJust()"
    );
}

pub static register_Regress1054726: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_Regress1054726() {
    RegisterThreadedTest::ctor(register_Regress1054726.p(), Some(TestRegress1054726), c"Regress1054726".as_ptr());
}

pub static register_test_Regress1054726: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_Regress1054726() {
    CcTest::ctor(
        register_test_Regress1054726.p(),
        Some(TestRegress1054726),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"Regress1054726".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_Regress1054726.p());
}

pub unsafe fn AllocGetter(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
    ApiTestFuzzer::Fuzz();
    ReturnValue::<Value>::Set_T::<Array>(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        Array::New(
            PropertyCallbackInfo::<Value>::GetIsolate::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            1000,
        ),
    );
}

pub unsafe fn AllocGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    AllocGetter(rt::same_bytes(p0), p1)
}

pub unsafe fn TestGc() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::SetNativeDataProperty(
        Local::<ObjectTemplate>::op_arrow(&raw const obj) as *mut Template,
        Local::<Name>::new_T_373::<String_>(v8_str(c"xxx".as_ptr())),
        Some(AllocGetter_plain),
        None,
        Local::<Data>::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))), LocalContext::local(env), Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())), Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(Local::<ObjectTemplate>::op_arrow(&raw const obj), LocalContext::local(env)))))), V8_Fatal, c"env->Global() ->Set(env.local(), v8_str(\"obj\"), obj->NewInstance(env.local()).ToLocalChecked()) .FromJust()");
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(Local::<Script>::op_arrow(&MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(LocalContext::local(env), v8_str(c"var last = [];for (var i = 0; i < 2048; i++) {  var result = obj.xxx;  result[0] = last;  last = result;}".as_ptr()), std::ptr::null_mut::<ScriptOrigin>()))), LocalContext::local(env)));
}

pub static register_Gc: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_Gc() { RegisterThreadedTest::ctor(register_Gc.p(), Some(TestGc), c"Gc".as_ptr()); }

pub static register_test_Gc: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_Gc() {
    CcTest::ctor(
        register_test_Gc.p(),
        Some(TestGc),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"Gc".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_Gc.p());
}

pub unsafe fn StackCheck(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
    let isolate = PropertyCallbackInfo::<Value>::GetIsolate::<
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
    >(info) as *mut crate::src::execution::isolate::Isolate;
    rt::local!(iter, StackFrameIterator);
    StackFrameIterator::ctor(iter, isolate);
    let mut i: i32 = 0;
    while !StackFrameIteratorBase::done(iter as *const StackFrameIteratorBase) {
        let frame = StackFrameIterator::frame(iter);
        if i == 0 {
            // The topmost frame could be either EXIT frame in case the callback
            // was called from IC miss or API_NAMED_ACCESSOR_EXIT in case the callback
            // was called via CallApiGetter builtin.
            rt::check!(
                StackFrame::is_exit(frame) || StackFrame::is_api_named_accessor_exit(frame),
                V8_Fatal,
                c"frame->is_exit() || frame->is_api_named_accessor_exit()"
            );
        }
        let code = StackFrame::LookupCode(frame);
        rt::check!(
            Code::contains(code.op_arrow(), isolate, StackFrame::pc(frame)),
            V8_Fatal,
            c"code->contains(isolate, frame->pc())"
        );
        StackFrameIterator::Advance(iter);
        i = i.wrapping_add(1);
    }
}

pub unsafe fn StackCheck_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) { StackCheck(rt::same_bytes(p0), p1) }

pub unsafe fn TestStackIteration() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    StringStream::ClearMentionedObjectCache(isolate as *mut crate::src::execution::isolate::Isolate);
    Template::SetNativeDataProperty(
        Local::<ObjectTemplate>::op_arrow(&raw const obj) as *mut Template,
        Local::<Name>::new_T_373::<String_>(v8_str(c"xxx".as_ptr())),
        Some(StackCheck_plain),
        None,
        Local::<Data>::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))), LocalContext::local(env), Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())), Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(Local::<ObjectTemplate>::op_arrow(&raw const obj), LocalContext::local(env)))))), V8_Fatal, c"env->Global() ->Set(env.local(), v8_str(\"obj\"), obj->NewInstance(env.local()).ToLocalChecked()) .FromJust()");
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
            LocalContext::local(env),
            v8_str(c"function foo() {  return obj.xxx;}for (var i = 0; i < 100; i++) {  foo();}".as_ptr()),
            std::ptr::null_mut::<ScriptOrigin>(),
        ))),
        LocalContext::local(env),
    ));
}

pub static register_StackIteration: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_StackIteration() {
    RegisterThreadedTest::ctor(register_StackIteration.p(), Some(TestStackIteration), c"StackIteration".as_ptr());
}

pub static register_test_StackIteration: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_StackIteration() {
    CcTest::ctor(
        register_test_StackIteration.p(),
        Some(TestStackIteration),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"StackIteration".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_StackIteration.p());
}

pub unsafe fn AllocateHandles(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
    for _ in 0..kHandleBlockSize + 1 {
        Local::<Value>::v8_New_Isolate_ptr_T_bdcdd(
            PropertyCallbackInfo::<Value>::GetIsolate::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            Local::<Value>::new_T_373::<Name>(name),
        );
    }
    ReturnValue::<Value>::Set_T::<Integer>(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        Integer::New(
            PropertyCallbackInfo::<Value>::GetIsolate::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            100,
        ),
    );
}

pub unsafe fn AllocateHandles_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    AllocateHandles(rt::same_bytes(p0), p1)
}

pub unsafe fn TestHandleScopeSegment() {
    // Check that we can return values past popping of handle scope
    // segments.
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::SetNativeDataProperty(
        Local::<ObjectTemplate>::op_arrow(&raw const obj) as *mut Template,
        Local::<Name>::new_T_373::<String_>(v8_str(c"xxx".as_ptr())),
        Some(AllocateHandles_plain),
        None,
        Local::<Data>::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))), LocalContext::local(env), Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())), Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(Local::<ObjectTemplate>::op_arrow(&raw const obj), LocalContext::local(env)))))), V8_Fatal, c"env->Global() ->Set(env.local(), v8_str(\"obj\"), obj->NewInstance(env.local()).ToLocalChecked()) .FromJust()");
    let result = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
            LocalContext::local(env),
            v8_str(c"var result;for (var i = 0; i < 4; i++)  result = obj.xxx;result;".as_ptr()),
            std::ptr::null_mut::<ScriptOrigin>(),
        ))),
        LocalContext::local(env),
    ));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        100,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&raw const result),
            LocalContext::local(env),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"100 == result->Int32Value(env.local()).FromJust()");
}

pub static register_HandleScopeSegment: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_HandleScopeSegment() {
    RegisterThreadedTest::ctor(
        register_HandleScopeSegment.p(),
        Some(TestHandleScopeSegment),
        c"HandleScopeSegment".as_ptr(),
    );
}

pub static register_test_HandleScopeSegment: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HandleScopeSegment() {
    CcTest::ctor(
        register_test_HandleScopeSegment.p(),
        Some(TestHandleScopeSegment),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"HandleScopeSegment".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_HandleScopeSegment.p());
}

pub unsafe fn JSONStringifyEnumerator(info: *const PropertyCallbackInfo<Array>) {
    let array = Array::New(
        PropertyCallbackInfo::<Array>::GetIsolate::<
            { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
        >(info),
        1,
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set(
            Local::<Array>::op_arrow(&raw const array) as *mut Object,
            Isolate::GetCurrentContext(PropertyCallbackInfo::<Array>::GetIsolate::<
                { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
            >(info)),
            0,
            Local::<Value>::new_T_373::<String_>(v8_str(c"regress".as_ptr()))
        )),
        V8_Fatal,
        c"array->Set(info.GetIsolate()->GetCurrentContext(), 0, v8_str(\"regress\")) .FromJust()"
    );
    ReturnValue::<Array>::Set_T::<Array>(
        &mut PropertyCallbackInfo::<Array>::GetReturnValue::<
            { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kReturnValueIndex },
        >(info),
        array,
    );
}

pub unsafe fn JSONStringifyGetter(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    ReturnValue::<Value>::Set_T::<String_>(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        v8_str(c"crbug-161028".as_ptr()),
    );
    intercepted::kYes
}

pub unsafe fn JSONStringifyGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    JSONStringifyGetter(rt::same_bytes(p0), p1)
}

pub unsafe fn TestJSONStringifyNamedInterceptorObject() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const obj),
        &NamedPropertyHandlerConfiguration::new(
            Some(JSONStringifyGetter_plain),
            None,
            None,
            None,
            Some(JSONStringifyEnumerator),
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))), LocalContext::local(env), Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())), Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(Local::<ObjectTemplate>::op_arrow(&raw const obj), LocalContext::local(env)))))), V8_Fatal, c"env->Global() ->Set(env.local(), v8_str(\"obj\"), obj->NewInstance(env.local()).ToLocalChecked()) .FromJust()");
    let expected = v8_str(c"{\"regress\":\"crbug-161028\"}".as_ptr());
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<Value>::op_arrow(&CompileRun(c"JSON.stringify(obj)".as_ptr())),
            LocalContext::local(env),
            Local::<Value>::new_T_373::<String_>(expected)
        )),
        V8_Fatal,
        c"CompileRun(\"JSON.stringify(obj)\") ->Equals(env.local(), expected) .FromJust()"
    );
}

pub static register_JSONStringifyNamedInterceptorObject: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_JSONStringifyNamedInterceptorObject() {
    RegisterThreadedTest::ctor(
        register_JSONStringifyNamedInterceptorObject.p(),
        Some(TestJSONStringifyNamedInterceptorObject),
        c"JSONStringifyNamedInterceptorObject".as_ptr(),
    );
}

pub static register_test_JSONStringifyNamedInterceptorObject: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_JSONStringifyNamedInterceptorObject() {
    CcTest::ctor(
        register_test_JSONStringifyNamedInterceptorObject.p(),
        Some(TestJSONStringifyNamedInterceptorObject),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"JSONStringifyNamedInterceptorObject".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_JSONStringifyNamedInterceptorObject.p());
}

pub static expected_current_context_global: rt::Global<Global<Context>> = rt::Global::zeroed();

pub unsafe fn start_expected_current_context_global() {
    rt::at_exit!(expected_current_context_global.p());
}

pub unsafe fn check_contexts(info: *const FunctionCallbackInfo<Value>) {
    ApiTestFuzzer::Fuzz();
    let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    let _cmp = base_CmpEQImpl_T_T_424_8b9dd::<Context, Context>(
        &PersistentBase::<Context>::Get(expected_current_context_global.p() as *const PersistentBase<Context>, isolate),
        &Isolate::GetCurrentContext(isolate),
    );
    rt::check!(_cmp, V8_Fatal, c"expected_current_context_global.Get(isolate) == isolate->GetCurrentContext()");
}

pub unsafe fn TestAccessorPropertyCrossContext() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let fun = MaybeLocal::<Function>::ToLocalChecked(&mut Function::New(
        LocalContext::local(env),
        Some(check_contexts),
        Local::<Data>::new(),
        0,
        constructor_behavior::kAllow,
        side_effect_type::kHasSideEffect,
    ));
    rt::local!(switch_context, LocalContext);
    LocalContext::ctor(
        switch_context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _switch_context = rt::guard(switch_context);
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(switch_context))),
            LocalContext::local(switch_context),
            Local::<Value>::new_T_373::<String_>(v8_str(c"fun".as_ptr())),
            Local::<Value>::new_T_373::<Function>(fun)
        )),
        V8_Fatal,
        c"switch_context->Global() ->Set(switch_context.local(), v8_str(\"fun\"), fun) .FromJust()"
    );
    rt::local!(try_catch, TryCatch);
    TryCatch::ctor(try_catch, isolate);
    let _try_catch = rt::guard(try_catch);
    PersistentBase::<Context>::v8_Reset_Isolate_ptr_T_465_379b9(
        expected_current_context_global.p() as *mut PersistentBase<Context>,
        isolate,
        &LocalContext::local(env),
    );
    CompileRun(c"var o = Object.create(null, { n: { get:fun } });for (var i = 0; i < 10; i++) o.n;".as_ptr());
    rt::check!(!TryCatch::HasCaught(try_catch), V8_Fatal, c"!try_catch.HasCaught()");
    PersistentBase::<Context>::Reset(expected_current_context_global.p() as *mut PersistentBase<Context>);
}

pub static register_AccessorPropertyCrossContext: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_AccessorPropertyCrossContext() {
    RegisterThreadedTest::ctor(
        register_AccessorPropertyCrossContext.p(),
        Some(TestAccessorPropertyCrossContext),
        c"AccessorPropertyCrossContext".as_ptr(),
    );
}

pub static register_test_AccessorPropertyCrossContext: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_AccessorPropertyCrossContext() {
    CcTest::ctor(
        register_test_AccessorPropertyCrossContext.p(),
        Some(TestAccessorPropertyCrossContext),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"AccessorPropertyCrossContext".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_AccessorPropertyCrossContext.p());
}

pub unsafe fn TestGlobalObjectAccessor() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    CompileRun(c"var set_value = 1;Object.defineProperty(this.__proto__, 'x', {    get : function() { return this; },    set : function() { set_value = this; }});function getter() { return x; }function setter() { x = 1; }".as_ptr());
    let check_getter = v8_compile(c"getter()".as_ptr());
    let check_setter = v8_compile(c"setter(); set_value".as_ptr());
    // Ensure that LoadGlobalICs in getter and StoreGlobalICs setter get
    // JSGlobalProxy as a receiver regardless of the current IC state and
    // the order in which ICs are executed.
    for _ in 0..10i32 {
        rt::check!(
            IsJSGlobalProxy(
                Utils::OpenDirectHandle_Data_ptr(
                    Local::<Value>::op_deref(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                        Local::<Script>::op_arrow(&raw const check_getter),
                        LocalContext::local(env)
                    ))) as *const Data,
                    false
                )
                .internal_op_deref_const_1a7e3()
            ),
            V8_Fatal,
            c"IsJSGlobalProxy(*v8::Utils::OpenDirectHandle( *check_getter->Run(env.local()).ToLocalChecked()))"
        );
    }
    for _ in 0..10i32 {
        rt::check!(
            IsJSGlobalProxy(
                Utils::OpenDirectHandle_Data_ptr(
                    Local::<Value>::op_deref(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                        Local::<Script>::op_arrow(&raw const check_setter),
                        LocalContext::local(env)
                    ))) as *const Data,
                    false
                )
                .internal_op_deref_const_1a7e3()
            ),
            V8_Fatal,
            c"IsJSGlobalProxy(*v8::Utils::OpenDirectHandle( *check_setter->Run(env.local()).ToLocalChecked()))"
        );
    }
    for _ in 0..10i32 {
        rt::check!(
            IsJSGlobalProxy(
                Utils::OpenDirectHandle_Data_ptr(
                    Local::<Value>::op_deref(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                        Local::<Script>::op_arrow(&raw const check_getter),
                        LocalContext::local(env)
                    ))) as *const Data,
                    false
                )
                .internal_op_deref_const_1a7e3()
            ),
            V8_Fatal,
            c"IsJSGlobalProxy(*v8::Utils::OpenDirectHandle( *check_getter->Run(env.local()).ToLocalChecked()))"
        );
        rt::check!(
            IsJSGlobalProxy(
                Utils::OpenDirectHandle_Data_ptr(
                    Local::<Value>::op_deref(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                        Local::<Script>::op_arrow(&raw const check_setter),
                        LocalContext::local(env)
                    ))) as *const Data,
                    false
                )
                .internal_op_deref_const_1a7e3()
            ),
            V8_Fatal,
            c"IsJSGlobalProxy(*v8::Utils::OpenDirectHandle( *check_setter->Run(env.local()).ToLocalChecked()))"
        );
    }
}

pub static register_GlobalObjectAccessor: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_GlobalObjectAccessor() {
    RegisterThreadedTest::ctor(
        register_GlobalObjectAccessor.p(),
        Some(TestGlobalObjectAccessor),
        c"GlobalObjectAccessor".as_ptr(),
    );
}

pub static register_test_GlobalObjectAccessor: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_GlobalObjectAccessor() {
    CcTest::ctor(
        register_test_GlobalObjectAccessor.p(),
        Some(TestGlobalObjectAccessor),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"GlobalObjectAccessor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_GlobalObjectAccessor.p());
}

pub unsafe fn EmptyGenericGetter(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    // The request is not intercepted so don't call ApiTestFuzzer::Fuzz() here.
    intercepted::kNo
}

pub unsafe fn EmptyGenericGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    EmptyGenericGetter(rt::same_bytes(p0), p1)
}

pub unsafe fn OneProperty(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
    ApiTestFuzzer::Fuzz();
    ReturnValue::<Value>::Set_T::<Number>(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        v8_num(1.0),
    );
}

pub unsafe fn OneProperty_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    OneProperty(rt::same_bytes(p0), p1)
}

pub unsafe fn TestRegress433458() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const obj),
        &NamedPropertyHandlerConfiguration::new(
            Some(EmptyGenericGetter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    Template::SetNativeDataProperty(
        Local::<ObjectTemplate>::op_arrow(&raw const obj) as *mut Template,
        Local::<Name>::new_T_373::<String_>(v8_str(c"prop".as_ptr())),
        Some(OneProperty_plain),
        None,
        Local::<Data>::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))), LocalContext::local(env), Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())), Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(Local::<ObjectTemplate>::op_arrow(&raw const obj), LocalContext::local(env)))))), V8_Fatal, c"env->Global() ->Set(env.local(), v8_str(\"obj\"), obj->NewInstance(env.local()).ToLocalChecked()) .FromJust()");
    CompileRun(c"Object.defineProperty(obj, 'prop', { writable: false });Object.defineProperty(obj, 'prop', { writable: true });".as_ptr());
}

pub static register_Regress433458: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_Regress433458() {
    RegisterThreadedTest::ctor(register_Regress433458.p(), Some(TestRegress433458), c"Regress433458".as_ptr());
}

pub static register_test_Regress433458: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_Regress433458() {
    CcTest::ctor(
        register_test_Regress433458.p(),
        Some(TestRegress433458),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"Regress433458".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_Regress433458.p());
}

pub static security_check_value: rt::Global<bool> = rt::Global::new(false);

pub unsafe fn SecurityTestCallback(
    accessing_context: Local<Context>,
    accessed_object: Local<Object>,
    data: Local<Value>,
) -> bool {
    *security_check_value.p()
}

pub unsafe fn SecurityTestCallback_plain(p0: usize, p1: usize, p2: usize) -> bool {
    SecurityTestCallback(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe fn TestPrototypeGetterAccessCheck() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let fun_templ = FunctionTemplate::New(
        isolate,
        None,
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
    let getter_templ = FunctionTemplate::New(
        isolate,
        Some(handle_property),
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
    FunctionTemplate::SetAcceptAnyReceiver(Local::<FunctionTemplate>::op_arrow(&raw const getter_templ), false);
    Template::SetAccessorProperty(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const fun_templ,
        ))) as *mut Template,
        Local::<Name>::new_T_373::<String_>(v8_str(c"foo".as_ptr())),
        getter_templ,
        Local::<FunctionTemplate>::new(),
        None_,
    );
    let obj_templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetAccessCheckCallback(
        Local::<ObjectTemplate>::op_arrow(&raw const obj_templ),
        Some(SecurityTestCallback_plain),
        Local::<Value>::new(),
    );
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))), LocalContext::local(env), Local::<Value>::new_T_373::<String_>(v8_str(c"Fun".as_ptr())), Local::<Value>::new_T_373::<Function>(MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(Local::<FunctionTemplate>::op_arrow(&raw const fun_templ), LocalContext::local(env)))))), V8_Fatal, c"env->Global() ->Set(env.local(), v8_str(\"Fun\"), fun_templ->GetFunction(env.local()).ToLocalChecked()) .FromJust()");
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))), LocalContext::local(env), Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())), Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(Local::<ObjectTemplate>::op_arrow(&raw const obj_templ), LocalContext::local(env)))))), V8_Fatal, c"env->Global() ->Set(env.local(), v8_str(\"obj\"), obj_templ->NewInstance(env.local()).ToLocalChecked()) .FromJust()");
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))), LocalContext::local(env), Local::<Value>::new_T_373::<String_>(v8_str(c"obj2".as_ptr())), Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(Local::<ObjectTemplate>::op_arrow(&raw const obj_templ), LocalContext::local(env)))))), V8_Fatal, c"env->Global() ->Set(env.local(), v8_str(\"obj2\"), obj_templ->NewInstance(env.local()).ToLocalChecked()) .FromJust()");
    *security_check_value.p() = true;
    CompileRun(c"var proto = new Fun();".as_ptr());
    CompileRun(c"obj.__proto__ = proto;".as_ptr());
    ExpectInt32(c"proto.foo".as_ptr(), 907);
    // Test direct.
    *security_check_value.p() = true;
    ExpectInt32(c"obj.foo".as_ptr(), 907);
    *security_check_value.p() = false;
    {
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(try_catch, isolate);
        let _try_catch = rt::guard(try_catch);
        CompileRun(c"obj.foo".as_ptr());
        rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
    }
    // Test through call.
    *security_check_value.p() = true;
    ExpectInt32(c"proto.__lookupGetter__('foo').call(obj)".as_ptr(), 907);
    *security_check_value.p() = false;
    {
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(try_catch, isolate);
        let _try_catch_2 = rt::guard(try_catch);
        CompileRun(c"proto.__lookupGetter__('foo').call(obj)".as_ptr());
        rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
    }
    // Test ics.
    CompileRun(c"function f() {   var x;  for (var i = 0; i < 4; i++) {    x = obj.foo;  }  return x;};%PrepareFunctionForOptimization(f);".as_ptr());
    *security_check_value.p() = true;
    ExpectInt32(c"f()".as_ptr(), 907);
    *security_check_value.p() = false;
    {
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(try_catch, isolate);
        let _try_catch_3 = rt::guard(try_catch);
        CompileRun(c"f();".as_ptr());
        rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
    }
    // Test TurboFan.
    CompileRun(c"%OptimizeFunctionOnNextCall(f);".as_ptr());
    *security_check_value.p() = true;
    ExpectInt32(c"f()".as_ptr(), 907);
    *security_check_value.p() = false;
    {
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(try_catch, isolate);
        let _try_catch_4 = rt::guard(try_catch);
        CompileRun(c"f();".as_ptr());
        rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
    }
}

pub static register_test_PrototypeGetterAccessCheck: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_PrototypeGetterAccessCheck() {
    CcTest::ctor(
        register_test_PrototypeGetterAccessCheck.p(),
        Some(TestPrototypeGetterAccessCheck),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"PrototypeGetterAccessCheck".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_PrototypeGetterAccessCheck.p());
}

pub unsafe fn TestObjectSetLazyDataProperty() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = Object::New(isolate);
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
            LocalContext::local(env),
            Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
            Local::<Value>::new_T_373::<Object>(obj)
        )),
        V8_Fatal,
        c"env->Global()->Set(env.local(), v8_str(\"obj\"), obj).FromJust()"
    );
    // Despite getting the property multiple times, the getter should only be
    // called once and data property reads should continue to produce the same
    // value.
    *TestObjectSetLazyDataProperty_getter_call_count.p() = 0;
    let mut result = Object::SetLazyDataProperty(
        Local::<Object>::op_arrow(&raw const obj),
        LocalContext::local(env),
        Local::<Name>::new_T_373::<String_>(v8_str(c"foo".as_ptr())),
        TestObjectSetLazyDataProperty_Lambda_844::to_fn(&TestObjectSetLazyDataProperty_Lambda_844 { _empty: 0 }),
        Local::<Data>::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    rt::check!(Maybe::<bool>::v8_FromJust_const_fc48b(&raw const result), V8_Fatal, c"result.FromJust()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, *TestObjectSetLazyDataProperty_getter_call_count.p());
    rt::check!(_cmp, V8_Fatal, c"0 == getter_call_count");
    for _ in 0..2i32 {
        ExpectInt32(c"obj.foo".as_ptr(), 1);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, *TestObjectSetLazyDataProperty_getter_call_count.p());
        rt::check!(_cmp, V8_Fatal, c"1 == getter_call_count");
    }
    // Setting should overwrite the data property.
    result = Object::SetLazyDataProperty(
        Local::<Object>::op_arrow(&raw const obj),
        LocalContext::local(env),
        Local::<Name>::new_T_373::<String_>(v8_str(c"bar".as_ptr())),
        TestObjectSetLazyDataProperty_Lambda_858::to_fn(&TestObjectSetLazyDataProperty_Lambda_858 { _empty: 0 }),
        Local::<Data>::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    rt::check!(Maybe::<bool>::v8_FromJust_const_fc48b(&raw const result), V8_Fatal, c"result.FromJust()");
    ExpectInt32(c"obj.bar = -1; obj.bar;".as_ptr(), -1);
}

pub static register_test_ObjectSetLazyDataProperty: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ObjectSetLazyDataProperty() {
    CcTest::ctor(
        register_test_ObjectSetLazyDataProperty.p(),
        Some(TestObjectSetLazyDataProperty),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"ObjectSetLazyDataProperty".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_ObjectSetLazyDataProperty.p());
}

/// Despite getting the property multiple times, the getter should only be
/// called once and data property reads should continue to produce the same
/// value.
pub static TestObjectSetLazyDataProperty_getter_call_count: rt::Global<i32> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestObjectSetLazyDataProperty_Lambda_844 {
    pub _empty: u8,
}

impl TestObjectSetLazyDataProperty_Lambda_844 {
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
        *TestObjectSetLazyDataProperty_getter_call_count.p() =
            (*TestObjectSetLazyDataProperty_getter_call_count.p()).wrapping_add(1);
        ReturnValue::<Value>::Set_i32(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            *TestObjectSetLazyDataProperty_getter_call_count.p(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestObjectSetLazyDataProperty_Lambda_858 {
    pub _empty: u8,
}

impl TestObjectSetLazyDataProperty_Lambda_858 {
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
        V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"false".as_ptr()))
    }
}

pub unsafe fn TestGlobalObjectSetLazyDataProperty() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = Context::Global(LocalContext::op_arrow(env));
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
            LocalContext::local(env),
            Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
            Local::<Value>::new_T_373::<Object>(obj)
        )),
        V8_Fatal,
        c"env->Global()->Set(env.local(), v8_str(\"obj\"), obj).FromJust()"
    );
    // Despite getting the property multiple times, the getter should only be
    // called once and data property reads should continue to produce the same
    // value.
    *TestGlobalObjectSetLazyDataProperty_getter_call_count.p() = 0;
    let mut result = Object::SetLazyDataProperty(
        Local::<Object>::op_arrow(&raw const obj),
        LocalContext::local(env),
        Local::<Name>::new_T_373::<String_>(v8_str(c"foo".as_ptr())),
        TestGlobalObjectSetLazyDataProperty_Lambda_879::to_fn(&TestGlobalObjectSetLazyDataProperty_Lambda_879 {
            _empty: 0,
        }),
        Local::<Data>::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    rt::check!(Maybe::<bool>::v8_FromJust_const_fc48b(&raw const result), V8_Fatal, c"result.FromJust()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, *TestGlobalObjectSetLazyDataProperty_getter_call_count.p());
    rt::check!(_cmp, V8_Fatal, c"0 == getter_call_count");
    for _ in 0..2i32 {
        ExpectInt32(c"obj.foo".as_ptr(), 1);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, *TestGlobalObjectSetLazyDataProperty_getter_call_count.p());
        rt::check!(_cmp, V8_Fatal, c"1 == getter_call_count");
    }
    // Try with contextful access.
    *TestGlobalObjectSetLazyDataProperty_getter_call_count.p() = 0;
    result = Object::SetLazyDataProperty(
        Local::<Object>::op_arrow(&raw const obj),
        LocalContext::local(env),
        Local::<Name>::new_T_373::<String_>(v8_str(c"foo2".as_ptr())),
        TestGlobalObjectSetLazyDataProperty_Lambda_894::to_fn(&TestGlobalObjectSetLazyDataProperty_Lambda_894 {
            _empty: 0,
        }),
        Local::<Data>::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    rt::check!(Maybe::<bool>::v8_FromJust_const_fc48b(&raw const result), V8_Fatal, c"result.FromJust()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, *TestGlobalObjectSetLazyDataProperty_getter_call_count.p());
    rt::check!(_cmp, V8_Fatal, c"0 == getter_call_count");
    for _ in 0..2i32 {
        ExpectInt32(c"var foo2; foo2".as_ptr(), 1);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, *TestGlobalObjectSetLazyDataProperty_getter_call_count.p());
        rt::check!(_cmp, V8_Fatal, c"1 == getter_call_count");
    }
    // Setting should overwrite the data property.
    result = Object::SetLazyDataProperty(
        Local::<Object>::op_arrow(&raw const obj),
        LocalContext::local(env),
        Local::<Name>::new_T_373::<String_>(v8_str(c"bar".as_ptr())),
        TestGlobalObjectSetLazyDataProperty_Lambda_908::to_fn(&TestGlobalObjectSetLazyDataProperty_Lambda_908 {
            _empty: 0,
        }),
        Local::<Data>::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    rt::check!(Maybe::<bool>::v8_FromJust_const_fc48b(&raw const result), V8_Fatal, c"result.FromJust()");
    ExpectInt32(c"obj.bar = -1; obj.bar;".as_ptr(), -1);
    // Try with contextful access.
    result = Object::SetLazyDataProperty(
        Local::<Object>::op_arrow(&raw const obj),
        LocalContext::local(env),
        Local::<Name>::new_T_373::<String_>(v8_str(c"bar2".as_ptr())),
        TestGlobalObjectSetLazyDataProperty_Lambda_917::to_fn(&TestGlobalObjectSetLazyDataProperty_Lambda_917 {
            _empty: 0,
        }),
        Local::<Data>::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    rt::check!(Maybe::<bool>::v8_FromJust_const_fc48b(&raw const result), V8_Fatal, c"result.FromJust()");
    ExpectInt32(c"var bar2; bar2 = -11; bar2;".as_ptr(), -11);
}

pub static register_test_GlobalObjectSetLazyDataProperty: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_GlobalObjectSetLazyDataProperty() {
    CcTest::ctor(
        register_test_GlobalObjectSetLazyDataProperty.p(),
        Some(TestGlobalObjectSetLazyDataProperty),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"GlobalObjectSetLazyDataProperty".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_GlobalObjectSetLazyDataProperty.p());
}

/// Despite getting the property multiple times, the getter should only be
/// called once and data property reads should continue to produce the same
/// value.
pub static TestGlobalObjectSetLazyDataProperty_getter_call_count: rt::Global<i32> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestGlobalObjectSetLazyDataProperty_Lambda_879 {
    pub _empty: u8,
}

impl TestGlobalObjectSetLazyDataProperty_Lambda_879 {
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
        *TestGlobalObjectSetLazyDataProperty_getter_call_count.p() =
            (*TestGlobalObjectSetLazyDataProperty_getter_call_count.p()).wrapping_add(1);
        ReturnValue::<Value>::Set_i32(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            *TestGlobalObjectSetLazyDataProperty_getter_call_count.p(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestGlobalObjectSetLazyDataProperty_Lambda_894 {
    pub _empty: u8,
}

impl TestGlobalObjectSetLazyDataProperty_Lambda_894 {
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
        *TestGlobalObjectSetLazyDataProperty_getter_call_count.p() =
            (*TestGlobalObjectSetLazyDataProperty_getter_call_count.p()).wrapping_add(1);
        ReturnValue::<Value>::Set_i32(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            *TestGlobalObjectSetLazyDataProperty_getter_call_count.p(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestGlobalObjectSetLazyDataProperty_Lambda_908 {
    pub _empty: u8,
}

impl TestGlobalObjectSetLazyDataProperty_Lambda_908 {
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
        V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"false".as_ptr()))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestGlobalObjectSetLazyDataProperty_Lambda_917 {
    pub _empty: u8,
}

impl TestGlobalObjectSetLazyDataProperty_Lambda_917 {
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
        V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"false".as_ptr()))
    }
}

pub unsafe fn TestObjectSetLazyDataPropertyForIndex_LocalContext_ref(env: *mut LocalContext, obj: Local<Object>) {
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
            LocalContext::local(env),
            Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
            Local::<Value>::new_T_373::<Object>(obj)
        )),
        V8_Fatal,
        c"env->Global()->Set(env.local(), v8_str(\"obj\"), obj).FromJust()"
    );
    *TestObjectSetLazyDataPropertyForIndex_getter_call_count.p() = 0;
    let result = Object::SetLazyDataProperty(
        Local::<Object>::op_arrow(&raw const obj),
        LocalContext::local(env),
        Local::<Name>::new_T_373::<String_>(v8_str(c"1".as_ptr())),
        TestObjectSetLazyDataPropertyForIndex_Lambda::to_fn(&TestObjectSetLazyDataPropertyForIndex_Lambda {
            _empty: 0,
        }),
        Local::<Data>::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    rt::check!(Maybe::<bool>::v8_FromJust_const_fc48b(&raw const result), V8_Fatal, c"result.FromJust()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, *TestObjectSetLazyDataPropertyForIndex_getter_call_count.p());
    rt::check!(_cmp, V8_Fatal, c"0 == getter_call_count");
    for _ in 0..2i32 {
        ExpectInt32(c"obj[1]".as_ptr(), 1);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, *TestObjectSetLazyDataPropertyForIndex_getter_call_count.p());
        rt::check!(_cmp, V8_Fatal, c"1 == getter_call_count");
    }
}

pub static TestObjectSetLazyDataPropertyForIndex_getter_call_count: rt::Global<i32> = rt::Global::zeroed();

impl TestObjectSetLazyDataPropertyForIndex_Lambda {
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
        *TestObjectSetLazyDataPropertyForIndex_getter_call_count.p() =
            (*TestObjectSetLazyDataPropertyForIndex_getter_call_count.p()).wrapping_add(1);
        ReturnValue::<Value>::Set_i32(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            *TestObjectSetLazyDataPropertyForIndex_getter_call_count.p(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestObjectSetLazyDataPropertyForIndex_Lambda {
    pub _empty: u8,
}

pub unsafe fn TestObjectSetLazyDataPropertyForIndex() {
    // Regression test for http://crbug.com/1136800.
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = Object::New(isolate);
    TestObjectSetLazyDataPropertyForIndex_LocalContext_ref(env, obj);
}

pub static register_test_ObjectSetLazyDataPropertyForIndex: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ObjectSetLazyDataPropertyForIndex() {
    CcTest::ctor(
        register_test_ObjectSetLazyDataPropertyForIndex.p(),
        Some(TestObjectSetLazyDataPropertyForIndex),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"ObjectSetLazyDataPropertyForIndex".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_ObjectSetLazyDataPropertyForIndex.p());
}

pub unsafe fn TestGlobalObjectSetLazyDataPropertyForIndex() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    TestObjectSetLazyDataPropertyForIndex_LocalContext_ref(env, Context::Global(LocalContext::op_arrow(env)));
}

pub static register_test_GlobalObjectSetLazyDataPropertyForIndex: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_GlobalObjectSetLazyDataPropertyForIndex() {
    CcTest::ctor(
        register_test_GlobalObjectSetLazyDataPropertyForIndex.p(),
        Some(TestGlobalObjectSetLazyDataPropertyForIndex),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"GlobalObjectSetLazyDataPropertyForIndex".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_GlobalObjectSetLazyDataPropertyForIndex.p());
}

pub unsafe fn TestObjectTemplateSetLazyPropertySurvivesIC() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Isolate::GetCurrentContext(isolate);
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::SetLazyDataProperty(
        Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
        Local::<Name>::new_T_373::<String_>(v8_str(c"foo".as_ptr())),
        TestObjectTemplateSetLazyPropertySurvivesIC_Lambda::to_fn(
            &TestObjectTemplateSetLazyPropertySurvivesIC_Lambda { _empty: 0 },
        ),
        Local::<Data>::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    let f = CompileRun(c"function f(obj) {  obj.foo;  obj.foo;};%PrepareFunctionForOptimization(f);f".as_ptr())
        .v8_As_const_432_fa655::<Function>();
    let mut obj = Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(
        &mut ObjectTemplate::NewInstance(Local::<ObjectTemplate>::op_arrow(&raw const templ), context),
    ));
    MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
        Local::<Function>::op_arrow(&raw const f),
        context,
        Local::<Value>::new_T_373::<Object>(Context::Global(Local::<Context>::op_arrow(&raw const context))),
        1,
        &raw mut obj,
    ));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(*TestObjectTemplateSetLazyPropertySurvivesIC_getter_call_count.p(), 1);
    rt::check!(_cmp, V8_Fatal, c"getter_call_count == 1");
    obj = Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        context,
    )));
    MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
        Local::<Function>::op_arrow(&raw const f),
        context,
        Local::<Value>::new_T_373::<Object>(Context::Global(Local::<Context>::op_arrow(&raw const context))),
        1,
        &raw mut obj,
    ));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(*TestObjectTemplateSetLazyPropertySurvivesIC_getter_call_count.p(), 2);
    rt::check!(_cmp, V8_Fatal, c"getter_call_count == 2");
}

pub static register_test_ObjectTemplateSetLazyPropertySurvivesIC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ObjectTemplateSetLazyPropertySurvivesIC() {
    CcTest::ctor(
        register_test_ObjectTemplateSetLazyPropertySurvivesIC.p(),
        Some(TestObjectTemplateSetLazyPropertySurvivesIC),
        c"../../test/cctest/test-accessors.cc".as_ptr(),
        c"ObjectTemplateSetLazyPropertySurvivesIC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_ObjectTemplateSetLazyPropertySurvivesIC.p());
}

pub static TestObjectTemplateSetLazyPropertySurvivesIC_getter_call_count: rt::Global<i32> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestObjectTemplateSetLazyPropertySurvivesIC_Lambda {
    pub _empty: u8,
}

impl TestObjectTemplateSetLazyPropertySurvivesIC_Lambda {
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
        *TestObjectTemplateSetLazyPropertySurvivesIC_getter_call_count.p() =
            (*TestObjectTemplateSetLazyPropertySurvivesIC_getter_call_count.p()).wrapping_add(1);
        ReturnValue::<Value>::Set_i32(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            *TestObjectTemplateSetLazyPropertySurvivesIC_getter_call_count.p(),
        );
    }
}
