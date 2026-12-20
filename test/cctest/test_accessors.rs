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
    FunctionCallbackInfo_Value, PropertyCallbackInfo_Array, PropertyCallbackInfo_Boolean, PropertyCallbackInfo_Value,
    ReturnValue_Array, ReturnValue_Value,
};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    HandleScope, Local_Array, Local_Context, Local_Data, Local_External, Local_Function, Local_FunctionTemplate,
    Local_Integer, Local_Name, Local_Object, Local_ObjectTemplate, Local_Signature, Local_String_, Local_Value,
    MaybeLocal_Function, MaybeLocal_Object, MaybeLocal_Value, v8_Local_Script_c65f6, v8_MaybeLocal_Script_d6e5f,
};
use crate::include::v8_maybe::{Maybe_bool, Maybe_i32};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_object::{None_, Object, side_effect_type};
use crate::include::v8_persistent_handle::{Global_Context, Global_Object, PersistentBase_Context, PersistentBase_Object};
use crate::include::v8_primitive::{Integer, String_, Undefined, new_string_type};
use crate::include::v8_script::Script;
use crate::include::v8_template::{
    FunctionTemplate, Intercepted, NamedPropertyHandlerConfiguration, ObjectTemplate, Template, constructor_behavior,
    intercepted, property_handler_flags,
};
use crate::include::v8_value::Value;
use crate::src::api::api::{Utils, ValidateCallbackInfo_Value_PropertyCallbackInfo_Value_ref};
use crate::src::base::logging::{CmpEQImpl_i32_i32, V8_Fatal};
use crate::src::base::macros::Use;
use crate::src::copies::base::logging::{
    CmpEQImpl_u32_u32, base_CmpEQImpl_Isolate_ptr_Isolate_ptr_Isolate_ptr_Isolate_ptr_424_fae69,
};
use crate::src::execution::frames::{StackFrame, StackFrameIterator, StackFrameIteratorBase};
use crate::src::flags::flags::{FlagValue_bool, v8_flags};
use crate::src::handles::handle_scope_implementer::kHandleBlockSize;
use crate::src::objects::code::Code;
use crate::src::objects::heap_object::IsJSGlobalProxy;
use crate::src::strings::string_stream::StringStream;
use crate::test_::cctest::cctest::{
    ApiTestFuzzer, CcTest, CompileRun, CompileRun_Local_Context_i8_ptr, ExpectInt32, LocalContext,
    RegisterThreadedTest, v8_compile, v8_num, v8_str,
};
use crate::test_::cctest::heap::heap_utils::InvokeMajorGC;
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_12b8;

pub unsafe fn handle_property_Local_Name(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
    ApiTestFuzzer::Fuzz();
    ReturnValue_Value::Set_Number(&mut PropertyCallbackInfo_Value::GetReturnValue(info), v8_num(9e02));
}

pub unsafe fn handle_property_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
    handle_property_Local_Name(rt::same_bytes(p0), p1)
}

pub unsafe fn handle_property_2(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
    ApiTestFuzzer::Fuzz();
    ReturnValue_Value::Set_Number(&mut PropertyCallbackInfo_Value::GetReturnValue(info), v8_num(902.0));
}

pub unsafe fn handle_property_2_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
    handle_property_2(rt::same_bytes(p0), p1)
}

pub unsafe fn handle_property(info: *const FunctionCallbackInfo_Value) {
    ApiTestFuzzer::Fuzz();
    let _cmp = CmpEQImpl_i32_i32(0, FunctionCallbackInfo_Value::Length(info));
    rt::check!(_cmp, V8_Fatal, c"0 == info.Length()");
    ReturnValue_Value::Set_Number(&mut FunctionCallbackInfo_Value::GetReturnValue(info), v8_num(907.0));
}

pub unsafe fn TestPropertyHandler() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let fun_templ = FunctionTemplate::New(
        isolate,
        None,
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
    Template::SetNativeDataProperty(
        Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
            &raw const fun_templ,
        ))) as *mut Template,
        Local_Name::new_String_(v8_str(c"foo".as_ptr())),
        Some(handle_property_plain),
        None,
        Local_Data::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    let getter_templ = FunctionTemplate::New(
        isolate,
        Some(handle_property),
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
    FunctionTemplate::SetLength(Local_FunctionTemplate::op_arrow(&raw const getter_templ), 0);
    Template::SetAccessorProperty(
        Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
            &raw const fun_templ,
        ))) as *mut Template,
        Local_Name::new_String_(v8_str(c"bar".as_ptr())),
        getter_templ,
        Local_FunctionTemplate::new(),
        None_,
    );
    Template::SetNativeDataProperty(
        Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
            &raw const fun_templ,
        ))) as *mut Template,
        Local_Name::new_String_(v8_str(c"instance_foo".as_ptr())),
        Some(handle_property_plain),
        None,
        Local_Data::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    Template::SetNativeDataProperty(
        Local_FunctionTemplate::op_arrow(&raw const fun_templ) as *mut Template,
        Local_Name::new_String_(v8_str(c"object_foo".as_ptr())),
        Some(handle_property_2_plain),
        None,
        Local_Data::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    let fun = MaybeLocal_Function::ToLocalChecked(&mut FunctionTemplate::GetFunction(
        Local_FunctionTemplate::op_arrow(&raw const fun_templ),
        LocalContext::local(&raw const env),
    ));
    rt::check!(
        Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local_Object::op_arrow(&Context::Global(LocalContext::op_arrow(&raw mut env))),
            LocalContext::local(&raw const env),
            Local_Value::new_String_(v8_str(c"Fun".as_ptr())),
            Local_Value::new_Function(fun)
        )),
        V8_Fatal,
        c"env->Global()->Set(env.local(), v8_str(\"Fun\"), fun).FromJust()"
    );
    let mut getter = v8_Local_Script_c65f6::new();
    let mut setter = v8_Local_Script_c65f6::new();
    // check function instance accessors
    getter = v8_compile(c"var obj = new Fun(); obj.instance_foo;".as_ptr());
    for _ in 0..4i32 {
        let _cmp = CmpEQImpl_i32_i32(
            900,
            Maybe_i32::FromJust(&mut Value::Int32Value(
                Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(&mut Script::Run(
                    v8_Local_Script_c65f6::op_arrow(&raw const getter),
                    LocalContext::local(&raw const env),
                ))),
                LocalContext::local(&raw const env),
            )),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"900 == getter->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
        );
    }
    setter = v8_compile(c"obj.instance_foo = 901;".as_ptr());
    for _ in 0..4i32 {
        let _cmp = CmpEQImpl_i32_i32(
            901,
            Maybe_i32::FromJust(&mut Value::Int32Value(
                Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(&mut Script::Run(
                    v8_Local_Script_c65f6::op_arrow(&raw const setter),
                    LocalContext::local(&raw const env),
                ))),
                LocalContext::local(&raw const env),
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
        let _cmp = CmpEQImpl_i32_i32(
            907,
            Maybe_i32::FromJust(&mut Value::Int32Value(
                Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(&mut Script::Run(
                    v8_Local_Script_c65f6::op_arrow(&raw const getter),
                    LocalContext::local(&raw const env),
                ))),
                LocalContext::local(&raw const env),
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
        let _cmp = CmpEQImpl_i32_i32(
            908,
            Maybe_i32::FromJust(&mut Value::Int32Value(
                Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(&mut Script::Run(
                    v8_Local_Script_c65f6::op_arrow(&raw const setter),
                    LocalContext::local(&raw const env),
                ))),
                LocalContext::local(&raw const env),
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
        let _cmp = CmpEQImpl_i32_i32(
            902,
            Maybe_i32::FromJust(&mut Value::Int32Value(
                Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(&mut Script::Run(
                    v8_Local_Script_c65f6::op_arrow(&raw const getter),
                    LocalContext::local(&raw const env),
                ))),
                LocalContext::local(&raw const env),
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
        let _cmp = CmpEQImpl_i32_i32(
            903,
            Maybe_i32::FromJust(&mut Value::Int32Value(
                Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(&mut Script::Run(
                    v8_Local_Script_c65f6::op_arrow(&raw const setter),
                    LocalContext::local(&raw const env),
                ))),
                LocalContext::local(&raw const env),
            )),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"903 == setter->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
        );
    }
    // And now with null prototype.
    CompileRun_Local_Context_i8_ptr(LocalContext::local(&raw const env), c"obj.__proto__ = null;".as_ptr());
    getter = v8_compile(c"obj.bar;".as_ptr());
    for _ in 0..4i32 {
        let _cmp = CmpEQImpl_i32_i32(
            907,
            Maybe_i32::FromJust(&mut Value::Int32Value(
                Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(&mut Script::Run(
                    v8_Local_Script_c65f6::op_arrow(&raw const getter),
                    LocalContext::local(&raw const env),
                ))),
                LocalContext::local(&raw const env),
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
        let _cmp = CmpEQImpl_i32_i32(
            908,
            Maybe_i32::FromJust(&mut Value::Int32Value(
                Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(&mut Script::Run(
                    v8_Local_Script_c65f6::op_arrow(&raw const setter),
                    LocalContext::local(&raw const env),
                ))),
                LocalContext::local(&raw const env),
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
    rt::at_exit(register_test_PropertyHandler.p());
}

// This tag value has been picked arbitrarily between 0 and
// V8_EXTERNAL_POINTER_TAG_COUNT.
pub const kIntPointerTag: u16 = 12;

pub unsafe fn GetIntValue_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
    GetIntValue(rt::same_bytes(p0), p1)
}

pub unsafe fn GetIntValue(property: Local_Name, info: *const PropertyCallbackInfo_Value) {
    ApiTestFuzzer::Fuzz();
    let value = External::Value(
        Local_External::op_arrow(&PropertyCallbackInfo_Value::DataV2(info).As_External()),
        kIntPointerTag,
    ) as *mut i32;
    ReturnValue_Value::Set_Number(&mut PropertyCallbackInfo_Value::GetReturnValue(info), v8_num(*value as f64));
}

pub unsafe fn SetIntValue_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo_Boolean) {
    SetIntValue(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

pub unsafe fn SetIntValue(property: Local_Name, value: Local_Value, info: *const PropertyCallbackInfo_Boolean) {
    let field = External::Value(
        Local_External::op_arrow(&PropertyCallbackInfo_Boolean::DataV2(info).As_External()),
        kIntPointerTag,
    ) as *mut i32;
    *field = Maybe_i32::FromJust(&mut Value::Int32Value(
        Local_Value::op_arrow(&raw const value),
        Isolate::GetCurrentContext(PropertyCallbackInfo_Boolean::GetIsolate(info)),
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
    Template::SetNativeDataProperty(
        Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
            &raw const templ,
        ))) as *mut Template,
        Local_Name::new_String_(v8_str(c"foo".as_ptr())),
        Some(GetIntValue_plain),
        Some(SetIntValue_plain),
        Local_Data::new_External(External::New(isolate, foo.p() as *mut rt::c_void, kIntPointerTag)),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    Template::SetNativeDataProperty(
        Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
            &raw const templ,
        ))) as *mut Template,
        Local_Name::new_String_(v8_str(c"bar".as_ptr())),
        Some(GetIntValue_plain),
        Some(SetIntValue_plain),
        Local_Data::new_External(External::New(isolate, bar.p() as *mut rt::c_void, kIntPointerTag)),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    Template::SetNativeDataProperty(
        Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
            &raw const templ,
        ))) as *mut Template,
        Local_Name::new_String_(v8_str(c"baz".as_ptr())),
        Some(GetIntValue_plain),
        Some(SetIntValue_plain),
        Local_Data::new_External(External::New(isolate, baz.p() as *mut rt::c_void, kIntPointerTag)),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(&raw const templ)),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    MaybeLocal_Value::ToLocalChecked(&mut Script::Run(
        v8_Local_Script_c65f6::op_arrow(&v8_compile(c"foo = (++bar) + baz".as_ptr())),
        LocalContext::local(&raw const env),
    ));
    let _cmp = CmpEQImpl_i32_i32(-3, *bar.p());
    rt::check!(_cmp, V8_Fatal, c"-3 == bar");
    let _cmp = CmpEQImpl_i32_i32(7, *foo.p());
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
    rt::at_exit(register_test_GlobalVariableAccess.p());
}

pub static x_register: rt::Global<[i32; 2]> = rt::Global::zeroed();

pub static x_receiver_global: rt::Global<Global_Object> = rt::Global::zeroed();

pub unsafe fn start_x_receiver_global() { rt::at_exit(x_receiver_global.p()); }

pub static x_holder_global: rt::Global<Global_Object> = rt::Global::zeroed();

pub unsafe fn start_x_holder_global() { rt::at_exit(x_holder_global.p()); }

pub unsafe fn XGetter_FunctionCallbackInfo_Value(info: *const FunctionCallbackInfo_Value, offset: i32) {
    ApiTestFuzzer::Fuzz();
    let isolate = CcTest::isolate();
    let _cmp = base_CmpEQImpl_Isolate_ptr_Isolate_ptr_Isolate_ptr_Isolate_ptr_424_fae69(
        isolate,
        FunctionCallbackInfo_Value::GetIsolate(info),
    );
    rt::check!(_cmp, V8_Fatal, c"isolate == info.GetIsolate()");
    ReturnValue_Value::Set_Number(
        &mut FunctionCallbackInfo_Value::GetReturnValue(info),
        v8_num(*(x_register.p() as *mut i32).offset(offset as isize) as f64),
    );
}

pub unsafe fn XGetter_PropertyCallbackInfo_Value(info: *const PropertyCallbackInfo_Value, offset: i32) {
    ApiTestFuzzer::Fuzz();
    let isolate = CcTest::isolate();
    let _cmp = base_CmpEQImpl_Isolate_ptr_Isolate_ptr_Isolate_ptr_Isolate_ptr_424_fae69(
        isolate,
        PropertyCallbackInfo_Value::GetIsolate(info),
    );
    rt::check!(_cmp, V8_Fatal, c"isolate == info.GetIsolate()");
    ReturnValue_Value::Set_Number(
        &mut PropertyCallbackInfo_Value::GetReturnValue(info),
        v8_num(*(x_register.p() as *mut i32).offset(offset as isize) as f64),
    );
}

pub unsafe fn XGetter_Local_Name(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
    let isolate = PropertyCallbackInfo_Value::GetIsolate(info);
    rt::check!(
        Maybe_bool::FromJust(&mut Value::Equals(
            Local_Object::op_arrow(&PersistentBase_Object::Get(
                x_holder_global.p() as *const PersistentBase_Object,
                isolate
            )) as *const Value,
            Isolate::GetCurrentContext(isolate),
            Local_Value::new_Object(PropertyCallbackInfo_Value::Holder(info))
        )),
        V8_Fatal,
        c"x_holder_global.Get(isolate) ->Equals(isolate->GetCurrentContext(), info.Holder()) .FromJust()"
    );
    XGetter_PropertyCallbackInfo_Value(info, 0);
}

pub unsafe fn XGetter_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
    XGetter_Local_Name(rt::same_bytes(p0), p1)
}

pub unsafe fn XGetter(info: *const FunctionCallbackInfo_Value) {
    let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
    rt::check!(
        Maybe_bool::FromJust(&mut Value::Equals(
            Local_Object::op_arrow(&PersistentBase_Object::Get(
                x_receiver_global.p() as *const PersistentBase_Object,
                isolate
            )) as *const Value,
            Isolate::GetCurrentContext(isolate),
            Local_Value::new_Object(FunctionCallbackInfo_Value::This(info))
        )),
        V8_Fatal,
        c"x_receiver_global.Get(isolate) ->Equals(isolate->GetCurrentContext(), info.This()) .FromJust()"
    );
    XGetter_FunctionCallbackInfo_Value(info, 1);
}

pub unsafe fn GetHolder_PropertyCallbackInfo_Boolean(info: *const PropertyCallbackInfo_Boolean) -> Local_Object {
    PropertyCallbackInfo_Boolean::Holder(info)
}

pub unsafe fn GetHolder_FunctionCallbackInfo_Value(info: *const FunctionCallbackInfo_Value) -> Local_Object {
    FunctionCallbackInfo_Value::This(info)
}

pub unsafe fn XSetter_FunctionCallbackInfo_Value(
    value: Local_Value,
    info: *const FunctionCallbackInfo_Value,
    offset: i32,
) {
    let isolate = CcTest::isolate();
    let _cmp = base_CmpEQImpl_Isolate_ptr_Isolate_ptr_Isolate_ptr_Isolate_ptr_424_fae69(
        isolate,
        FunctionCallbackInfo_Value::GetIsolate(info),
    );
    rt::check!(_cmp, V8_Fatal, c"isolate == info.GetIsolate()");
    rt::check!(
        Maybe_bool::FromJust(&mut Value::Equals(
            Local_Object::op_arrow(&PersistentBase_Object::Get(
                x_holder_global.p() as *const PersistentBase_Object,
                isolate
            )) as *const Value,
            Isolate::GetCurrentContext(isolate),
            Local_Value::new_Object(GetHolder_FunctionCallbackInfo_Value(info))
        )),
        V8_Fatal,
        c"x_holder_global.Get(isolate) ->Equals(isolate->GetCurrentContext(), GetHolder(info)) .FromJust()"
    );
    *(x_register.p() as *mut i32).offset(offset as isize) = Maybe_i32::FromJust(&mut Value::Int32Value(
        Local_Value::op_arrow(&raw const value),
        Isolate::GetCurrentContext(isolate),
    ));
}

pub unsafe fn XSetter_PropertyCallbackInfo_Boolean(
    value: Local_Value,
    info: *const PropertyCallbackInfo_Boolean,
    offset: i32,
) {
    let isolate = CcTest::isolate();
    let _cmp = base_CmpEQImpl_Isolate_ptr_Isolate_ptr_Isolate_ptr_Isolate_ptr_424_fae69(
        isolate,
        PropertyCallbackInfo_Boolean::GetIsolate(info),
    );
    rt::check!(_cmp, V8_Fatal, c"isolate == info.GetIsolate()");
    rt::check!(
        Maybe_bool::FromJust(&mut Value::Equals(
            Local_Object::op_arrow(&PersistentBase_Object::Get(
                x_holder_global.p() as *const PersistentBase_Object,
                isolate
            )) as *const Value,
            Isolate::GetCurrentContext(isolate),
            Local_Value::new_Object(GetHolder_PropertyCallbackInfo_Boolean(info))
        )),
        V8_Fatal,
        c"x_holder_global.Get(isolate) ->Equals(isolate->GetCurrentContext(), GetHolder(info)) .FromJust()"
    );
    *(x_register.p() as *mut i32).offset(offset as isize) = Maybe_i32::FromJust(&mut Value::Int32Value(
        Local_Value::op_arrow(&raw const value),
        Isolate::GetCurrentContext(isolate),
    ));
}

pub unsafe fn XSetter_Local_Name(name: Local_Name, value: Local_Value, info: *const PropertyCallbackInfo_Boolean) {
    XSetter_PropertyCallbackInfo_Boolean(value, info, 0);
}

pub unsafe fn XSetter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo_Boolean) {
    XSetter_Local_Name(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

pub unsafe fn XSetter(info: *const FunctionCallbackInfo_Value) {
    let _cmp = CmpEQImpl_i32_i32(1, FunctionCallbackInfo_Value::Length(info));
    rt::check!(_cmp, V8_Fatal, c"1 == info.Length()");
    XSetter_FunctionCallbackInfo_Value(FunctionCallbackInfo_Value::op_index(info, 0), info, 1);
    ReturnValue_Value::Set_Number(&mut FunctionCallbackInfo_Value::GetReturnValue(info), v8_num(-1.0));
}

pub unsafe fn TestAccessorIC() {
    let mut context = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _context = rt::guard(&raw mut context);
    let isolate = LocalContext::isolate(&raw const context);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
    Template::SetNativeDataProperty(
        Local_ObjectTemplate::op_arrow(&raw const obj) as *mut Template,
        Local_Name::new_String_(v8_str(c"x0".as_ptr())),
        Some(XGetter_plain),
        Some(XSetter_plain),
        Local_Data::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    Template::SetAccessorProperty(
        Local_ObjectTemplate::op_arrow(&raw const obj) as *mut Template,
        Local_Name::new_String_(v8_str(c"x1".as_ptr())),
        FunctionTemplate::New(
            isolate,
            Some(XGetter),
            Local_Data::new(),
            Local_Signature::new(),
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
            Local_Data::new(),
            Local_Signature::new(),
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
    let x_holder = MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(
        Local_ObjectTemplate::op_arrow(&raw const obj),
        LocalContext::local(&raw const context),
    ));
    PersistentBase_Object::Reset_Object(
        x_holder_global.p() as *mut PersistentBase_Object,
        isolate,
        &raw const x_holder,
    );
    rt::check!(
        Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local_Object::op_arrow(&Context::Global(LocalContext::op_arrow(&raw mut context))),
            LocalContext::local(&raw const context),
            Local_Value::new_String_(v8_str(c"holder".as_ptr())),
            Local_Value::new_Object(x_holder)
        )),
        V8_Fatal,
        c"context->Global() ->Set(context.local(), v8_str(\"holder\"), x_holder) .FromJust()"
    );
    let x_receiver = Object::New(isolate);
    PersistentBase_Object::Reset_Object(
        x_receiver_global.p() as *mut PersistentBase_Object,
        isolate,
        &raw const x_receiver,
    );
    rt::check!(
        Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local_Object::op_arrow(&Context::Global(LocalContext::op_arrow(&raw mut context))),
            LocalContext::local(&raw const context),
            Local_Value::new_String_(v8_str(c"obj".as_ptr())),
            Local_Value::new_Object(x_receiver)
        )),
        V8_Fatal,
        c"context->Global() ->Set(context.local(), v8_str(\"obj\"), x_receiver) .FromJust()"
    );
    let array = Local_Array::Cast_Value(CompileRun(c"obj.__proto__ = holder;var result = [];var key_0 = 'x0';var key_1 = 'x1';for (var j = 0; j < 10; j++) {  var i = 4*j;  result.push(holder.x0 = i);  result.push(obj.x0);  result.push(holder.x1 = i + 1);  result.push(obj.x1);  result.push(holder[key_0] = i + 2);  result.push(obj[key_0]);  result.push(holder[key_1] = i + 3);  result.push(obj[key_1]);}result".as_ptr()));
    let _cmp = CmpEQImpl_u32_u32(80, Array::Length(Local_Array::op_arrow(&raw const array)));
    rt::check!(_cmp, V8_Fatal, c"80u == array->Length()");
    for i in 0..80i32 {
        let entry = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local_Array::op_arrow(&raw const array) as *mut Object,
            LocalContext::local(&raw const context),
            Local_Value::new_Integer(Integer::New(isolate, i)),
        ));
        rt::check!(
            Maybe_bool::FromJust(&mut Value::Equals(
                Local_Integer::op_arrow(&Integer::New(isolate, i / 2)) as *const Value,
                LocalContext::local(&raw const context),
                entry
            )),
            V8_Fatal,
            c"v8::Integer::New(isolate, i / 2) ->Equals(context.local(), entry) .FromJust()"
        );
    }
    PersistentBase_Object::Reset(x_holder_global.p() as *mut PersistentBase_Object);
    PersistentBase_Object::Reset(x_receiver_global.p() as *mut PersistentBase_Object);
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
    rt::at_exit(register_test_AccessorIC.p());
}

pub unsafe fn HandleAllocatingGetter_1024(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
    ApiTestFuzzer::Fuzz();
    for _ in 0..1024i32 {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_Local_String_(&mut String_::NewFromUtf8Literal_4(
            PropertyCallbackInfo_Value::GetIsolate(info),
            c"foo".as_ptr() as *const [i8; 4],
            new_string_type::kNormal,
        ))];
    }
    ReturnValue_Value::Set_String_(
        &mut PropertyCallbackInfo_Value::GetReturnValue(info),
        String_::NewFromUtf8Literal_4(
            PropertyCallbackInfo_Value::GetIsolate(info),
            c"foo".as_ptr() as *const [i8; 4],
            new_string_type::kNormal,
        ),
    );
}

pub unsafe fn HandleAllocatingGetter_1024_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
    HandleAllocatingGetter_1024(rt::same_bytes(p0), p1)
}

pub unsafe fn HandleAllocatingGetter_1(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
    ApiTestFuzzer::Fuzz();
    for _ in 0..1i32 {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_Local_String_(&mut String_::NewFromUtf8Literal_4(
            PropertyCallbackInfo_Value::GetIsolate(info),
            c"foo".as_ptr() as *const [i8; 4],
            new_string_type::kNormal,
        ))];
    }
    ReturnValue_Value::Set_String_(
        &mut PropertyCallbackInfo_Value::GetReturnValue(info),
        String_::NewFromUtf8Literal_4(
            PropertyCallbackInfo_Value::GetIsolate(info),
            c"foo".as_ptr() as *const [i8; 4],
            new_string_type::kNormal,
        ),
    );
}

pub unsafe fn HandleAllocatingGetter_1_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
    HandleAllocatingGetter_1(rt::same_bytes(p0), p1)
}

pub unsafe fn TestHandleScopePop() {
    let mut context = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _context = rt::guard(&raw mut context);
    let isolate = LocalContext::isolate(&raw const context);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
    Template::SetNativeDataProperty(
        Local_ObjectTemplate::op_arrow(&raw const obj) as *mut Template,
        Local_Name::new_String_(v8_str(c"one".as_ptr())),
        Some(HandleAllocatingGetter_1_plain),
        None,
        Local_Data::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    Template::SetNativeDataProperty(
        Local_ObjectTemplate::op_arrow(&raw const obj) as *mut Template,
        Local_Name::new_String_(v8_str(c"many".as_ptr())),
        Some(HandleAllocatingGetter_1024_plain),
        None,
        Local_Data::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    let inst = MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(
        Local_ObjectTemplate::op_arrow(&raw const obj),
        LocalContext::local(&raw const context),
    ));
    rt::check!(
        Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local_Object::op_arrow(&Context::Global(LocalContext::op_arrow(&raw mut context))),
            LocalContext::local(&raw const context),
            Local_Value::new_String_(v8_str(c"obj".as_ptr())),
            Local_Value::new_Object(inst)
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
    let _cmp = CmpEQImpl_i32_i32(count_before, count_after);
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
    rt::at_exit(register_test_HandleScopePop.p());
}

pub unsafe fn CheckAccessorArgsCorrect(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
    ValidateCallbackInfo_Value_PropertyCallbackInfo_Value_ref(info);
    rt::check!(
        PropertyCallbackInfo_Value::GetIsolate(info) == CcTest::isolate(),
        V8_Fatal,
        c"info.GetIsolate() == CcTest::isolate()"
    );
    rt::check!(Maybe_bool::FromJust(&mut Value::Equals(Local_Value::op_arrow(&PropertyCallbackInfo_Value::DataV2(info).As_Value()), Isolate::GetCurrentContext(PropertyCallbackInfo_Value::GetIsolate(info)), Local_Value::new_String_(v8_str(c"data".as_ptr())))), V8_Fatal, c"info.DataV2() .As<v8::Value>() ->Equals(info.GetIsolate()->GetCurrentContext(), v8_str(\"data\")) .FromJust()");
    ApiTestFuzzer::Fuzz();
    rt::check!(
        PropertyCallbackInfo_Value::GetIsolate(info) == CcTest::isolate(),
        V8_Fatal,
        c"info.GetIsolate() == CcTest::isolate()"
    );
    rt::check!(Maybe_bool::FromJust(&mut Value::Equals(Local_Value::op_arrow(&PropertyCallbackInfo_Value::DataV2(info).As_Value()), Isolate::GetCurrentContext(PropertyCallbackInfo_Value::GetIsolate(info)), Local_Value::new_String_(v8_str(c"data".as_ptr())))), V8_Fatal, c"info.DataV2() .As<v8::Value>() ->Equals(info.GetIsolate()->GetCurrentContext(), v8_str(\"data\")) .FromJust()");
    rt::check!(
        PropertyCallbackInfo_Value::GetIsolate(info) == CcTest::isolate(),
        V8_Fatal,
        c"info.GetIsolate() == CcTest::isolate()"
    );
    InvokeMajorGC(CcTest::heap());
    rt::check!(Maybe_bool::FromJust(&mut Value::Equals(Local_Value::op_arrow(&PropertyCallbackInfo_Value::DataV2(info).As_Value()), Isolate::GetCurrentContext(PropertyCallbackInfo_Value::GetIsolate(info)), Local_Value::new_String_(v8_str(c"data".as_ptr())))), V8_Fatal, c"info.DataV2() .As<v8::Value>() ->Equals(info.GetIsolate()->GetCurrentContext(), v8_str(\"data\")) .FromJust()");
    ReturnValue_Value::Set_i32(&mut PropertyCallbackInfo_Value::GetReturnValue(info), 17);
}

pub unsafe fn CheckAccessorArgsCorrect_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
    CheckAccessorArgsCorrect(rt::same_bytes(p0), p1)
}

pub unsafe fn TestDirectCall() {
    let mut context = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _context = rt::guard(&raw mut context);
    let isolate = LocalContext::isolate(&raw const context);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
    Template::SetNativeDataProperty(
        Local_ObjectTemplate::op_arrow(&raw const obj) as *mut Template,
        Local_Name::new_String_(v8_str(c"xxx".as_ptr())),
        Some(CheckAccessorArgsCorrect_plain),
        None,
        Local_Data::new_String_(v8_str(c"data".as_ptr())),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    let inst = MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(
        Local_ObjectTemplate::op_arrow(&raw const obj),
        LocalContext::local(&raw const context),
    ));
    rt::check!(
        Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local_Object::op_arrow(&Context::Global(LocalContext::op_arrow(&raw mut context))),
            LocalContext::local(&raw const context),
            Local_Value::new_String_(v8_str(c"obj".as_ptr())),
            Local_Value::new_Object(inst)
        )),
        V8_Fatal,
        c"context->Global()->Set(context.local(), v8_str(\"obj\"), inst).FromJust()"
    );
    let scr = v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut Script::Compile(
        LocalContext::local(&raw const context),
        v8_str(c"obj.xxx".as_ptr()),
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    for _ in 0..10i32 {
        let result = MaybeLocal_Value::ToLocalChecked(&mut Script::Run(
            v8_Local_Script_c65f6::op_arrow(&raw const scr),
            LocalContext::local(&raw const context),
        ));
        rt::check!(!result.base.base.IsEmpty(), V8_Fatal, c"!result.IsEmpty()");
        let _cmp = CmpEQImpl_i32_i32(
            17,
            Maybe_i32::FromJust(&mut Value::Int32Value(
                Local_Value::op_arrow(&raw const result),
                LocalContext::local(&raw const context),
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
    rt::at_exit(register_test_DirectCall.p());
}

pub unsafe fn EmptyGetter(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
    CheckAccessorArgsCorrect(name, info);
    ApiTestFuzzer::Fuzz();
    CheckAccessorArgsCorrect(name, info);
    ReturnValue_Value::Set_Value(&mut PropertyCallbackInfo_Value::GetReturnValue(info), Local_Value::new());
}

pub unsafe fn EmptyGetter_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
    EmptyGetter(rt::same_bytes(p0), p1)
}

pub unsafe fn TestEmptyResult() {
    let mut context = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _context = rt::guard(&raw mut context);
    let isolate = LocalContext::isolate(&raw const context);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
    Template::SetNativeDataProperty(
        Local_ObjectTemplate::op_arrow(&raw const obj) as *mut Template,
        Local_Name::new_String_(v8_str(c"xxx".as_ptr())),
        Some(EmptyGetter_plain),
        None,
        Local_Data::new_String_(v8_str(c"data".as_ptr())),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    let inst = MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(
        Local_ObjectTemplate::op_arrow(&raw const obj),
        LocalContext::local(&raw const context),
    ));
    rt::check!(
        Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local_Object::op_arrow(&Context::Global(LocalContext::op_arrow(&raw mut context))),
            LocalContext::local(&raw const context),
            Local_Value::new_String_(v8_str(c"obj".as_ptr())),
            Local_Value::new_Object(inst)
        )),
        V8_Fatal,
        c"context->Global()->Set(context.local(), v8_str(\"obj\"), inst).FromJust()"
    );
    let scr = v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut Script::Compile(
        LocalContext::local(&raw const context),
        v8_str(c"obj.xxx".as_ptr()),
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    for _ in 0..10i32 {
        let result = MaybeLocal_Value::ToLocalChecked(&mut Script::Run(
            v8_Local_Script_c65f6::op_arrow(&raw const scr),
            LocalContext::local(&raw const context),
        ));
        rt::check!(
            Local_Value::op_eq_Primitive(&raw const result, &Undefined(isolate)),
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
    rt::at_exit(register_test_EmptyResult.p());
}

pub unsafe fn TestNoReuseRegress() {
    // Check that the IC generated for the one test doesn't get reused
    // for the other.
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    {
        let obj = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
        Template::SetNativeDataProperty(
            Local_ObjectTemplate::op_arrow(&raw const obj) as *mut Template,
            Local_Name::new_String_(v8_str(c"xxx".as_ptr())),
            Some(EmptyGetter_plain),
            None,
            Local_Data::new_String_(v8_str(c"data".as_ptr())),
            None_,
            side_effect_type::kHasSideEffect,
            side_effect_type::kHasSideEffect,
        );
        let mut context = rt::room!(LocalContext);
        LocalContext::ctor(
            &raw mut context,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local_ObjectTemplate::new(),
            Local_Value::new(),
        );
        let _context = rt::guard(&raw mut context);
        let inst = MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local_ObjectTemplate::op_arrow(&raw const obj),
            LocalContext::local(&raw const context),
        ));
        rt::check!(
            Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                Local_Object::op_arrow(&Context::Global(LocalContext::op_arrow(&raw mut context))),
                LocalContext::local(&raw const context),
                Local_Value::new_String_(v8_str(c"obj".as_ptr())),
                Local_Value::new_Object(inst)
            )),
            V8_Fatal,
            c"context->Global() ->Set(context.local(), v8_str(\"obj\"), inst) .FromJust()"
        );
        let scr = v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut Script::Compile(
            LocalContext::local(&raw const context),
            v8_str(c"obj.xxx".as_ptr()),
            std::ptr::null_mut::<ScriptOrigin>(),
        ));
        for _ in 0..2i32 {
            let result = MaybeLocal_Value::ToLocalChecked(&mut Script::Run(
                v8_Local_Script_c65f6::op_arrow(&raw const scr),
                LocalContext::local(&raw const context),
            ));
            rt::check!(
                Local_Value::op_eq_Primitive(&raw const result, &Undefined(isolate)),
                V8_Fatal,
                c"result == v8::Undefined(isolate)"
            );
        }
    }
    {
        let obj = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
        Template::SetNativeDataProperty(
            Local_ObjectTemplate::op_arrow(&raw const obj) as *mut Template,
            Local_Name::new_String_(v8_str(c"xxx".as_ptr())),
            Some(CheckAccessorArgsCorrect_plain),
            None,
            Local_Data::new_String_(v8_str(c"data".as_ptr())),
            None_,
            side_effect_type::kHasSideEffect,
            side_effect_type::kHasSideEffect,
        );
        let mut context = rt::room!(LocalContext);
        LocalContext::ctor(
            &raw mut context,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local_ObjectTemplate::new(),
            Local_Value::new(),
        );
        let _context_2 = rt::guard(&raw mut context);
        let inst = MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local_ObjectTemplate::op_arrow(&raw const obj),
            LocalContext::local(&raw const context),
        ));
        rt::check!(
            Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                Local_Object::op_arrow(&Context::Global(LocalContext::op_arrow(&raw mut context))),
                LocalContext::local(&raw const context),
                Local_Value::new_String_(v8_str(c"obj".as_ptr())),
                Local_Value::new_Object(inst)
            )),
            V8_Fatal,
            c"context->Global() ->Set(context.local(), v8_str(\"obj\"), inst) .FromJust()"
        );
        let scr = v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut Script::Compile(
            LocalContext::local(&raw const context),
            v8_str(c"obj.xxx".as_ptr()),
            std::ptr::null_mut::<ScriptOrigin>(),
        ));
        for _ in 0..10i32 {
            let result = MaybeLocal_Value::ToLocalChecked(&mut Script::Run(
                v8_Local_Script_c65f6::op_arrow(&raw const scr),
                LocalContext::local(&raw const context),
            ));
            rt::check!(!result.base.base.IsEmpty(), V8_Fatal, c"!result.IsEmpty()");
            let _cmp = CmpEQImpl_i32_i32(
                17,
                Maybe_i32::FromJust(&mut Value::Int32Value(
                    Local_Value::op_arrow(&raw const result),
                    LocalContext::local(&raw const context),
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
    rt::at_exit(register_test_NoReuseRegress.p());
}

pub unsafe fn ThrowingGetAccessor(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
    ApiTestFuzzer::Fuzz();
    Isolate::ThrowException(
        PropertyCallbackInfo_Value::GetIsolate(info),
        Local_Value::new_String_(v8_str(c"g".as_ptr())),
    );
}

pub unsafe fn ThrowingGetAccessor_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
    ThrowingGetAccessor(rt::same_bytes(p0), p1)
}

pub unsafe fn ThrowingSetAccessor(name: Local_Name, value: Local_Value, info: *const PropertyCallbackInfo_Boolean) {
    Isolate::ThrowException(PropertyCallbackInfo_Boolean::GetIsolate(info), value);
}

pub unsafe fn ThrowingSetAccessor_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo_Boolean) {
    ThrowingSetAccessor(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

pub unsafe fn TestRegress1054726() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
    Template::SetNativeDataProperty(
        Local_ObjectTemplate::op_arrow(&raw const obj) as *mut Template,
        Local_Name::new_String_(v8_str(c"x".as_ptr())),
        Some(ThrowingGetAccessor_plain),
        Some(ThrowingSetAccessor_plain),
        Local_Data::new_Value(Local_Value::new()),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    rt::check!(Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(Local_Object::op_arrow(&Context::Global(LocalContext::op_arrow(&raw mut env))), LocalContext::local(&raw const env), Local_Value::new_String_(v8_str(c"obj".as_ptr())), Local_Value::new_Object(MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(Local_ObjectTemplate::op_arrow(&raw const obj), LocalContext::local(&raw const env)))))), V8_Fatal, c"env->Global() ->Set(env.local(), v8_str(\"obj\"), obj->NewInstance(env.local()).ToLocalChecked()) .FromJust()");
    // Use the throwing property setter/getter in a loop to force
    // the accessor ICs to be initialized.
    let mut result = Local_Value::new();
    result = MaybeLocal_Value::ToLocalChecked(&mut Script::Run(
        v8_Local_Script_c65f6::op_arrow(&v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut Script::Compile(
            LocalContext::local(&raw const env),
            v8_str(
                c"var result = '';for (var i = 0; i < 5; i++) {  try { obj.x; } catch (e) { result += e; }}; result"
                    .as_ptr(),
            ),
            std::ptr::null_mut::<ScriptOrigin>(),
        ))),
        LocalContext::local(&raw const env),
    ));
    rt::check!(
        Maybe_bool::FromJust(&mut Value::Equals(
            Local_String_::op_arrow(&v8_str(c"ggggg".as_ptr())) as *const Value,
            LocalContext::local(&raw const env),
            result
        )),
        V8_Fatal,
        c"v8_str(\"ggggg\")->Equals(env.local(), result).FromJust()"
    );
    result = MaybeLocal_Value::ToLocalChecked(&mut Script::Run(v8_Local_Script_c65f6::op_arrow(&v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut Script::Compile(LocalContext::local(&raw const env), v8_str(c"var result = '';for (var i = 0; i < 5; i++) {  try { obj.x = i; } catch (e) { result += e; }}; result".as_ptr()), std::ptr::null_mut::<ScriptOrigin>()))), LocalContext::local(&raw const env)));
    rt::check!(
        Maybe_bool::FromJust(&mut Value::Equals(
            Local_String_::op_arrow(&v8_str(c"01234".as_ptr())) as *const Value,
            LocalContext::local(&raw const env),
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
    rt::at_exit(register_test_Regress1054726.p());
}

pub unsafe fn AllocGetter(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
    ApiTestFuzzer::Fuzz();
    ReturnValue_Value::Set_Array(
        &mut PropertyCallbackInfo_Value::GetReturnValue(info),
        Array::New(PropertyCallbackInfo_Value::GetIsolate(info), 1000),
    );
}

pub unsafe fn AllocGetter_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
    AllocGetter(rt::same_bytes(p0), p1)
}

pub unsafe fn TestGc() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
    Template::SetNativeDataProperty(
        Local_ObjectTemplate::op_arrow(&raw const obj) as *mut Template,
        Local_Name::new_String_(v8_str(c"xxx".as_ptr())),
        Some(AllocGetter_plain),
        None,
        Local_Data::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    rt::check!(Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(Local_Object::op_arrow(&Context::Global(LocalContext::op_arrow(&raw mut env))), LocalContext::local(&raw const env), Local_Value::new_String_(v8_str(c"obj".as_ptr())), Local_Value::new_Object(MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(Local_ObjectTemplate::op_arrow(&raw const obj), LocalContext::local(&raw const env)))))), V8_Fatal, c"env->Global() ->Set(env.local(), v8_str(\"obj\"), obj->NewInstance(env.local()).ToLocalChecked()) .FromJust()");
    MaybeLocal_Value::ToLocalChecked(&mut Script::Run(v8_Local_Script_c65f6::op_arrow(&v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut Script::Compile(LocalContext::local(&raw const env), v8_str(c"var last = [];for (var i = 0; i < 2048; i++) {  var result = obj.xxx;  result[0] = last;  last = result;}".as_ptr()), std::ptr::null_mut::<ScriptOrigin>()))), LocalContext::local(&raw const env)));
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
    rt::at_exit(register_test_Gc.p());
}

pub unsafe fn StackCheck(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
    let isolate = PropertyCallbackInfo_Value::GetIsolate(info) as *mut crate::src::execution::isolate::Isolate;
    let mut iter = rt::room!(StackFrameIterator);
    StackFrameIterator::ctor(&raw mut iter, isolate);
    let mut i: i32 = 0;
    while !StackFrameIteratorBase::done(&raw const iter.base) {
        let frame = StackFrameIterator::frame(&raw const iter);
        if i == 0 {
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
        StackFrameIterator::Advance(&raw mut iter);
        i = i.wrapping_add(1);
    }
}

pub unsafe fn StackCheck_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) { StackCheck(rt::same_bytes(p0), p1) }

pub unsafe fn TestStackIteration() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
    StringStream::ClearMentionedObjectCache(isolate as *mut crate::src::execution::isolate::Isolate);
    Template::SetNativeDataProperty(
        Local_ObjectTemplate::op_arrow(&raw const obj) as *mut Template,
        Local_Name::new_String_(v8_str(c"xxx".as_ptr())),
        Some(StackCheck_plain),
        None,
        Local_Data::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    rt::check!(Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(Local_Object::op_arrow(&Context::Global(LocalContext::op_arrow(&raw mut env))), LocalContext::local(&raw const env), Local_Value::new_String_(v8_str(c"obj".as_ptr())), Local_Value::new_Object(MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(Local_ObjectTemplate::op_arrow(&raw const obj), LocalContext::local(&raw const env)))))), V8_Fatal, c"env->Global() ->Set(env.local(), v8_str(\"obj\"), obj->NewInstance(env.local()).ToLocalChecked()) .FromJust()");
    MaybeLocal_Value::ToLocalChecked(&mut Script::Run(
        v8_Local_Script_c65f6::op_arrow(&v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut Script::Compile(
            LocalContext::local(&raw const env),
            v8_str(c"function foo() {  return obj.xxx;}for (var i = 0; i < 100; i++) {  foo();}".as_ptr()),
            std::ptr::null_mut::<ScriptOrigin>(),
        ))),
        LocalContext::local(&raw const env),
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
    rt::at_exit(register_test_StackIteration.p());
}

pub unsafe fn AllocateHandles(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
    for _ in 0..kHandleBlockSize + 1 {
        Local_Value::New_Local_Value(PropertyCallbackInfo_Value::GetIsolate(info), Local_Value::new_Name(name));
    }
    ReturnValue_Value::Set_Integer(
        &mut PropertyCallbackInfo_Value::GetReturnValue(info),
        Integer::New(PropertyCallbackInfo_Value::GetIsolate(info), 100),
    );
}

pub unsafe fn AllocateHandles_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
    AllocateHandles(rt::same_bytes(p0), p1)
}

pub unsafe fn TestHandleScopeSegment() {
    // Check that we can return values past popping of handle scope
    // segments.
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
    Template::SetNativeDataProperty(
        Local_ObjectTemplate::op_arrow(&raw const obj) as *mut Template,
        Local_Name::new_String_(v8_str(c"xxx".as_ptr())),
        Some(AllocateHandles_plain),
        None,
        Local_Data::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    rt::check!(Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(Local_Object::op_arrow(&Context::Global(LocalContext::op_arrow(&raw mut env))), LocalContext::local(&raw const env), Local_Value::new_String_(v8_str(c"obj".as_ptr())), Local_Value::new_Object(MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(Local_ObjectTemplate::op_arrow(&raw const obj), LocalContext::local(&raw const env)))))), V8_Fatal, c"env->Global() ->Set(env.local(), v8_str(\"obj\"), obj->NewInstance(env.local()).ToLocalChecked()) .FromJust()");
    let result = MaybeLocal_Value::ToLocalChecked(&mut Script::Run(
        v8_Local_Script_c65f6::op_arrow(&v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut Script::Compile(
            LocalContext::local(&raw const env),
            v8_str(c"var result;for (var i = 0; i < 4; i++)  result = obj.xxx;result;".as_ptr()),
            std::ptr::null_mut::<ScriptOrigin>(),
        ))),
        LocalContext::local(&raw const env),
    ));
    let _cmp = CmpEQImpl_i32_i32(
        100,
        Maybe_i32::FromJust(&mut Value::Int32Value(
            Local_Value::op_arrow(&raw const result),
            LocalContext::local(&raw const env),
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
    rt::at_exit(register_test_HandleScopeSegment.p());
}

pub unsafe fn JSONStringifyEnumerator(info: *const PropertyCallbackInfo_Array) {
    let array = Array::New(PropertyCallbackInfo_Array::GetIsolate(info), 1);
    rt::check!(
        Maybe_bool::FromJust(&mut Object::Set(
            Local_Array::op_arrow(&raw const array) as *mut Object,
            Isolate::GetCurrentContext(PropertyCallbackInfo_Array::GetIsolate(info)),
            0,
            Local_Value::new_String_(v8_str(c"regress".as_ptr()))
        )),
        V8_Fatal,
        c"array->Set(info.GetIsolate()->GetCurrentContext(), 0, v8_str(\"regress\")) .FromJust()"
    );
    ReturnValue_Array::Set_Array(&mut PropertyCallbackInfo_Array::GetReturnValue(info), array);
}

pub unsafe fn JSONStringifyGetter(name: Local_Name, info: *const PropertyCallbackInfo_Value) -> Intercepted {
    ReturnValue_Value::Set_String_(
        &mut PropertyCallbackInfo_Value::GetReturnValue(info),
        v8_str(c"crbug-161028".as_ptr()),
    );
    intercepted::kYes
}

pub unsafe fn JSONStringifyGetter_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) -> Intercepted {
    JSONStringifyGetter(rt::same_bytes(p0), p1)
}

pub unsafe fn TestJSONStringifyNamedInterceptorObject() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
    ObjectTemplate::SetHandler(
        Local_ObjectTemplate::op_arrow(&raw const obj),
        &NamedPropertyHandlerConfiguration::new(
            Some(JSONStringifyGetter_plain),
            None,
            None,
            None,
            Some(JSONStringifyEnumerator),
            Local_Data::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::check!(Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(Local_Object::op_arrow(&Context::Global(LocalContext::op_arrow(&raw mut env))), LocalContext::local(&raw const env), Local_Value::new_String_(v8_str(c"obj".as_ptr())), Local_Value::new_Object(MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(Local_ObjectTemplate::op_arrow(&raw const obj), LocalContext::local(&raw const env)))))), V8_Fatal, c"env->Global() ->Set(env.local(), v8_str(\"obj\"), obj->NewInstance(env.local()).ToLocalChecked()) .FromJust()");
    let expected = v8_str(c"{\"regress\":\"crbug-161028\"}".as_ptr());
    rt::check!(
        Maybe_bool::FromJust(&mut Value::Equals(
            Local_Value::op_arrow(&CompileRun(c"JSON.stringify(obj)".as_ptr())),
            LocalContext::local(&raw const env),
            Local_Value::new_String_(expected)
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
    rt::at_exit(register_test_JSONStringifyNamedInterceptorObject.p());
}

pub static expected_current_context_global: rt::Global<Global_Context> = rt::Global::zeroed();

pub unsafe fn start_expected_current_context_global() { rt::at_exit(expected_current_context_global.p()); }

pub unsafe fn check_contexts(info: *const FunctionCallbackInfo_Value) {
    ApiTestFuzzer::Fuzz();
    let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
    let _cmp = CmpEQImpl_12b8(
        &PersistentBase_Context::Get(expected_current_context_global.p() as *const PersistentBase_Context, isolate),
        &Isolate::GetCurrentContext(isolate),
    );
    rt::check!(_cmp, V8_Fatal, c"expected_current_context_global.Get(isolate) == isolate->GetCurrentContext()");
}

pub unsafe fn TestAccessorPropertyCrossContext() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let fun = MaybeLocal_Function::ToLocalChecked(&mut Function::New(
        LocalContext::local(&raw const env),
        Some(check_contexts),
        Local_Data::new(),
        0,
        constructor_behavior::kAllow,
        side_effect_type::kHasSideEffect,
    ));
    let mut switch_context = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut switch_context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _switch_context = rt::guard(&raw mut switch_context);
    rt::check!(
        Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local_Object::op_arrow(&Context::Global(LocalContext::op_arrow(&raw mut switch_context))),
            LocalContext::local(&raw const switch_context),
            Local_Value::new_String_(v8_str(c"fun".as_ptr())),
            Local_Value::new_Function(fun)
        )),
        V8_Fatal,
        c"switch_context->Global() ->Set(switch_context.local(), v8_str(\"fun\"), fun) .FromJust()"
    );
    let mut try_catch = rt::room!(TryCatch);
    TryCatch::ctor(&raw mut try_catch, isolate);
    let _try_catch = rt::guard(&raw mut try_catch);
    PersistentBase_Context::Reset_Context(
        expected_current_context_global.p() as *mut PersistentBase_Context,
        isolate,
        &LocalContext::local(&raw const env),
    );
    CompileRun(c"var o = Object.create(null, { n: { get:fun } });for (var i = 0; i < 10; i++) o.n;".as_ptr());
    rt::check!(!TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"!try_catch.HasCaught()");
    PersistentBase_Context::Reset(expected_current_context_global.p() as *mut PersistentBase_Context);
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
    rt::at_exit(register_test_AccessorPropertyCrossContext.p());
}

pub unsafe fn TestGlobalObjectAccessor() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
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
                    Local_Value::op_deref(&MaybeLocal_Value::ToLocalChecked(&mut Script::Run(
                        v8_Local_Script_c65f6::op_arrow(&raw const check_getter),
                        LocalContext::local(&raw const env)
                    ))) as *const Data,
                    false
                )
                .op_deref()
            ),
            V8_Fatal,
            c"IsJSGlobalProxy(*v8::Utils::OpenDirectHandle( *check_getter->Run(env.local()).ToLocalChecked()))"
        );
    }
    for _ in 0..10i32 {
        rt::check!(
            IsJSGlobalProxy(
                Utils::OpenDirectHandle_Data_ptr(
                    Local_Value::op_deref(&MaybeLocal_Value::ToLocalChecked(&mut Script::Run(
                        v8_Local_Script_c65f6::op_arrow(&raw const check_setter),
                        LocalContext::local(&raw const env)
                    ))) as *const Data,
                    false
                )
                .op_deref()
            ),
            V8_Fatal,
            c"IsJSGlobalProxy(*v8::Utils::OpenDirectHandle( *check_setter->Run(env.local()).ToLocalChecked()))"
        );
    }
    for _ in 0..10i32 {
        rt::check!(
            IsJSGlobalProxy(
                Utils::OpenDirectHandle_Data_ptr(
                    Local_Value::op_deref(&MaybeLocal_Value::ToLocalChecked(&mut Script::Run(
                        v8_Local_Script_c65f6::op_arrow(&raw const check_getter),
                        LocalContext::local(&raw const env)
                    ))) as *const Data,
                    false
                )
                .op_deref()
            ),
            V8_Fatal,
            c"IsJSGlobalProxy(*v8::Utils::OpenDirectHandle( *check_getter->Run(env.local()).ToLocalChecked()))"
        );
        rt::check!(
            IsJSGlobalProxy(
                Utils::OpenDirectHandle_Data_ptr(
                    Local_Value::op_deref(&MaybeLocal_Value::ToLocalChecked(&mut Script::Run(
                        v8_Local_Script_c65f6::op_arrow(&raw const check_setter),
                        LocalContext::local(&raw const env)
                    ))) as *const Data,
                    false
                )
                .op_deref()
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
    rt::at_exit(register_test_GlobalObjectAccessor.p());
}

pub unsafe fn EmptyGenericGetter(name: Local_Name, info: *const PropertyCallbackInfo_Value) -> Intercepted {
    // The request is not intercepted so don't call ApiTestFuzzer::Fuzz() here.
    intercepted::kNo
}

pub unsafe fn EmptyGenericGetter_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) -> Intercepted {
    EmptyGenericGetter(rt::same_bytes(p0), p1)
}

pub unsafe fn OneProperty(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
    ApiTestFuzzer::Fuzz();
    ReturnValue_Value::Set_Number(&mut PropertyCallbackInfo_Value::GetReturnValue(info), v8_num(1.0));
}

pub unsafe fn OneProperty_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
    OneProperty(rt::same_bytes(p0), p1)
}

pub unsafe fn TestRegress433458() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
    ObjectTemplate::SetHandler(
        Local_ObjectTemplate::op_arrow(&raw const obj),
        &NamedPropertyHandlerConfiguration::new(
            Some(EmptyGenericGetter_plain),
            None,
            None,
            None,
            None,
            Local_Data::new(),
            property_handler_flags::kNone,
        ),
    );
    Template::SetNativeDataProperty(
        Local_ObjectTemplate::op_arrow(&raw const obj) as *mut Template,
        Local_Name::new_String_(v8_str(c"prop".as_ptr())),
        Some(OneProperty_plain),
        None,
        Local_Data::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    rt::check!(Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(Local_Object::op_arrow(&Context::Global(LocalContext::op_arrow(&raw mut env))), LocalContext::local(&raw const env), Local_Value::new_String_(v8_str(c"obj".as_ptr())), Local_Value::new_Object(MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(Local_ObjectTemplate::op_arrow(&raw const obj), LocalContext::local(&raw const env)))))), V8_Fatal, c"env->Global() ->Set(env.local(), v8_str(\"obj\"), obj->NewInstance(env.local()).ToLocalChecked()) .FromJust()");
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
    rt::at_exit(register_test_Regress433458.p());
}

pub static security_check_value: rt::Global<bool> = rt::Global::new(false);

pub unsafe fn SecurityTestCallback(
    accessing_context: Local_Context,
    accessed_object: Local_Object,
    data: Local_Value,
) -> bool {
    *security_check_value.p()
}

pub unsafe fn SecurityTestCallback_plain(p0: usize, p1: usize, p2: usize) -> bool {
    SecurityTestCallback(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe fn TestPrototypeGetterAccessCheck() {
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let fun_templ = FunctionTemplate::New(
        isolate,
        None,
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
    let getter_templ = FunctionTemplate::New(
        isolate,
        Some(handle_property),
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
    FunctionTemplate::SetAcceptAnyReceiver(Local_FunctionTemplate::op_arrow(&raw const getter_templ), false);
    Template::SetAccessorProperty(
        Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
            &raw const fun_templ,
        ))) as *mut Template,
        Local_Name::new_String_(v8_str(c"foo".as_ptr())),
        getter_templ,
        Local_FunctionTemplate::new(),
        None_,
    );
    let obj_templ = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
    ObjectTemplate::SetAccessCheckCallback(
        Local_ObjectTemplate::op_arrow(&raw const obj_templ),
        Some(SecurityTestCallback_plain),
        Local_Value::new(),
    );
    rt::check!(Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(Local_Object::op_arrow(&Context::Global(LocalContext::op_arrow(&raw mut env))), LocalContext::local(&raw const env), Local_Value::new_String_(v8_str(c"Fun".as_ptr())), Local_Value::new_Function(MaybeLocal_Function::ToLocalChecked(&mut FunctionTemplate::GetFunction(Local_FunctionTemplate::op_arrow(&raw const fun_templ), LocalContext::local(&raw const env)))))), V8_Fatal, c"env->Global() ->Set(env.local(), v8_str(\"Fun\"), fun_templ->GetFunction(env.local()).ToLocalChecked()) .FromJust()");
    rt::check!(Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(Local_Object::op_arrow(&Context::Global(LocalContext::op_arrow(&raw mut env))), LocalContext::local(&raw const env), Local_Value::new_String_(v8_str(c"obj".as_ptr())), Local_Value::new_Object(MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(Local_ObjectTemplate::op_arrow(&raw const obj_templ), LocalContext::local(&raw const env)))))), V8_Fatal, c"env->Global() ->Set(env.local(), v8_str(\"obj\"), obj_templ->NewInstance(env.local()).ToLocalChecked()) .FromJust()");
    rt::check!(Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(Local_Object::op_arrow(&Context::Global(LocalContext::op_arrow(&raw mut env))), LocalContext::local(&raw const env), Local_Value::new_String_(v8_str(c"obj2".as_ptr())), Local_Value::new_Object(MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(Local_ObjectTemplate::op_arrow(&raw const obj_templ), LocalContext::local(&raw const env)))))), V8_Fatal, c"env->Global() ->Set(env.local(), v8_str(\"obj2\"), obj_templ->NewInstance(env.local()).ToLocalChecked()) .FromJust()");
    *security_check_value.p() = true;
    CompileRun(c"var proto = new Fun();".as_ptr());
    CompileRun(c"obj.__proto__ = proto;".as_ptr());
    ExpectInt32(c"proto.foo".as_ptr(), 907);
    // Test direct.
    *security_check_value.p() = true;
    ExpectInt32(c"obj.foo".as_ptr(), 907);
    *security_check_value.p() = false;
    {
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, isolate);
        let _try_catch = rt::guard(&raw mut try_catch);
        CompileRun(c"obj.foo".as_ptr());
        rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
    }
    // Test through call.
    *security_check_value.p() = true;
    ExpectInt32(c"proto.__lookupGetter__('foo').call(obj)".as_ptr(), 907);
    *security_check_value.p() = false;
    {
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, isolate);
        let _try_catch_2 = rt::guard(&raw mut try_catch);
        CompileRun(c"proto.__lookupGetter__('foo').call(obj)".as_ptr());
        rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
    }
    // Test ics.
    CompileRun(c"function f() {   var x;  for (var i = 0; i < 4; i++) {    x = obj.foo;  }  return x;};%PrepareFunctionForOptimization(f);".as_ptr());
    *security_check_value.p() = true;
    ExpectInt32(c"f()".as_ptr(), 907);
    *security_check_value.p() = false;
    {
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, isolate);
        let _try_catch_3 = rt::guard(&raw mut try_catch);
        CompileRun(c"f();".as_ptr());
        rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
    }
    // Test TurboFan.
    CompileRun(c"%OptimizeFunctionOnNextCall(f);".as_ptr());
    *security_check_value.p() = true;
    ExpectInt32(c"f()".as_ptr(), 907);
    *security_check_value.p() = false;
    {
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, isolate);
        let _try_catch_4 = rt::guard(&raw mut try_catch);
        CompileRun(c"f();".as_ptr());
        rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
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
    rt::at_exit(register_test_PrototypeGetterAccessCheck.p());
}

pub unsafe fn TestObjectSetLazyDataProperty() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = Object::New(isolate);
    rt::check!(
        Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local_Object::op_arrow(&Context::Global(LocalContext::op_arrow(&raw mut env))),
            LocalContext::local(&raw const env),
            Local_Value::new_String_(v8_str(c"obj".as_ptr())),
            Local_Value::new_Object(obj)
        )),
        V8_Fatal,
        c"env->Global()->Set(env.local(), v8_str(\"obj\"), obj).FromJust()"
    );
    // Despite getting the property multiple times, the getter should only be
    // called once and data property reads should continue to produce the same
    // value.
    *TestObjectSetLazyDataProperty_getter_call_count.p() = 0;
    let mut result = Object::SetLazyDataProperty(
        Local_Object::op_arrow(&raw const obj),
        LocalContext::local(&raw const env),
        Local_Name::new_String_(v8_str(c"foo".as_ptr())),
        TestObjectSetLazyDataProperty_Lambda_844::to_fn(&TestObjectSetLazyDataProperty_Lambda_844 { _empty: 0 }),
        Local_Data::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    rt::check!(Maybe_bool::FromJust_const(&raw const result), V8_Fatal, c"result.FromJust()");
    let _cmp = CmpEQImpl_i32_i32(0, *TestObjectSetLazyDataProperty_getter_call_count.p());
    rt::check!(_cmp, V8_Fatal, c"0 == getter_call_count");
    for _ in 0..2i32 {
        ExpectInt32(c"obj.foo".as_ptr(), 1);
        let _cmp = CmpEQImpl_i32_i32(1, *TestObjectSetLazyDataProperty_getter_call_count.p());
        rt::check!(_cmp, V8_Fatal, c"1 == getter_call_count");
    }
    // Setting should overwrite the data property.
    result = Object::SetLazyDataProperty(
        Local_Object::op_arrow(&raw const obj),
        LocalContext::local(&raw const env),
        Local_Name::new_String_(v8_str(c"bar".as_ptr())),
        TestObjectSetLazyDataProperty_Lambda_858::to_fn(&TestObjectSetLazyDataProperty_Lambda_858 { _empty: 0 }),
        Local_Data::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    rt::check!(Maybe_bool::FromJust_const(&raw const result), V8_Fatal, c"result.FromJust()");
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
    rt::at_exit(register_test_ObjectSetLazyDataProperty.p());
}

// Despite getting the property multiple times, the getter should only be
// called once and data property reads should continue to produce the same
// value.
pub static TestObjectSetLazyDataProperty_getter_call_count: rt::Global<i32> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestObjectSetLazyDataProperty_Lambda_844 {
    pub _empty: u8,
}

impl TestObjectSetLazyDataProperty_Lambda_844 {
    #[inline]
    pub unsafe fn __invoke(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
        Self::call(std::ptr::null::<Self>(), name, info);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
        Self::__invoke(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo_Value)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, name: Local_Name, info: *const PropertyCallbackInfo_Value) {
        *TestObjectSetLazyDataProperty_getter_call_count.p() =
            (*TestObjectSetLazyDataProperty_getter_call_count.p()).wrapping_add(1);
        ReturnValue_Value::Set_i32(
            &mut PropertyCallbackInfo_Value::GetReturnValue(info),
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
    pub unsafe fn __invoke(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
        Self::call(std::ptr::null::<Self>(), name, info);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
        Self::__invoke(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo_Value)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, name: Local_Name, info: *const PropertyCallbackInfo_Value) {
        V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"false".as_ptr()))
    }
}

pub unsafe fn TestGlobalObjectSetLazyDataProperty() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = Context::Global(LocalContext::op_arrow(&raw mut env));
    rt::check!(
        Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local_Object::op_arrow(&Context::Global(LocalContext::op_arrow(&raw mut env))),
            LocalContext::local(&raw const env),
            Local_Value::new_String_(v8_str(c"obj".as_ptr())),
            Local_Value::new_Object(obj)
        )),
        V8_Fatal,
        c"env->Global()->Set(env.local(), v8_str(\"obj\"), obj).FromJust()"
    );
    // Despite getting the property multiple times, the getter should only be
    // called once and data property reads should continue to produce the same
    // value.
    *TestGlobalObjectSetLazyDataProperty_getter_call_count.p() = 0;
    let mut result = Object::SetLazyDataProperty(
        Local_Object::op_arrow(&raw const obj),
        LocalContext::local(&raw const env),
        Local_Name::new_String_(v8_str(c"foo".as_ptr())),
        TestGlobalObjectSetLazyDataProperty_Lambda_879::to_fn(&TestGlobalObjectSetLazyDataProperty_Lambda_879 {
            _empty: 0,
        }),
        Local_Data::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    rt::check!(Maybe_bool::FromJust_const(&raw const result), V8_Fatal, c"result.FromJust()");
    let _cmp = CmpEQImpl_i32_i32(0, *TestGlobalObjectSetLazyDataProperty_getter_call_count.p());
    rt::check!(_cmp, V8_Fatal, c"0 == getter_call_count");
    for _ in 0..2i32 {
        ExpectInt32(c"obj.foo".as_ptr(), 1);
        let _cmp = CmpEQImpl_i32_i32(1, *TestGlobalObjectSetLazyDataProperty_getter_call_count.p());
        rt::check!(_cmp, V8_Fatal, c"1 == getter_call_count");
    }
    // Try with contextful access.
    *TestGlobalObjectSetLazyDataProperty_getter_call_count.p() = 0;
    result = Object::SetLazyDataProperty(
        Local_Object::op_arrow(&raw const obj),
        LocalContext::local(&raw const env),
        Local_Name::new_String_(v8_str(c"foo2".as_ptr())),
        TestGlobalObjectSetLazyDataProperty_Lambda_894::to_fn(&TestGlobalObjectSetLazyDataProperty_Lambda_894 {
            _empty: 0,
        }),
        Local_Data::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    rt::check!(Maybe_bool::FromJust_const(&raw const result), V8_Fatal, c"result.FromJust()");
    let _cmp = CmpEQImpl_i32_i32(0, *TestGlobalObjectSetLazyDataProperty_getter_call_count.p());
    rt::check!(_cmp, V8_Fatal, c"0 == getter_call_count");
    for _ in 0..2i32 {
        ExpectInt32(c"var foo2; foo2".as_ptr(), 1);
        let _cmp = CmpEQImpl_i32_i32(1, *TestGlobalObjectSetLazyDataProperty_getter_call_count.p());
        rt::check!(_cmp, V8_Fatal, c"1 == getter_call_count");
    }
    // Setting should overwrite the data property.
    result = Object::SetLazyDataProperty(
        Local_Object::op_arrow(&raw const obj),
        LocalContext::local(&raw const env),
        Local_Name::new_String_(v8_str(c"bar".as_ptr())),
        TestGlobalObjectSetLazyDataProperty_Lambda_908::to_fn(&TestGlobalObjectSetLazyDataProperty_Lambda_908 {
            _empty: 0,
        }),
        Local_Data::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    rt::check!(Maybe_bool::FromJust_const(&raw const result), V8_Fatal, c"result.FromJust()");
    ExpectInt32(c"obj.bar = -1; obj.bar;".as_ptr(), -1);
    // Try with contextful access.
    result = Object::SetLazyDataProperty(
        Local_Object::op_arrow(&raw const obj),
        LocalContext::local(&raw const env),
        Local_Name::new_String_(v8_str(c"bar2".as_ptr())),
        TestGlobalObjectSetLazyDataProperty_Lambda_917::to_fn(&TestGlobalObjectSetLazyDataProperty_Lambda_917 {
            _empty: 0,
        }),
        Local_Data::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    rt::check!(Maybe_bool::FromJust_const(&raw const result), V8_Fatal, c"result.FromJust()");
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
    rt::at_exit(register_test_GlobalObjectSetLazyDataProperty.p());
}

// Despite getting the property multiple times, the getter should only be
// called once and data property reads should continue to produce the same
// value.
pub static TestGlobalObjectSetLazyDataProperty_getter_call_count: rt::Global<i32> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestGlobalObjectSetLazyDataProperty_Lambda_879 {
    pub _empty: u8,
}

impl TestGlobalObjectSetLazyDataProperty_Lambda_879 {
    #[inline]
    pub unsafe fn __invoke(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
        Self::call(std::ptr::null::<Self>(), name, info);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
        Self::__invoke(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo_Value)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, name: Local_Name, info: *const PropertyCallbackInfo_Value) {
        *TestGlobalObjectSetLazyDataProperty_getter_call_count.p() =
            (*TestGlobalObjectSetLazyDataProperty_getter_call_count.p()).wrapping_add(1);
        ReturnValue_Value::Set_i32(
            &mut PropertyCallbackInfo_Value::GetReturnValue(info),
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
    pub unsafe fn __invoke(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
        Self::call(std::ptr::null::<Self>(), name, info);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
        Self::__invoke(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo_Value)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, name: Local_Name, info: *const PropertyCallbackInfo_Value) {
        *TestGlobalObjectSetLazyDataProperty_getter_call_count.p() =
            (*TestGlobalObjectSetLazyDataProperty_getter_call_count.p()).wrapping_add(1);
        ReturnValue_Value::Set_i32(
            &mut PropertyCallbackInfo_Value::GetReturnValue(info),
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
    pub unsafe fn __invoke(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
        Self::call(std::ptr::null::<Self>(), name, info);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
        Self::__invoke(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo_Value)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, name: Local_Name, info: *const PropertyCallbackInfo_Value) {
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
    pub unsafe fn __invoke(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
        Self::call(std::ptr::null::<Self>(), name, info);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
        Self::__invoke(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo_Value)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, name: Local_Name, info: *const PropertyCallbackInfo_Value) {
        V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"false".as_ptr()))
    }
}

pub unsafe fn TestObjectSetLazyDataPropertyForIndex_LocalContext_ref(env: *mut LocalContext, obj: Local_Object) {
    rt::check!(
        Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local_Object::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
            LocalContext::local(env),
            Local_Value::new_String_(v8_str(c"obj".as_ptr())),
            Local_Value::new_Object(obj)
        )),
        V8_Fatal,
        c"env->Global()->Set(env.local(), v8_str(\"obj\"), obj).FromJust()"
    );
    *TestObjectSetLazyDataPropertyForIndex_getter_call_count.p() = 0;
    let result = Object::SetLazyDataProperty(
        Local_Object::op_arrow(&raw const obj),
        LocalContext::local(env),
        Local_Name::new_String_(v8_str(c"1".as_ptr())),
        TestObjectSetLazyDataPropertyForIndex_Lambda::to_fn(&TestObjectSetLazyDataPropertyForIndex_Lambda {
            _empty: 0,
        }),
        Local_Data::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    rt::check!(Maybe_bool::FromJust_const(&raw const result), V8_Fatal, c"result.FromJust()");
    let _cmp = CmpEQImpl_i32_i32(0, *TestObjectSetLazyDataPropertyForIndex_getter_call_count.p());
    rt::check!(_cmp, V8_Fatal, c"0 == getter_call_count");
    for _ in 0..2i32 {
        ExpectInt32(c"obj[1]".as_ptr(), 1);
        let _cmp = CmpEQImpl_i32_i32(1, *TestObjectSetLazyDataPropertyForIndex_getter_call_count.p());
        rt::check!(_cmp, V8_Fatal, c"1 == getter_call_count");
    }
}

pub static TestObjectSetLazyDataPropertyForIndex_getter_call_count: rt::Global<i32> = rt::Global::zeroed();

impl TestObjectSetLazyDataPropertyForIndex_Lambda {
    #[inline]
    pub unsafe fn __invoke(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
        Self::call(std::ptr::null::<Self>(), name, info);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
        Self::__invoke(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo_Value)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, name: Local_Name, info: *const PropertyCallbackInfo_Value) {
        *TestObjectSetLazyDataPropertyForIndex_getter_call_count.p() =
            (*TestObjectSetLazyDataPropertyForIndex_getter_call_count.p()).wrapping_add(1);
        ReturnValue_Value::Set_i32(
            &mut PropertyCallbackInfo_Value::GetReturnValue(info),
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
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = Object::New(isolate);
    TestObjectSetLazyDataPropertyForIndex_LocalContext_ref(&raw mut env, obj);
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
    rt::at_exit(register_test_ObjectSetLazyDataPropertyForIndex.p());
}

pub unsafe fn TestGlobalObjectSetLazyDataPropertyForIndex() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    TestObjectSetLazyDataPropertyForIndex_LocalContext_ref(
        &raw mut env,
        Context::Global(LocalContext::op_arrow(&raw mut env)),
    );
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
    rt::at_exit(register_test_GlobalObjectSetLazyDataPropertyForIndex.p());
}

pub unsafe fn TestObjectTemplateSetLazyPropertySurvivesIC() {
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Isolate::GetCurrentContext(isolate);
    let templ = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
    Template::SetLazyDataProperty(
        Local_ObjectTemplate::op_arrow(&raw const templ) as *mut Template,
        Local_Name::new_String_(v8_str(c"foo".as_ptr())),
        TestObjectTemplateSetLazyPropertySurvivesIC_Lambda::to_fn(
            &TestObjectTemplateSetLazyPropertySurvivesIC_Lambda { _empty: 0 },
        ),
        Local_Data::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    let f: Local_Function =
        CompileRun(c"function f(obj) {  obj.foo;  obj.foo;};%PrepareFunctionForOptimization(f);f".as_ptr())
            .As_Function();
    let mut obj = Local_Value::new_Object(MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(
        Local_ObjectTemplate::op_arrow(&raw const templ),
        context,
    )));
    MaybeLocal_Value::ToLocalChecked(&mut Function::Call(
        Local_Function::op_arrow(&raw const f),
        context,
        Local_Value::new_Object(Context::Global(Local_Context::op_arrow(&raw const context))),
        1,
        &raw mut obj,
    ));
    let _cmp = CmpEQImpl_i32_i32(*TestObjectTemplateSetLazyPropertySurvivesIC_getter_call_count.p(), 1);
    rt::check!(_cmp, V8_Fatal, c"getter_call_count == 1");
    obj = Local_Value::new_Object(MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(
        Local_ObjectTemplate::op_arrow(&raw const templ),
        context,
    )));
    MaybeLocal_Value::ToLocalChecked(&mut Function::Call(
        Local_Function::op_arrow(&raw const f),
        context,
        Local_Value::new_Object(Context::Global(Local_Context::op_arrow(&raw const context))),
        1,
        &raw mut obj,
    ));
    let _cmp = CmpEQImpl_i32_i32(*TestObjectTemplateSetLazyPropertySurvivesIC_getter_call_count.p(), 2);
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
    rt::at_exit(register_test_ObjectTemplateSetLazyPropertySurvivesIC.p());
}

pub static TestObjectTemplateSetLazyPropertySurvivesIC_getter_call_count: rt::Global<i32> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestObjectTemplateSetLazyPropertySurvivesIC_Lambda {
    pub _empty: u8,
}

impl TestObjectTemplateSetLazyPropertySurvivesIC_Lambda {
    #[inline]
    pub unsafe fn __invoke(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
        Self::call(std::ptr::null::<Self>(), name, info);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
        Self::__invoke(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo_Value)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, name: Local_Name, info: *const PropertyCallbackInfo_Value) {
        *TestObjectTemplateSetLazyPropertySurvivesIC_getter_call_count.p() =
            (*TestObjectTemplateSetLazyPropertySurvivesIC_getter_call_count.p()).wrapping_add(1);
        ReturnValue_Value::Set_i32(
            &mut PropertyCallbackInfo_Value::GetReturnValue(info),
            *TestObjectTemplateSetLazyPropertySurvivesIC_getter_call_count.p(),
        );
    }
}
