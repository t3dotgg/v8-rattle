// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-api-interceptors.cc

use crate::imports::{strcmp, strncmp};
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_exception::{ExceptionContext, ExceptionPropagationMessage, TryCatch, exception_context};
use crate::include::v8_external::External;
use crate::include::v8_fast_api_calls::{CFunction, FastApiCallbackOptions, c_function_info_int64_representation};
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo, ReturnValue};
use crate::include::v8_isolate::{Isolate, Isolate_CreateParams, Isolate_Scope};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::{Message, ScriptOrigin};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{
    DontDelete, DontEnum, None_, Object, Private, PropertyAttribute, PropertyDescriptor, ReadOnly, side_effect_type,
};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_platform::{PageAllocator, PageAllocator_vtable};
use crate::include::v8_primitive::{Boolean, Int32, Integer, Name, Number, String_, String__Utf8Value, Symbol};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{
    FunctionTemplate, IndexedPropertyHandlerConfiguration, Intercepted, NamedPropertyHandlerConfiguration,
    ObjectTemplate, PropertyHandlerFlags, Signature, Template, constructor_behavior, intercepted,
    property_handler_flags,
};
use crate::include::v8_value::Value;
use crate::lib::__iterator::distance::__Cr_distance_T_T_73_d2a2d;
use crate::lib::__iterator::wrap_iter::__Cr_op_eq_T_T_bc68b;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__tuple::ignore::{__ignore_type, ignore_};
use crate::lib::__vector::vector::{vector_4d61, vector_i32, vector_string};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::initializer_list::initializer_list;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753, strstr_i8_ptr_i8_ptr_f5909,
};
use crate::opaque::HeapObjectSizeTag;
use crate::src::api::api::Utils;
use crate::src::base::logging::{
    CmpEQImpl_bool_bool, CmpEQImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_5d25d,
    base_CmpEQImpl_T_T_424_88ed3, base_CmpEQImpl_T_i32_455_c5fa3,
};
use crate::src::base::macros::Use;
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::src::base::strings::SNPrintF;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{kAcquireLoad, kMaxUInt32};
use crate::src::copies::lib::__algorithm::find::find___wrap_iter_i32_ptr_i32;
use crate::src::debug::debug_interface::{EvaluateGlobal, evaluate_global_mode};
use crate::src::flags::flags::{FlagList, FlagValue, FlagValues, v8_flags};
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_31341;
use crate::src::objects::contexts::{NativeContext, ScriptContextTable};
use crate::src::objects::fixed_array::TaggedArrayBase_442b;
use crate::src::objects::heap_object::{HeapObject, IsJSGlobalProxy_Tagged_HeapObject};
use crate::src::objects::js_objects::{JSGlobalObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::oddball::Null;
use crate::src::objects::property_details::ABSENT;
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::runtime::runtime::optimization_status;
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::src::utils::allocation::GetPlatformPageAllocator;
use crate::test_::cctest::cctest::{
    ApiTestFuzzer, CcTest, CompileRun, CompileRun_Local_Context_i8_ptr, ExpectBoolean, ExpectFalse, ExpectInt32,
    ExpectString, ExpectTrue, ExpectUndefined, LocalContext, RegisterThreadedTest, v8_compile, v8_num, v8_run_bool,
    v8_run_int32, v8_run_int32value, v8_str, v8_uint,
};
use crate::test_::cctest::copies::src::base::logging::CmpEQImpl_3735;
use crate::test_::cctest::heap::heap_utils::InvokeMajorGC;
use crate::test_::cctest::test_api::{
    CheckReturnValue_PropertyCallbackInfo_Array, CheckReturnValue_PropertyCallbackInfo_Boolean,
    CheckReturnValue_PropertyCallbackInfo_Integer, CheckReturnValue_PropertyCallbackInfo_Value, GetData, MakeData,
};
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_string_ref_string_ref;
use crate::third_party::libc__::src::src::string::to_string_i32;

pub const kApiInterceptorTag: u16 = 1;

pub unsafe fn Returns42(info: *const FunctionCallbackInfo<Value>) {
    ReturnValue::<Value>::Set_i32(
        &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        42,
    );
}

pub unsafe fn Return239Callback(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
    ApiTestFuzzer::Fuzz();
    CheckReturnValue_PropertyCallbackInfo_Value(
        info,
        rt::fn_address(Return239Callback_plain as unsafe fn(usize, *const PropertyCallbackInfo<Value>)),
    );
    ReturnValue::<Value>::Set_T::<String_>(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        v8_str(c"bad value".as_ptr()),
    );
    ReturnValue::<Value>::Set_T::<Number>(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        v8_num(239.0),
    );
}

pub unsafe fn Return239Callback_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    Return239Callback(rt::same_bytes(p0), p1)
}

pub unsafe fn EmptyInterceptorGetter(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    intercepted::kNo
}

pub unsafe fn EmptyInterceptorGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    EmptyInterceptorGetter(rt::same_bytes(p0), p1)
}

pub unsafe fn EmptyInterceptorSetter(
    name: Local<Name>,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    intercepted::kNo
}

pub unsafe fn EmptyInterceptorSetter_plain(
    p0: usize,
    p1: usize,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    EmptyInterceptorSetter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

pub unsafe fn EmptyInterceptorQuery(name: Local<Name>, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    intercepted::kNo
}

pub unsafe fn EmptyInterceptorQuery_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    EmptyInterceptorQuery(rt::same_bytes(p0), p1)
}

pub unsafe fn EmptyInterceptorDeleter(name: Local<Name>, info: *const PropertyCallbackInfo<Boolean>) -> Intercepted {
    intercepted::kNo
}

pub unsafe fn EmptyInterceptorDeleter_plain(p0: usize, p1: *const PropertyCallbackInfo<Boolean>) -> Intercepted {
    EmptyInterceptorDeleter(rt::same_bytes(p0), p1)
}

pub unsafe fn EmptyInterceptorEnumerator(info: *const PropertyCallbackInfo<Array>) {}

pub unsafe fn EmptyInterceptorDefinerWithSideEffect(
    name: Local<Name>,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    ApiTestFuzzer::Fuzz();
    let result = CompileRun(c"interceptor_definer_side_effect()".as_ptr());
    if !Value::IsNull(Local::<Value>::op_arrow(&raw const result)) {
        return intercepted::kYes;
    }
    intercepted::kNo
}

pub unsafe fn EmptyInterceptorDefinerWithSideEffect_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    EmptyInterceptorDefinerWithSideEffect(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn SimpleGetterImpl(name_str: Local<String_>, info: *const FunctionCallbackInfo<Value>) {
    let self_ = FunctionCallbackInfo::<Value>::This::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
    >(info);
    ReturnValue::<Value>::Set_T::<Value>(
        &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&raw const self_),
            Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info)),
            Local::<Value>::new_T_373::<String_>(String_::Concat(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                v8_str(c"accessor_".as_ptr()),
                name_str,
            )),
        )),
    );
}

pub unsafe fn SimpleSetterImpl(name_str: Local<String_>, info: *const FunctionCallbackInfo<Value>) {
    let self_ = FunctionCallbackInfo::<Value>::This::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
    >(info);
    let value = FunctionCallbackInfo::<Value>::op_index::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info, 0);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&raw const self_),
        Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info)),
        Local::<Value>::new_T_373::<String_>(String_::Concat(
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            v8_str(c"accessor_".as_ptr()),
            name_str,
        )),
        value,
    ));
}

pub unsafe fn SimpleGetterCallback(args: *const FunctionCallbackInfo<Value>) {
    let name_str = FunctionCallbackInfo::<Value>::DataV2::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(args)
    .v8_As_const_432_fa655::<Value>()
    .v8_As_const_432_fa655::<String_>();
    SimpleGetterImpl(name_str, args);
}

pub unsafe fn SimpleSetterCallback(info: *const FunctionCallbackInfo<Value>) {
    let name_str = FunctionCallbackInfo::<Value>::DataV2::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info)
    .v8_As_const_432_fa655::<Value>()
    .v8_As_const_432_fa655::<String_>();
    SimpleSetterImpl(name_str, info);
}

pub unsafe fn SymbolGetterCallback(info: *const FunctionCallbackInfo<Value>) {
    let name = FunctionCallbackInfo::<Value>::DataV2::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info)
    .v8_As_const_432_fa655::<Value>()
    .v8_As_const_432_fa655::<Name>();
    rt::check!(
        Value::IsSymbol(Local::<Name>::op_arrow(&raw const name) as *const Value),
        V8_Fatal,
        c"name->IsSymbol()"
    );
    let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    let sym = name.v8_As_const_432_fa655::<Symbol>();
    if Value::IsUndefined(Local::<Value>::op_arrow(&Symbol::Description(
        Local::<Symbol>::op_arrow(&raw const sym),
        isolate,
    ))) {
        return;
    }
    SimpleGetterImpl(
        Symbol::Description(Local::<Symbol>::op_arrow(&raw const sym), isolate).v8_As_const_432_fa655::<String_>(),
        info,
    );
}

pub unsafe fn SymbolSetterCallback(info: *const FunctionCallbackInfo<Value>) {
    let name = FunctionCallbackInfo::<Value>::DataV2::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info)
    .v8_As_const_432_fa655::<Value>()
    .v8_As_const_432_fa655::<Name>();
    rt::check!(
        Value::IsSymbol(Local::<Name>::op_arrow(&raw const name) as *const Value),
        V8_Fatal,
        c"name->IsSymbol()"
    );
    let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    let sym = name.v8_As_const_432_fa655::<Symbol>();
    if Value::IsUndefined(Local::<Value>::op_arrow(&Symbol::Description(
        Local::<Symbol>::op_arrow(&raw const sym),
        isolate,
    ))) {
        return;
    }
    SimpleSetterImpl(
        Symbol::Description(Local::<Symbol>::op_arrow(&raw const sym), isolate).v8_As_const_432_fa655::<String_>(),
        info,
    );
}

pub unsafe fn InterceptorGetter(generic_name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    if Value::IsSymbol(Local::<Name>::op_arrow(&raw const generic_name) as *const Value) {
        return intercepted::kNo;
    }
    let name = generic_name.v8_As_const_432_fa655::<String_>();
    rt::local!(utf8, String__Utf8Value);
    String__Utf8Value::ctor(
        utf8,
        PropertyCallbackInfo::<Value>::GetIsolate::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info),
        Local::<Value>::new_T_373::<String_>(name),
    );
    let _utf8 = rt::guard(utf8);
    let name_str = String__Utf8Value::op_deref(utf8);
    let mut prefix: [i8; 13] = const { rt::chars(b"interceptor_") };
    let mut i: i32 = 0;
    while *name_str.offset(i as isize) != 0 && *(&raw mut prefix as *mut i8).offset(i as isize) != 0 {
        if *name_str.offset(i as isize) != *(&raw mut prefix as *mut i8).offset(i as isize) {
            return intercepted::kNo;
        }
        i = i.wrapping_add(1);
    }
    let self_ = PropertyCallbackInfo::<Value>::Holder::<
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
    >(info)
    .v8_As_const_432_aaad3();
    ReturnValue::<Value>::Set_T::<Value>(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        MaybeLocal::<Value>::ToLocalChecked(&mut Object::GetPrivate(
            Local::<Object>::op_arrow(&raw const self_),
            Isolate::GetCurrentContext(PropertyCallbackInfo::<Value>::GetIsolate::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            >(info)),
            Private::ForApi(
                PropertyCallbackInfo::<Value>::GetIsolate::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                v8_str(name_str.offset(i as isize)),
            ),
        )),
    );
    intercepted::kYes
}

pub unsafe fn InterceptorGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    InterceptorGetter(rt::same_bytes(p0), p1)
}

pub unsafe fn InterceptorSetter(
    generic_name: Local<Name>,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    if Value::IsSymbol(Local::<Name>::op_arrow(&raw const generic_name) as *const Value) {
        return intercepted::kNo;
    }
    let name = generic_name.v8_As_const_432_fa655::<String_>();
    // Intercept accesses that set certain integer values, for which the name does
    // not start with 'accessor_'.
    rt::local!(utf8, String__Utf8Value);
    String__Utf8Value::ctor(
        utf8,
        PropertyCallbackInfo::<Boolean>::GetIsolate::<
            { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
        >(info),
        Local::<Value>::new_T_373::<String_>(name),
    );
    let _utf8 = rt::guard(utf8);
    let name_str = String__Utf8Value::op_deref(utf8);
    let mut prefix: [i8; 10] = const { rt::chars(b"accessor_") };
    let mut i: i32 = 0;
    while *name_str.offset(i as isize) != 0 && *(&raw mut prefix as *mut i8).offset(i as isize) != 0 {
        if *name_str.offset(i as isize) != *(&raw mut prefix as *mut i8).offset(i as isize) {
            break;
        }
        i = i.wrapping_add(1);
    }
    if *(&raw mut prefix as *mut i8).offset(i as isize) == 0 {
        return intercepted::kNo;
    }
    let context = Isolate::GetCurrentContext(PropertyCallbackInfo::<Boolean>::GetIsolate::<
        { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
    >(info));
    if Value::IsInt32(Local::<Value>::op_arrow(&raw const value))
        && Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const value), context))
            < 10000
    {
        let self_ = PropertyCallbackInfo::<Boolean>::Holder::<
            { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kHolderIndex },
        >(info)
        .v8_As_const_432_aaad3();
        let symbol = Private::ForApi(
            PropertyCallbackInfo::<Boolean>::GetIsolate::<
                { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
            >(info),
            name,
        );
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::SetPrivate(
            Local::<Object>::op_arrow(&raw const self_),
            context,
            symbol,
            value,
        ));
        return intercepted::kYes;
    }
    intercepted::kNo
}

pub unsafe fn InterceptorSetter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> Intercepted {
    InterceptorSetter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

pub unsafe fn GenericInterceptorGetter(
    generic_name: Local<Name>,
    info: *const PropertyCallbackInfo<Value>,
) -> Intercepted {
    let isolate = PropertyCallbackInfo::<Value>::GetIsolate::<
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    let str_: Local<String_> = if Value::IsSymbol(Local::<Name>::op_arrow(&raw const generic_name) as *const Value) {
        let name =
            Symbol::Description(Local::<Symbol>::op_arrow(&generic_name.v8_As_const_432_fa655::<Symbol>()), isolate);
        if Value::IsUndefined(Local::<Value>::op_arrow(&raw const name)) {
            return intercepted::kNo;
        }
        String_::Concat(isolate, v8_str(c"_sym_".as_ptr()), name.v8_As_const_432_fa655::<String_>())
    } else {
        let name = generic_name.v8_As_const_432_fa655::<String_>();
        rt::local!(utf8, String__Utf8Value);
        String__Utf8Value::ctor(utf8, isolate, Local::<Value>::new_T_373::<String_>(name));
        let _utf8 = rt::guard(utf8);
        let name_str = String__Utf8Value::op_deref(utf8);
        if *name_str as u8 != b'$' {
            return intercepted::kNo;
        }
        String_::Concat(isolate, v8_str(c"_str_".as_ptr()), name)
    };
    let self_ = PropertyCallbackInfo::<Value>::Holder::<
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
    >(info);
    ReturnValue::<Value>::Set_T::<Value>(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&raw const self_),
            Isolate::GetCurrentContext(isolate),
            Local::<Value>::new_T_373::<String_>(str_),
        )),
    );
    intercepted::kYes
}

pub unsafe fn GenericInterceptorGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    GenericInterceptorGetter(rt::same_bytes(p0), p1)
}

pub unsafe fn GenericInterceptorQuery(
    generic_name: Local<Name>,
    info: *const PropertyCallbackInfo<Integer>,
) -> Intercepted {
    let isolate = PropertyCallbackInfo::<Integer>::GetIsolate::<
        { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
    >(info);
    let str_: Local<String_> = if Value::IsSymbol(Local::<Name>::op_arrow(&raw const generic_name) as *const Value) {
        let name =
            Symbol::Description(Local::<Symbol>::op_arrow(&generic_name.v8_As_const_432_fa655::<Symbol>()), isolate);
        if Value::IsUndefined(Local::<Value>::op_arrow(&raw const name)) {
            return intercepted::kNo;
        }
        String_::Concat(isolate, v8_str(c"_sym_".as_ptr()), name.v8_As_const_432_fa655::<String_>())
    } else {
        let name = generic_name.v8_As_const_432_fa655::<String_>();
        rt::local!(utf8, String__Utf8Value);
        String__Utf8Value::ctor(utf8, isolate, Local::<Value>::new_T_373::<String_>(name));
        let _utf8 = rt::guard(utf8);
        let name_str = String__Utf8Value::op_deref(utf8);
        if *name_str as u8 != b'$' {
            return intercepted::kNo;
        }
        String_::Concat(isolate, v8_str(c"_str_".as_ptr()), name)
    };
    let self_ = PropertyCallbackInfo::<Integer>::Holder::<
        { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kHolderIndex },
    >(info);
    let mut attributes: PropertyAttribute = 0;
    let mut exists = false;
    if Maybe::<bool>::v8_To_T_const_78c1d(
        &Object::GetPropertyAttributes_PropertyAttribute_ptr(
            Local::<Object>::op_arrow(&raw const self_),
            Isolate::GetCurrentContext(isolate),
            Local::<Value>::new_T_373::<String_>(str_),
            &raw mut attributes,
        ),
        &raw mut exists,
    ) {
        if !exists {
            return intercepted::kNo;
        }
        ReturnValue::<Integer>::Set_i32(
            &mut PropertyCallbackInfo::<Integer>::GetReturnValue::<
                { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kReturnValueIndex },
            >(info),
            attributes as i32,
        );
    }
    intercepted::kYes
}

pub unsafe fn GenericInterceptorQuery_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    GenericInterceptorQuery(rt::same_bytes(p0), p1)
}

pub unsafe fn GenericInterceptorSetter(
    generic_name: Local<Name>,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    let isolate = PropertyCallbackInfo::<Boolean>::GetIsolate::<
        { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
    >(info);
    let str_: Local<String_> = if Value::IsSymbol(Local::<Name>::op_arrow(&raw const generic_name) as *const Value) {
        let name =
            Symbol::Description(Local::<Symbol>::op_arrow(&generic_name.v8_As_const_432_fa655::<Symbol>()), isolate);
        if Value::IsUndefined(Local::<Value>::op_arrow(&raw const name)) {
            return intercepted::kNo;
        }
        String_::Concat(
            PropertyCallbackInfo::<Boolean>::GetIsolate::<
                { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
            >(info),
            v8_str(c"_sym_".as_ptr()),
            name.v8_As_const_432_fa655::<String_>(),
        )
    } else {
        let name = generic_name.v8_As_const_432_fa655::<String_>();
        rt::local!(utf8, String__Utf8Value);
        String__Utf8Value::ctor(
            utf8,
            PropertyCallbackInfo::<Boolean>::GetIsolate::<
                { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
            >(info),
            Local::<Value>::new_T_373::<String_>(name),
        );
        let _utf8 = rt::guard(utf8);
        let name_str = String__Utf8Value::op_deref(utf8);
        if *name_str as u8 != b'$' {
            return intercepted::kNo;
        }
        String_::Concat(
            PropertyCallbackInfo::<Boolean>::GetIsolate::<
                { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
            >(info),
            v8_str(c"_str_".as_ptr()),
            name,
        )
    };
    let self_ = PropertyCallbackInfo::<Boolean>::Holder::<
        { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kHolderIndex },
    >(info);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&raw const self_),
        Isolate::GetCurrentContext(PropertyCallbackInfo::<Boolean>::GetIsolate::<
            { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
        >(info)),
        Local::<Value>::new_T_373::<String_>(str_),
        value,
    ));
    intercepted::kYes
}

pub unsafe fn GenericInterceptorSetter_plain(
    p0: usize,
    p1: usize,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    GenericInterceptorSetter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

pub unsafe fn AddAccessor(
    isolate: *mut Isolate,
    templ: Local<FunctionTemplate>,
    name: Local<Name>,
    getter: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
    setter: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
) {
    let getter_templ = FunctionTemplate::New(
        isolate,
        getter,
        Local::<Data>::new_T_373::<Name>(name),
        Local::<Signature>::new(),
        0,
        constructor_behavior::kAllow,
        side_effect_type::kHasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    let setter_templ = FunctionTemplate::New(
        isolate,
        setter,
        Local::<Data>::new_T_373::<Name>(name),
        Local::<Signature>::new(),
        0,
        constructor_behavior::kAllow,
        side_effect_type::kHasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    Template::SetAccessorProperty(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const templ,
        ))) as *mut Template,
        name,
        getter_templ,
        setter_templ,
        None_,
    );
}

pub unsafe fn AddStringOnlyInterceptor(
    templ: Local<FunctionTemplate>,
    getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> Intercepted>,
    setter: Option<unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> Intercepted>,
) {
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::new(
            getter,
            setter,
            None,
            None,
            None,
            Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
            property_handler_flags::kOnlyInterceptStrings,
        ),
    );
}

pub unsafe fn AddInterceptor(
    templ: Local<FunctionTemplate>,
    getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> Intercepted>,
    setter: Option<unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> Intercepted>,
) {
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::new(
            getter,
            setter,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
}

pub unsafe fn DummyIndexedPropertyGetter(index: u32, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    CheckReturnValue_PropertyCallbackInfo_Value(
        info,
        rt::fn_address(DummyIndexedPropertyGetter as unsafe fn(u32, *const PropertyCallbackInfo<Value>) -> Intercepted),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::Fuzz() here.
    intercepted::kNo
}

pub unsafe fn DummyNamedPropertyGetter(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    CheckReturnValue_PropertyCallbackInfo_Value(
        info,
        rt::fn_address(
            DummyNamedPropertyGetter_plain as unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> Intercepted,
        ),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::Fuzz() here.
    intercepted::kNo
}

pub unsafe fn DummyNamedPropertyGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    DummyNamedPropertyGetter(rt::same_bytes(p0), p1)
}

pub unsafe fn DummyIndexedPropertyDefiner(
    index: u32,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    CheckReturnValue_PropertyCallbackInfo_Boolean(
        info,
        rt::fn_address(
            DummyIndexedPropertyDefiner
                as unsafe fn(u32, *const PropertyDescriptor, *const PropertyCallbackInfo<Boolean>) -> Intercepted,
        ),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::Fuzz() here.
    intercepted::kNo
}

pub unsafe fn DummyNamedPropertyDefiner_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    DummyNamedPropertyDefiner(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn DummyNamedPropertyDefiner(
    property: Local<Name>,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    CheckReturnValue_PropertyCallbackInfo_Boolean(
        info,
        rt::fn_address(
            DummyNamedPropertyDefiner_plain
                as unsafe fn(usize, *const PropertyDescriptor, *const PropertyCallbackInfo<Boolean>) -> Intercepted,
        ),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::Fuzz() here.
    intercepted::kNo
}

pub unsafe fn DummyIndexedPropertySetter(
    index: u32,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    CheckReturnValue_PropertyCallbackInfo_Boolean(
        info,
        rt::fn_address(
            DummyIndexedPropertySetter_plain
                as unsafe fn(u32, usize, *const PropertyCallbackInfo<Boolean>) -> Intercepted,
        ),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::Fuzz() here.
    intercepted::kNo
}

pub unsafe fn DummyIndexedPropertySetter_plain(
    p0: u32,
    p1: usize,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    DummyIndexedPropertySetter(p0, rt::same_bytes(p1), p2)
}

pub unsafe fn DummyNamedPropertySetter_plain(
    p0: usize,
    p1: usize,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    DummyNamedPropertySetter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

pub unsafe fn DummyNamedPropertySetter(
    property: Local<Name>,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    CheckReturnValue_PropertyCallbackInfo_Boolean(
        info,
        rt::fn_address(
            DummyNamedPropertySetter_plain
                as unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> Intercepted,
        ),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::Fuzz() here.
    intercepted::kNo
}

pub unsafe fn DummyIndexedPropertyDescriptor(index: u32, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    CheckReturnValue_PropertyCallbackInfo_Value(
        info,
        rt::fn_address(
            DummyIndexedPropertyDescriptor as unsafe fn(u32, *const PropertyCallbackInfo<Value>) -> Intercepted,
        ),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::Fuzz() here.
    intercepted::kNo
}

pub unsafe fn DummyNamedPropertyDescriptor_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    DummyNamedPropertyDescriptor(rt::same_bytes(p0), p1)
}

pub unsafe fn DummyNamedPropertyDescriptor(
    property: Local<Name>,
    info: *const PropertyCallbackInfo<Value>,
) -> Intercepted {
    CheckReturnValue_PropertyCallbackInfo_Value(
        info,
        rt::fn_address(
            DummyNamedPropertyDescriptor_plain as unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> Intercepted,
        ),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::Fuzz() here.
    intercepted::kNo
}

pub unsafe fn DummyIndexedPropertyQuery(index: u32, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    CheckReturnValue_PropertyCallbackInfo_Integer(
        info,
        rt::fn_address(
            DummyIndexedPropertyQuery as unsafe fn(u32, *const PropertyCallbackInfo<Integer>) -> Intercepted,
        ),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::Fuzz() here.
    intercepted::kNo
}

pub unsafe fn DummyNamedPropertyQuery_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    DummyNamedPropertyQuery(rt::same_bytes(p0), p1)
}

pub unsafe fn DummyNamedPropertyQuery(
    property: Local<Name>,
    info: *const PropertyCallbackInfo<Integer>,
) -> Intercepted {
    CheckReturnValue_PropertyCallbackInfo_Integer(
        info,
        rt::fn_address(
            DummyNamedPropertyQuery_plain as unsafe fn(usize, *const PropertyCallbackInfo<Integer>) -> Intercepted,
        ),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::Fuzz() here.
    intercepted::kNo
}

pub unsafe fn DummyIndexedPropertyDeleter(index: u32, info: *const PropertyCallbackInfo<Boolean>) -> Intercepted {
    CheckReturnValue_PropertyCallbackInfo_Boolean(
        info,
        rt::fn_address(
            DummyIndexedPropertyDeleter as unsafe fn(u32, *const PropertyCallbackInfo<Boolean>) -> Intercepted,
        ),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::Fuzz() here.
    intercepted::kNo
}

pub unsafe fn DummyNamedPropertyDeleter_plain(p0: usize, p1: *const PropertyCallbackInfo<Boolean>) -> Intercepted {
    DummyNamedPropertyDeleter(rt::same_bytes(p0), p1)
}

pub unsafe fn DummyNamedPropertyDeleter(
    property: Local<Name>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    CheckReturnValue_PropertyCallbackInfo_Boolean(
        info,
        rt::fn_address(
            DummyNamedPropertyDeleter_plain as unsafe fn(usize, *const PropertyCallbackInfo<Boolean>) -> Intercepted,
        ),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::Fuzz() here.
    intercepted::kNo
}

pub unsafe fn DummyIndexedPropertyEnumerator(info: *const PropertyCallbackInfo<Array>) {
    CheckReturnValue_PropertyCallbackInfo_Array(
        info,
        rt::fn_address(DummyIndexedPropertyEnumerator as unsafe fn(*const PropertyCallbackInfo<Array>)),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::Fuzz() here.
}

pub unsafe fn DummyNamedPropertyEnumerator(info: *const PropertyCallbackInfo<Array>) {
    CheckReturnValue_PropertyCallbackInfo_Array(
        info,
        rt::fn_address(DummyNamedPropertyEnumerator as unsafe fn(*const PropertyCallbackInfo<Array>)),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::Fuzz() here.
}

pub static echo_named_call_count: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn EchoNamedProperty(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    ApiTestFuzzer::Fuzz();
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<String_>::op_arrow(&v8_str(c"data".as_ptr())) as *const Value,
            Isolate::GetCurrentContext(PropertyCallbackInfo::<Value>::GetIsolate::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            >(info)),
            PropertyCallbackInfo::<Value>::DataV2::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kCallbackInfoIndex },
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            >(info)
            .v8_As_const_432_fa655::<Value>()
        )),
        V8_Fatal,
        c"v8_str(\"data\") ->Equals(info.GetIsolate()->GetCurrentContext(), info.DataV2().As<v8::Value>()) .FromJust()"
    );
    *echo_named_call_count.p() = (*echo_named_call_count.p()).wrapping_add(1);
    ReturnValue::<Value>::Set_T::<Name>(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        name,
    );
    intercepted::kYes
}

pub unsafe fn EchoNamedProperty_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    EchoNamedProperty(rt::same_bytes(p0), p1)
}

pub unsafe fn InterceptorHasOwnPropertyGetter(
    name: Local<Name>,
    info: *const PropertyCallbackInfo<Value>,
) -> Intercepted {
    // The request is not intercepted so don't call ApiTestFuzzer::Fuzz() here.
    intercepted::kNo
}

pub unsafe fn InterceptorHasOwnPropertyGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    InterceptorHasOwnPropertyGetter(rt::same_bytes(p0), p1)
}

pub unsafe fn InterceptorHasOwnPropertyGetterGC(
    name: Local<Name>,
    info: *const PropertyCallbackInfo<Value>,
) -> Intercepted {
    // The request is not intercepted so don't call ApiTestFuzzer::Fuzz() here.
    InvokeMajorGC(CcTest::heap());
    intercepted::kNo
}

pub unsafe fn InterceptorHasOwnPropertyGetterGC_plain(
    p0: usize,
    p1: *const PropertyCallbackInfo<Value>,
) -> Intercepted {
    InterceptorHasOwnPropertyGetterGC(rt::same_bytes(p0), p1)
}

pub unsafe fn QueryCallback_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    QueryCallback(rt::same_bytes(p0), p1)
}

pub unsafe fn QueryCallback(property: Local<Name>, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    let query_counter_int = GetData::<
        Integer,
        i32,
        { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kCallbackInfoIndex },
        { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
    >(info);
    *query_counter_int = (*query_counter_int).wrapping_add(1);
    let context = Isolate::GetCurrentContext(PropertyCallbackInfo::<Integer>::GetIsolate::<
        { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
    >(info));
    if Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
        Local::<String_>::op_arrow(&v8_str(c"prop_rw".as_ptr())) as *const Value,
        context,
        Local::<Value>::new_T_373::<Name>(property),
    )) {
        ReturnValue::<Integer>::Set_i32(
            &mut PropertyCallbackInfo::<Integer>::GetReturnValue::<
                { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kReturnValueIndex },
            >(info),
            None_ as i32,
        );
        return intercepted::kYes;
    }
    if Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
        Local::<String_>::op_arrow(&v8_str(c"prop_ro".as_ptr())) as *const Value,
        context,
        Local::<Value>::new_T_373::<Name>(property),
    )) {
        ReturnValue::<Integer>::Set_i32(
            &mut PropertyCallbackInfo::<Integer>::GetReturnValue::<
                { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kReturnValueIndex },
            >(info),
            ReadOnly as i32,
        );
        return intercepted::kYes;
    }
    intercepted::kNo
}

/// Examples that show when the query callback is triggered.
pub unsafe fn TestQueryInterceptor_bool(interceptor_is_proto: bool, masking: bool) {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let interceptor_is_object = !interceptor_is_proto;
    let mut query_counter: i32 = 0;
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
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
    let mut config = NamedPropertyHandlerConfiguration::new(
        None,
        None,
        None,
        None,
        None,
        Local::<Data>::new(),
        property_handler_flags::kNone,
    );
    config.query = Some(QueryCallback_plain);
    config.data = Local::<Data>::new_T_373::<External>(MakeData(isolate, &raw mut query_counter as *mut rt::c_void));
    if !masking {
        config.flags = property_handler_flags::kNonMasking;
    }
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const templ,
        ))),
        &raw const config,
    );
    let interceptor = MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
        Local::<Function>::op_arrow(&MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local::<FunctionTemplate>::op_arrow(&raw const templ),
            LocalContext::local(env),
        ))),
        LocalContext::local(env),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"interceptor".as_ptr())),
        Local::<Value>::new_T_373::<Object>(interceptor),
    ));
    v8_run_bool(c"Object.defineProperties(interceptor.__proto__, {  proto_prop_rw: {configurable:true, writable:true, enumerable:true},  proto_prop_ro: {configurable:true, writable:false, enumerable:true},});".as_ptr());
    if interceptor_is_proto {
        v8_run_bool(c"var obj = Object.create(interceptor);".as_ptr());
    } else {
        v8_run_bool(c"var obj = interceptor;".as_ptr());
    }
    //
    // Perform operations on properties not intercepted by the interceptor.
    //

    query_counter = 0;
    rt::check!(
        v8_run_bool(c"Object.getOwnPropertyDescriptor(obj, 'x') === undefined;".as_ptr()),
        V8_Fatal,
        c"v8_run_bool(\"Object.getOwnPropertyDescriptor(obj, 'x') === undefined;\")"
    );
    if interceptor_is_object {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, query_counter);
        rt::check!(_cmp, V8_Fatal, c"1 == query_counter");
    }
    if interceptor_is_proto {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, query_counter);
        rt::check!(_cmp, V8_Fatal, c"0 == query_counter");
    }
    query_counter = 0;
    v8_run_bool(c"Object.defineProperty(obj, 'not_enum', {value: 17});".as_ptr());
    if interceptor_is_object {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, query_counter);
        rt::check!(_cmp, V8_Fatal, c"1 == query_counter");
    }
    if interceptor_is_proto {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, query_counter);
        rt::check!(_cmp, V8_Fatal, c"0 == query_counter");
    }
    query_counter = 0;
    v8_run_bool(c"Object.defineProperty(obj, 'enum', {value: 17, enumerable: true, writable: true});".as_ptr());
    if interceptor_is_object {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, query_counter);
        rt::check!(_cmp, V8_Fatal, c"1 == query_counter");
    }
    if interceptor_is_proto {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, query_counter);
        rt::check!(_cmp, V8_Fatal, c"0 == query_counter");
    }
    query_counter = 0;
    rt::check!(
        v8_run_bool(c"obj.propertyIsEnumerable('enum');".as_ptr()),
        V8_Fatal,
        c"v8_run_bool(\"obj.propertyIsEnumerable('enum');\")"
    );
    if interceptor_is_object {
        if masking {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(1, query_counter);
            rt::check!(_cmp, V8_Fatal, c"1 == query_counter");
        }
        if !masking {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(0, query_counter);
            rt::check!(_cmp, V8_Fatal, c"0 == query_counter");
        }
    }
    if interceptor_is_proto {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, query_counter);
        rt::check!(_cmp, V8_Fatal, c"0 == query_counter");
    }
    query_counter = 0;
    rt::check!(
        !v8_run_bool(c"obj.propertyIsEnumerable('not_enum');".as_ptr()),
        V8_Fatal,
        c"!v8_run_bool(\"obj.propertyIsEnumerable('not_enum');\")"
    );
    if interceptor_is_object {
        if masking {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(1, query_counter);
            rt::check!(_cmp, V8_Fatal, c"1 == query_counter");
        }
        if !masking {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(0, query_counter);
            rt::check!(_cmp, V8_Fatal, c"0 == query_counter");
        }
    }
    if interceptor_is_proto {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, query_counter);
        rt::check!(_cmp, V8_Fatal, c"0 == query_counter");
    }
    query_counter = 0;
    rt::check!(
        v8_run_bool(c"obj.hasOwnProperty('enum');".as_ptr()),
        V8_Fatal,
        c"v8_run_bool(\"obj.hasOwnProperty('enum');\")"
    );
    rt::check!(
        v8_run_bool(c"obj.hasOwnProperty('not_enum');".as_ptr()),
        V8_Fatal,
        c"v8_run_bool(\"obj.hasOwnProperty('not_enum');\")"
    );
    if interceptor_is_object && masking {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(2, query_counter);
        rt::check!(_cmp, V8_Fatal, c"2 == query_counter");
    } else {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, query_counter);
        rt::check!(_cmp, V8_Fatal, c"0 == query_counter");
    }
    query_counter = 0;
    rt::check!(
        !v8_run_bool(c"obj.hasOwnProperty('x');".as_ptr()),
        V8_Fatal,
        c"!v8_run_bool(\"obj.hasOwnProperty('x');\")"
    );
    if interceptor_is_object {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, query_counter);
        rt::check!(_cmp, V8_Fatal, c"1 == query_counter");
    }
    if interceptor_is_proto {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, query_counter);
        rt::check!(_cmp, V8_Fatal, c"0 == query_counter");
    }
    query_counter = 0;
    rt::check!(
        !v8_run_bool(c"obj.propertyIsEnumerable('undef');".as_ptr()),
        V8_Fatal,
        c"!v8_run_bool(\"obj.propertyIsEnumerable('undef');\")"
    );
    if interceptor_is_object {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, query_counter);
        rt::check!(_cmp, V8_Fatal, c"1 == query_counter");
    }
    if interceptor_is_proto {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, query_counter);
        rt::check!(_cmp, V8_Fatal, c"0 == query_counter");
    }
    query_counter = 0;
    v8_run_bool(c"Object.defineProperty(obj, 'enum', {value: 42});".as_ptr());
    if interceptor_is_object {
        if masking {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(1, query_counter);
            rt::check!(_cmp, V8_Fatal, c"1 == query_counter");
        }
        if !masking {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(0, query_counter);
            rt::check!(_cmp, V8_Fatal, c"0 == query_counter");
        }
    }
    if interceptor_is_proto {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, query_counter);
        rt::check!(_cmp, V8_Fatal, c"0 == query_counter");
    }
    query_counter = 0;
    rt::check!(!v8_run_bool(c"'x' in obj;".as_ptr()), V8_Fatal, c"!v8_run_bool(\"'x' in obj;\")");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, query_counter);
    rt::check!(_cmp, V8_Fatal, c"1 == query_counter");
    //
    // Perform operations on properties intercepted by the interceptor.
    //

    // Attempt to store to interceptor's RW property should trigger query
    // and since there are no setter, the property should be added to the
    // object itself.
    query_counter = 0;
    let _cmp = CmpEQImpl_bool_bool(interceptor_is_object, v8_run_bool(c"obj.hasOwnProperty('prop_rw');".as_ptr()));
    rt::check!(_cmp, V8_Fatal, c"interceptor_is_object == v8_run_bool(\"obj.hasOwnProperty('prop_rw');\")");
    if interceptor_is_object {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, query_counter);
        rt::check!(_cmp, V8_Fatal, c"1 == query_counter");
    }
    if interceptor_is_proto {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, query_counter);
        rt::check!(_cmp, V8_Fatal, c"0 == query_counter");
    }
    query_counter = 0;
    v8_run_bool(c"obj.prop_rw = 44;".as_ptr());
    // First call happens during property lookup and second call happens
    // (as there are no setter callback) as a part of DefineOwnProperty on
    // the obj.
    if interceptor_is_object {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(2, query_counter);
        rt::check!(_cmp, V8_Fatal, c"2 == query_counter");
    }
    if interceptor_is_proto {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, query_counter);
        rt::check!(_cmp, V8_Fatal, c"1 == query_counter");
    }
    query_counter = 0;
    // Either the property already existed on the object or it was added
    // by the last store.
    rt::check!(
        v8_run_bool(c"obj.hasOwnProperty('prop_rw');".as_ptr()),
        V8_Fatal,
        c"v8_run_bool(\"obj.hasOwnProperty('prop_rw');\")"
    );
    if interceptor_is_object && masking {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, query_counter);
        rt::check!(_cmp, V8_Fatal, c"1 == query_counter");
    } else {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, query_counter);
        rt::check!(_cmp, V8_Fatal, c"0 == query_counter");
    }
    // Attempt to store to interceptor's RO property should trigger query
    // and since it's RO the store shouldn't happen.

    query_counter = 0;
    v8_run_bool(c"obj.prop_ro = 44;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, query_counter);
    rt::check!(_cmp, V8_Fatal, c"1 == query_counter");
    query_counter = 0;
    let _cmp = CmpEQImpl_bool_bool(interceptor_is_object, v8_run_bool(c"obj.hasOwnProperty('prop_ro');".as_ptr()));
    rt::check!(_cmp, V8_Fatal, c"interceptor_is_object == v8_run_bool(\"obj.hasOwnProperty('prop_ro');\")");
    if interceptor_is_object {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, query_counter);
        rt::check!(_cmp, V8_Fatal, c"1 == query_counter");
    }
    if interceptor_is_proto {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, query_counter);
        rt::check!(_cmp, V8_Fatal, c"0 == query_counter");
    }
    //
    // Perform operations on properties existing in the interceptor's prototype.
    //

    query_counter = 0;
    rt::check!(
        !v8_run_bool(c"obj.hasOwnProperty('proto_prop_rw');".as_ptr()),
        V8_Fatal,
        c"!v8_run_bool(\"obj.hasOwnProperty('proto_prop_rw');\")"
    );
    if interceptor_is_object && masking {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, query_counter);
        rt::check!(_cmp, V8_Fatal, c"1 == query_counter");
    }
    if interceptor_is_object && !masking {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, query_counter);
        rt::check!(_cmp, V8_Fatal, c"0 == query_counter");
    }
    if interceptor_is_proto {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, query_counter);
        rt::check!(_cmp, V8_Fatal, c"0 == query_counter");
    }
    query_counter = 0;
    rt::check!(
        !v8_run_bool(c"obj.hasOwnProperty('proto_prop_ro');".as_ptr()),
        V8_Fatal,
        c"!v8_run_bool(\"obj.hasOwnProperty('proto_prop_ro');\")"
    );
    if interceptor_is_object && masking {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, query_counter);
        rt::check!(_cmp, V8_Fatal, c"1 == query_counter");
    }
    if interceptor_is_object && !masking {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, query_counter);
        rt::check!(_cmp, V8_Fatal, c"0 == query_counter");
    }
    if interceptor_is_proto {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, query_counter);
        rt::check!(_cmp, V8_Fatal, c"0 == query_counter");
    }
    // Attempt to store to interceptor's prototype's RW property should trigger
    // query and since it's RW the store should happen.
    query_counter = 0;
    v8_run_bool(c"obj.proto_prop_rw = 44;".as_ptr());
    // First call happens during property lookup and second call happens
    // (as there are no setter callback) as a part of DefineOwnProperty on
    // the obj.
    if interceptor_is_object && masking {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(2, query_counter);
        rt::check!(_cmp, V8_Fatal, c"2 == query_counter");
    }
    if interceptor_is_proto && masking {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, query_counter);
        rt::check!(_cmp, V8_Fatal, c"1 == query_counter");
    }
    // Property on the prototype chain hides it from non-masking interceptor.
    if !masking {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, query_counter);
        rt::check!(_cmp, V8_Fatal, c"0 == query_counter");
    }
    query_counter = 0;
    rt::check!(
        v8_run_bool(c"obj.hasOwnProperty('proto_prop_rw');".as_ptr()),
        V8_Fatal,
        c"v8_run_bool(\"obj.hasOwnProperty('proto_prop_rw');\")"
    );
    if interceptor_is_object && masking {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, query_counter);
        rt::check!(_cmp, V8_Fatal, c"1 == query_counter");
    }
    if interceptor_is_object && !masking {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, query_counter);
        rt::check!(_cmp, V8_Fatal, c"0 == query_counter");
    }
    if interceptor_is_proto {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, query_counter);
        rt::check!(_cmp, V8_Fatal, c"0 == query_counter");
    }
    // Attempt to store to interceptor's prototype's RO property should not
    // trigger query because its existence "blocks" the store from happening.
    query_counter = 0;
    v8_run_bool(c"obj.proto_prop_ro = 44;".as_ptr());
    if interceptor_is_object {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, query_counter);
        rt::check!(_cmp, V8_Fatal, c"0 == query_counter");
    }
    if interceptor_is_proto {
        // On the way to the interceptor's prototype there's an interceptor which
        // might be queried.
        if masking {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(1, query_counter);
            rt::check!(_cmp, V8_Fatal, c"1 == query_counter");
        }
        if !masking {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(0, query_counter);
            rt::check!(_cmp, V8_Fatal, c"0 == query_counter");
        }
    }
    query_counter = 0;
    rt::check!(
        !v8_run_bool(c"obj.hasOwnProperty('proto_prop_ro');".as_ptr()),
        V8_Fatal,
        c"!v8_run_bool(\"obj.hasOwnProperty('proto_prop_ro');\")"
    );
    if interceptor_is_object && masking {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, query_counter);
        rt::check!(_cmp, V8_Fatal, c"1 == query_counter");
    }
    if interceptor_is_object && !masking {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, query_counter);
        rt::check!(_cmp, V8_Fatal, c"0 == query_counter");
    }
    if interceptor_is_proto {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, query_counter);
        rt::check!(_cmp, V8_Fatal, c"0 == query_counter");
    }
}

pub unsafe fn TestQueryInterceptor() {
    TestQueryInterceptor_bool(/* interceptor_is_prototype */ false, /* masking */ true);
}

pub static register_QueryInterceptor: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_QueryInterceptor() {
    RegisterThreadedTest::ctor(register_QueryInterceptor.p(), Some(TestQueryInterceptor), c"QueryInterceptor".as_ptr());
}

pub static register_test_QueryInterceptor: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_QueryInterceptor() {
    CcTest::ctor(
        register_test_QueryInterceptor.p(),
        Some(TestQueryInterceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"QueryInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_QueryInterceptor.p());
}

pub unsafe fn TestQueryInterceptorNonMasking() {
    TestQueryInterceptor_bool(/* interceptor_is_prototype */ false, /* masking */ false);
}

pub static register_QueryInterceptorNonMasking: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_QueryInterceptorNonMasking() {
    RegisterThreadedTest::ctor(
        register_QueryInterceptorNonMasking.p(),
        Some(TestQueryInterceptorNonMasking),
        c"QueryInterceptorNonMasking".as_ptr(),
    );
}

pub static register_test_QueryInterceptorNonMasking: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_QueryInterceptorNonMasking() {
    CcTest::ctor(
        register_test_QueryInterceptorNonMasking.p(),
        Some(TestQueryInterceptorNonMasking),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"QueryInterceptorNonMasking".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_QueryInterceptorNonMasking.p());
}

pub unsafe fn TestQueryInterceptorPrototype() {
    TestQueryInterceptor_bool(/* interceptor_is_prototype */ true, /* masking */ true);
}

pub static register_QueryInterceptorPrototype: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_QueryInterceptorPrototype() {
    RegisterThreadedTest::ctor(
        register_QueryInterceptorPrototype.p(),
        Some(TestQueryInterceptorPrototype),
        c"QueryInterceptorPrototype".as_ptr(),
    );
}

pub static register_test_QueryInterceptorPrototype: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_QueryInterceptorPrototype() {
    CcTest::ctor(
        register_test_QueryInterceptorPrototype.p(),
        Some(TestQueryInterceptorPrototype),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"QueryInterceptorPrototype".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_QueryInterceptorPrototype.p());
}

pub unsafe fn TestQueryInterceptorPrototypeNonMasking() {
    TestQueryInterceptor_bool(/* interceptor_is_prototype */ true, /* masking */ false);
}

pub static register_QueryInterceptorPrototypeNonMasking: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_QueryInterceptorPrototypeNonMasking() {
    RegisterThreadedTest::ctor(
        register_QueryInterceptorPrototypeNonMasking.p(),
        Some(TestQueryInterceptorPrototypeNonMasking),
        c"QueryInterceptorPrototypeNonMasking".as_ptr(),
    );
}

pub static register_test_QueryInterceptorPrototypeNonMasking: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_QueryInterceptorPrototypeNonMasking() {
    CcTest::ctor(
        register_test_QueryInterceptorPrototypeNonMasking.p(),
        Some(TestQueryInterceptorPrototypeNonMasking),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"QueryInterceptorPrototypeNonMasking".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_QueryInterceptorPrototypeNonMasking.p());
}

pub static get_was_called: rt::Global<bool> = rt::Global::new(false);

pub static set_was_called: rt::Global<bool> = rt::Global::new(false);

pub static set_was_called_counter: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn GetterCallback_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    GetterCallback(rt::same_bytes(p0), p1)
}

pub unsafe fn GetterCallback(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    *get_was_called.p() = true;
    intercepted::kNo
}

pub unsafe fn SetterCallback_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> Intercepted {
    SetterCallback(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

pub unsafe fn SetterCallback(
    property: Local<Name>,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    *set_was_called.p() = true;
    *set_was_called_counter.p() = (*set_was_called_counter.p()).wrapping_add(1);
    intercepted::kNo
}

pub unsafe fn InterceptingSetterCallback_plain(
    p0: usize,
    p1: usize,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    InterceptingSetterCallback(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

pub unsafe fn InterceptingSetterCallback(
    property: Local<Name>,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    intercepted::kYes
}

/// Check that get callback is called in defineProperty with accessor descriptor.
pub unsafe fn TestDefinerCallbackAccessorInterceptor() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let templ = FunctionTemplate::New(
        CcTest::isolate(),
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
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::new(
            Some(GetterCallback_plain),
            Some(SetterCallback_plain),
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
            Local::<Function>::op_arrow(&MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    *get_was_called.p() = false;
    *set_was_called.p() = false;
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&v8_compile(
            c"Object.defineProperty(obj, 'x', {set: function() {return 17;}});".as_ptr(),
        )),
        LocalContext::local(env),
    ));
    rt::check!(*get_was_called.p(), V8_Fatal, c"get_was_called");
    rt::check!(!*set_was_called.p(), V8_Fatal, c"!set_was_called");
}

pub static register_DefinerCallbackAccessorInterceptor: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_DefinerCallbackAccessorInterceptor() {
    RegisterThreadedTest::ctor(
        register_DefinerCallbackAccessorInterceptor.p(),
        Some(TestDefinerCallbackAccessorInterceptor),
        c"DefinerCallbackAccessorInterceptor".as_ptr(),
    );
}

pub static register_test_DefinerCallbackAccessorInterceptor: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_DefinerCallbackAccessorInterceptor() {
    CcTest::ctor(
        register_test_DefinerCallbackAccessorInterceptor.p(),
        Some(TestDefinerCallbackAccessorInterceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"DefinerCallbackAccessorInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_DefinerCallbackAccessorInterceptor.p());
}

/// Check that set callback is called for function declarations.
pub unsafe fn TestSetterCallbackFunctionDeclarationInterceptor() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let templ = FunctionTemplate::New(
        CcTest::isolate(),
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
    let object_template = FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const templ));
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const object_template),
        &NamedPropertyHandlerConfiguration::new(
            None,
            Some(SetterCallback_plain),
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    let ctx = Context::New(
        CcTest::isolate(),
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(object_template),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    *set_was_called_counter.p() = 0;
    // Declare function.
    let mut code = v8_str(c"function x() {return 42;}; x();".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        42,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                    ctx,
                    code,
                    std::ptr::null_mut::<ScriptOrigin>(),
                ))),
                ctx,
            ))),
            ctx,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"42 == v8::Script::Compile(ctx, code) .ToLocalChecked() ->Run(ctx) .ToLocalChecked() ->Int32Value(ctx) .FromJust()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, *set_was_called_counter.p());
    rt::check!(_cmp, V8_Fatal, c"1 == set_was_called_counter");
    // Redeclare function.
    code = v8_str(c"function x() {return 43;}; x();".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        43,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                    ctx,
                    code,
                    std::ptr::null_mut::<ScriptOrigin>(),
                ))),
                ctx,
            ))),
            ctx,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"43 == v8::Script::Compile(ctx, code) .ToLocalChecked() ->Run(ctx) .ToLocalChecked() ->Int32Value(ctx) .FromJust()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(2, *set_was_called_counter.p());
    rt::check!(_cmp, V8_Fatal, c"2 == set_was_called_counter");
    // Redefine function.
    code = v8_str(c"x = function() {return 44;}; x();".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        44,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                    ctx,
                    code,
                    std::ptr::null_mut::<ScriptOrigin>(),
                ))),
                ctx,
            ))),
            ctx,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"44 == v8::Script::Compile(ctx, code) .ToLocalChecked() ->Run(ctx) .ToLocalChecked() ->Int32Value(ctx) .FromJust()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(3, *set_was_called_counter.p());
    rt::check!(_cmp, V8_Fatal, c"3 == set_was_called_counter");
}

pub static register_SetterCallbackFunctionDeclarationInterceptor: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_SetterCallbackFunctionDeclarationInterceptor() {
    RegisterThreadedTest::ctor(
        register_SetterCallbackFunctionDeclarationInterceptor.p(),
        Some(TestSetterCallbackFunctionDeclarationInterceptor),
        c"SetterCallbackFunctionDeclarationInterceptor".as_ptr(),
    );
}

pub static register_test_SetterCallbackFunctionDeclarationInterceptor: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SetterCallbackFunctionDeclarationInterceptor() {
    CcTest::ctor(
        register_test_SetterCallbackFunctionDeclarationInterceptor.p(),
        Some(TestSetterCallbackFunctionDeclarationInterceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"SetterCallbackFunctionDeclarationInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_SetterCallbackFunctionDeclarationInterceptor.p());
}

pub static descriptor_was_called: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn PropertyDescriptorCallback(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    // Intercept the callback and create some descriptor.
    *descriptor_was_called.p() = (*descriptor_was_called.p()).wrapping_add(1);
    let code: *const i8 = c"var desc = {value: 5};desc;".as_ptr();
    let descriptor = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&v8_compile(code)),
        Isolate::GetCurrentContext(PropertyCallbackInfo::<Value>::GetIsolate::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info)),
    ));
    ReturnValue::<Value>::Set_T::<Value>(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        descriptor,
    );
    intercepted::kYes
}

pub unsafe fn PropertyDescriptorCallback_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    PropertyDescriptorCallback(rt::same_bytes(p0), p1)
}

/// Check that the descriptor callback is called on the global object.
pub unsafe fn TestDescriptorCallbackOnGlobalObject() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let templ = FunctionTemplate::New(
        CcTest::isolate(),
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
    let object_template = FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const templ));
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const object_template),
        &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandlerFla(
            None,
            None,
            Some(PropertyDescriptorCallback_plain),
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    let ctx = Context::New(
        CcTest::isolate(),
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(object_template),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    *descriptor_was_called.p() = 0;
    // Declare function.
    let code = v8_str(c"var x = 42; var desc = Object.getOwnPropertyDescriptor(this, 'x'); desc.value;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        5,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                    ctx,
                    code,
                    std::ptr::null_mut::<ScriptOrigin>(),
                ))),
                ctx,
            ))),
            ctx,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"5 == v8::Script::Compile(ctx, code) .ToLocalChecked() ->Run(ctx) .ToLocalChecked() ->Int32Value(ctx) .FromJust()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, *descriptor_was_called.p());
    rt::check!(_cmp, V8_Fatal, c"1 == descriptor_was_called");
}

pub static register_DescriptorCallbackOnGlobalObject: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_DescriptorCallbackOnGlobalObject() {
    RegisterThreadedTest::ctor(
        register_DescriptorCallbackOnGlobalObject.p(),
        Some(TestDescriptorCallbackOnGlobalObject),
        c"DescriptorCallbackOnGlobalObject".as_ptr(),
    );
}

pub static register_test_DescriptorCallbackOnGlobalObject: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_DescriptorCallbackOnGlobalObject() {
    CcTest::ctor(
        register_test_DescriptorCallbackOnGlobalObject.p(),
        Some(TestDescriptorCallbackOnGlobalObject),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"DescriptorCallbackOnGlobalObject".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_DescriptorCallbackOnGlobalObject.p());
}

pub unsafe fn QueryCallbackSetDontDelete_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    QueryCallbackSetDontDelete(rt::same_bytes(p0), p1)
}

pub unsafe fn QueryCallbackSetDontDelete(
    property: Local<Name>,
    info: *const PropertyCallbackInfo<Integer>,
) -> Intercepted {
    ReturnValue::<Integer>::Set_i32(
        &mut PropertyCallbackInfo::<Integer>::GetReturnValue::<
            { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kReturnValueIndex },
        >(info),
        DontDelete as i32,
    );
    intercepted::kYes
}

/// Regression for a Node.js test that fails in debug mode.
pub unsafe fn TestInterceptorFunctionRedeclareWithQueryCallback() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let templ = FunctionTemplate::New(
        CcTest::isolate(),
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
    let object_template = FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const templ));
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const object_template),
        &NamedPropertyHandlerConfiguration::new(
            None,
            None,
            Some(QueryCallbackSetDontDelete_plain),
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    let ctx = Context::New(
        CcTest::isolate(),
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(object_template),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    // Declare and redeclare function.
    let code = v8_str(c"function x() {return 42;};function x() {return 43;};".as_ptr());
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
            ctx,
            code,
            std::ptr::null_mut::<ScriptOrigin>(),
        ))),
        ctx,
    ));
}

pub static register_InterceptorFunctionRedeclareWithQueryCallback: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_InterceptorFunctionRedeclareWithQueryCallback() {
    RegisterThreadedTest::ctor(
        register_InterceptorFunctionRedeclareWithQueryCallback.p(),
        Some(TestInterceptorFunctionRedeclareWithQueryCallback),
        c"InterceptorFunctionRedeclareWithQueryCallback".as_ptr(),
    );
}

pub static register_test_InterceptorFunctionRedeclareWithQueryCallback: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorFunctionRedeclareWithQueryCallback() {
    CcTest::ctor(
        register_test_InterceptorFunctionRedeclareWithQueryCallback.p(),
        Some(TestInterceptorFunctionRedeclareWithQueryCallback),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorFunctionRedeclareWithQueryCallback".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorFunctionRedeclareWithQueryCallback.p());
}

/// A lexical declaration must throw when the interceptor reports the property
/// as non-configurable (DontDelete), per HasRestrictedGlobalProperty checks in
/// https://tc39.es/ecma262/#sec-globaldeclarationinstantiation.
pub unsafe fn TestLexicalDeclThrowsForRestrictedGlobalViaInterceptor() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let templ = FunctionTemplate::New(
        CcTest::isolate(),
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
    let object_template = FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const templ));
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const object_template),
        &NamedPropertyHandlerConfiguration::new(
            None,
            None,
            Some(QueryCallbackSetDontDelete_plain),
            None,
            None,
            Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
            property_handler_flags::kHasDontDeleteProperty,
        ),
    );
    let ctx = Context::New(
        CcTest::isolate(),
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(object_template),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    rt::local!(try_catch, TryCatch);
    TryCatch::ctor(try_catch, CcTest::isolate());
    let _try_catch = rt::guard(try_catch);
    let code = v8_str(c"let x;".as_ptr());
    rt::check!(
        Script::Run(
            Local::<Script>::op_arrow(&MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                ctx,
                code,
                std::ptr::null_mut::<ScriptOrigin>()
            ))),
            ctx
        )
        .IsEmpty(),
        V8_Fatal,
        c"v8::Script::Compile(ctx, code).ToLocalChecked()->Run(ctx).IsEmpty()"
    );
    rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
}

pub static register_LexicalDeclThrowsForRestrictedGlobalViaInterceptor: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_LexicalDeclThrowsForRestrictedGlobalViaInterceptor() {
    RegisterThreadedTest::ctor(
        register_LexicalDeclThrowsForRestrictedGlobalViaInterceptor.p(),
        Some(TestLexicalDeclThrowsForRestrictedGlobalViaInterceptor),
        c"LexicalDeclThrowsForRestrictedGlobalViaInterceptor".as_ptr(),
    );
}

pub static register_test_LexicalDeclThrowsForRestrictedGlobalViaInterceptor: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_LexicalDeclThrowsForRestrictedGlobalViaInterceptor() {
    CcTest::ctor(
        register_test_LexicalDeclThrowsForRestrictedGlobalViaInterceptor.p(),
        Some(TestLexicalDeclThrowsForRestrictedGlobalViaInterceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"LexicalDeclThrowsForRestrictedGlobalViaInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_LexicalDeclThrowsForRestrictedGlobalViaInterceptor.p());
}

/// Without kHasDontDeleteProperty, the interceptor is not consulted for
/// HasRestrictedGlobalProperty and lexical declarations succeed.
pub unsafe fn TestLexicalDeclSucceedsWithoutRestrictedGlobalFlag() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let templ = FunctionTemplate::New(
        CcTest::isolate(),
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
    let object_template = FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const templ));
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const object_template),
        &NamedPropertyHandlerConfiguration::new(
            None,
            None,
            Some(QueryCallbackSetDontDelete_plain),
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    let ctx = Context::New(
        CcTest::isolate(),
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(object_template),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    rt::local!(try_catch, TryCatch);
    TryCatch::ctor(try_catch, CcTest::isolate());
    let _try_catch = rt::guard(try_catch);
    let code = v8_str(c"let x;".as_ptr());
    rt::check!(
        !Script::Run(
            Local::<Script>::op_arrow(&MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                ctx,
                code,
                std::ptr::null_mut::<ScriptOrigin>()
            ))),
            ctx
        )
        .IsEmpty(),
        V8_Fatal,
        c"!v8::Script::Compile(ctx, code).ToLocalChecked()->Run(ctx).IsEmpty()"
    );
    rt::check!(!TryCatch::HasCaught(try_catch), V8_Fatal, c"!try_catch.HasCaught()");
}

pub static register_LexicalDeclSucceedsWithoutRestrictedGlobalFlag: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_LexicalDeclSucceedsWithoutRestrictedGlobalFlag() {
    RegisterThreadedTest::ctor(
        register_LexicalDeclSucceedsWithoutRestrictedGlobalFlag.p(),
        Some(TestLexicalDeclSucceedsWithoutRestrictedGlobalFlag),
        c"LexicalDeclSucceedsWithoutRestrictedGlobalFlag".as_ptr(),
    );
}

pub static register_test_LexicalDeclSucceedsWithoutRestrictedGlobalFlag: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_LexicalDeclSucceedsWithoutRestrictedGlobalFlag() {
    CcTest::ctor(
        register_test_LexicalDeclSucceedsWithoutRestrictedGlobalFlag.p(),
        Some(TestLexicalDeclSucceedsWithoutRestrictedGlobalFlag),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"LexicalDeclSucceedsWithoutRestrictedGlobalFlag".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_LexicalDeclSucceedsWithoutRestrictedGlobalFlag.p());
}

/// Regression test for chromium bug 656648.
/// Do not crash on non-masking, intercepting setter callbacks.
pub unsafe fn TestNonMaskingInterceptor() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let templ = FunctionTemplate::New(
        CcTest::isolate(),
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
    let object_template = FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const templ));
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const object_template),
        &NamedPropertyHandlerConfiguration::new(
            None,
            Some(InterceptingSetterCallback_plain),
            None,
            None,
            None,
            Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
            property_handler_flags::kNonMasking,
        ),
    );
    let ctx = Context::New(
        CcTest::isolate(),
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(object_template),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    let code = v8_str(c"function x() {return 43;};".as_ptr());
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
            ctx,
            code,
            std::ptr::null_mut::<ScriptOrigin>(),
        ))),
        ctx,
    ));
}

pub static register_NonMaskingInterceptor: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_NonMaskingInterceptor() {
    RegisterThreadedTest::ctor(
        register_NonMaskingInterceptor.p(),
        Some(TestNonMaskingInterceptor),
        c"NonMaskingInterceptor".as_ptr(),
    );
}

pub static register_test_NonMaskingInterceptor: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NonMaskingInterceptor() {
    CcTest::ctor(
        register_test_NonMaskingInterceptor.p(),
        Some(TestNonMaskingInterceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"NonMaskingInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_NonMaskingInterceptor.p());
}

/// Check that function re-declarations throw if they are read-only.
pub unsafe fn TestSetterCallbackFunctionDeclarationInterceptorThrow() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let templ = FunctionTemplate::New(
        CcTest::isolate(),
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
    let object_template = FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const templ));
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const object_template),
        &NamedPropertyHandlerConfiguration::new(
            None,
            Some(SetterCallback_plain),
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    let ctx = Context::New(
        CcTest::isolate(),
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(object_template),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    *set_was_called.p() = false;
    let mut code = v8_str(
        c"function x() {return 42;};Object.defineProperty(this, 'x', {configurable: false, writable: false});x();"
            .as_ptr(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        42,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                    ctx,
                    code,
                    std::ptr::null_mut::<ScriptOrigin>(),
                ))),
                ctx,
            ))),
            ctx,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"42 == v8::Script::Compile(ctx, code) .ToLocalChecked() ->Run(ctx) .ToLocalChecked() ->Int32Value(ctx) .FromJust()");
    rt::check!(*set_was_called.p(), V8_Fatal, c"set_was_called");
    rt::local!(try_catch, TryCatch);
    TryCatch::ctor(try_catch, CcTest::isolate());
    let _try_catch = rt::guard(try_catch);
    *set_was_called.p() = false;
    // Redeclare function that is read-only.
    code = v8_str(c"function x() {return 43;};".as_ptr());
    rt::check!(
        Script::Run(
            Local::<Script>::op_arrow(&MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                ctx,
                code,
                std::ptr::null_mut::<ScriptOrigin>()
            ))),
            ctx
        )
        .IsEmpty(),
        V8_Fatal,
        c"v8::Script::Compile(ctx, code).ToLocalChecked()->Run(ctx).IsEmpty()"
    );
    rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
    rt::check!(!*set_was_called.p(), V8_Fatal, c"!set_was_called");
}

pub static register_SetterCallbackFunctionDeclarationInterceptorThrow: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_SetterCallbackFunctionDeclarationInterceptorThrow() {
    RegisterThreadedTest::ctor(
        register_SetterCallbackFunctionDeclarationInterceptorThrow.p(),
        Some(TestSetterCallbackFunctionDeclarationInterceptorThrow),
        c"SetterCallbackFunctionDeclarationInterceptorThrow".as_ptr(),
    );
}

pub static register_test_SetterCallbackFunctionDeclarationInterceptorThrow: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SetterCallbackFunctionDeclarationInterceptorThrow() {
    CcTest::ctor(
        register_test_SetterCallbackFunctionDeclarationInterceptorThrow.p(),
        Some(TestSetterCallbackFunctionDeclarationInterceptorThrow),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"SetterCallbackFunctionDeclarationInterceptorThrow".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_SetterCallbackFunctionDeclarationInterceptorThrow.p());
}

pub static get_was_called_in_order: rt::Global<bool> = rt::Global::new(false);

pub static define_was_called_in_order: rt::Global<bool> = rt::Global::new(false);

pub unsafe fn GetterCallbackOrder_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    GetterCallbackOrder(rt::same_bytes(p0), p1)
}

pub unsafe fn GetterCallbackOrder(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    *get_was_called_in_order.p() = true;
    rt::check!(!*define_was_called_in_order.p(), V8_Fatal, c"!define_was_called_in_order");
    ReturnValue::<Value>::Set_T::<Name>(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        property,
    );
    intercepted::kYes
}

pub unsafe fn DefinerCallbackOrder_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    DefinerCallbackOrder(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn DefinerCallbackOrder(
    property: Local<Name>,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    // Get called before DefineProperty because we query the descriptor first.
    rt::check!(*get_was_called_in_order.p(), V8_Fatal, c"get_was_called_in_order");
    *define_was_called_in_order.p() = true;
    intercepted::kNo
}

/// Check that getter callback is called before definer callback.
pub unsafe fn TestDefinerCallbackGetAndDefine() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let templ = FunctionTemplate::New(
        CcTest::isolate(),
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
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandlerFla(
            Some(GetterCallbackOrder_plain),
            Some(SetterCallback_plain),
            None,
            None,
            None,
            Some(DefinerCallbackOrder_plain),
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
            Local::<Function>::op_arrow(&MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    rt::check!(!*get_was_called_in_order.p(), V8_Fatal, c"!get_was_called_in_order");
    rt::check!(!*define_was_called_in_order.p(), V8_Fatal, c"!define_was_called_in_order");
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&v8_compile(
            c"Object.defineProperty(obj, 'x', {set: function() {return 17;}});".as_ptr(),
        )),
        LocalContext::local(env),
    ));
    rt::check!(*get_was_called_in_order.p(), V8_Fatal, c"get_was_called_in_order");
    rt::check!(*define_was_called_in_order.p(), V8_Fatal, c"define_was_called_in_order");
}

pub static register_DefinerCallbackGetAndDefine: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_DefinerCallbackGetAndDefine() {
    RegisterThreadedTest::ctor(
        register_DefinerCallbackGetAndDefine.p(),
        Some(TestDefinerCallbackGetAndDefine),
        c"DefinerCallbackGetAndDefine".as_ptr(),
    );
}

pub static register_test_DefinerCallbackGetAndDefine: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_DefinerCallbackGetAndDefine() {
    CcTest::ctor(
        register_test_DefinerCallbackGetAndDefine.p(),
        Some(TestDefinerCallbackGetAndDefine),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"DefinerCallbackGetAndDefine".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_DefinerCallbackGetAndDefine.p());
}

/// Workaround for no-snapshot builds: only intercept once Context::New() is
/// done, otherwise we'll intercept
/// bootstrapping like defining array on the global object.
pub static context_is_done: rt::Global<bool> = rt::Global::new(false);

pub static getter_callback_was_called: rt::Global<bool> = rt::Global::new(false);

pub unsafe fn ReturnUndefinedGetterCallback_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    ReturnUndefinedGetterCallback(rt::same_bytes(p0), p1)
}

pub unsafe fn ReturnUndefinedGetterCallback(
    property: Local<Name>,
    info: *const PropertyCallbackInfo<Value>,
) -> Intercepted {
    if *context_is_done.p() {
        *getter_callback_was_called.p() = true;
        ReturnValue::<Value>::SetUndefined(&mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info));
        return intercepted::kYes;
    }
    intercepted::kNo
}

/// Check that an interceptor is not invoked during ES6 style definitions inside
/// an object literal.
pub unsafe fn TestInObjectLiteralDefinitionWithInterceptor() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    // Set up a context in which all global object definitions are intercepted.
    let templ = FunctionTemplate::New(
        CcTest::isolate(),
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
    let object_template = FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const templ));
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const object_template),
        &NamedPropertyHandlerConfiguration::new(
            Some(ReturnUndefinedGetterCallback_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    let ctx = Context::New(
        CcTest::isolate(),
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(object_template),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    *context_is_done.p() = true;
    // The interceptor returns undefined for any global object,
    // so setting a property on an object should throw.
    let mut code = v8_str(c"var o = {}; o.x = 5".as_ptr());
    {
        *getter_callback_was_called.p() = false;
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(try_catch, CcTest::isolate());
        let _try_catch = rt::guard(try_catch);
        rt::check!(
            Script::Run(
                Local::<Script>::op_arrow(&MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                    ctx,
                    code,
                    std::ptr::null_mut::<ScriptOrigin>()
                ))),
                ctx
            )
            .IsEmpty(),
            V8_Fatal,
            c"v8::Script::Compile(ctx, code).ToLocalChecked()->Run(ctx).IsEmpty()"
        );
        rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
        rt::check!(*getter_callback_was_called.p(), V8_Fatal, c"getter_callback_was_called");
    }
    // Defining a property in the object literal should not throw
    // because the interceptor is not invoked.
    {
        *getter_callback_was_called.p() = false;
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(try_catch, CcTest::isolate());
        let _try_catch_2 = rt::guard(try_catch);
        code = v8_str(c"var l = {x: 5};".as_ptr());
        rt::check!(
            Value::IsUndefined(Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                    ctx,
                    code,
                    std::ptr::null_mut::<ScriptOrigin>()
                ))),
                ctx
            )))),
            V8_Fatal,
            c"v8::Script::Compile(ctx, code) .ToLocalChecked() ->Run(ctx) .ToLocalChecked() ->IsUndefined()"
        );
        rt::check!(!TryCatch::HasCaught(try_catch), V8_Fatal, c"!try_catch.HasCaught()");
        rt::check!(!*getter_callback_was_called.p(), V8_Fatal, c"!getter_callback_was_called");
    }
}

pub static register_InObjectLiteralDefinitionWithInterceptor: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InObjectLiteralDefinitionWithInterceptor() {
    RegisterThreadedTest::ctor(
        register_InObjectLiteralDefinitionWithInterceptor.p(),
        Some(TestInObjectLiteralDefinitionWithInterceptor),
        c"InObjectLiteralDefinitionWithInterceptor".as_ptr(),
    );
}

pub static register_test_InObjectLiteralDefinitionWithInterceptor: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InObjectLiteralDefinitionWithInterceptor() {
    CcTest::ctor(
        register_test_InObjectLiteralDefinitionWithInterceptor.p(),
        Some(TestInObjectLiteralDefinitionWithInterceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InObjectLiteralDefinitionWithInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InObjectLiteralDefinitionWithInterceptor.p());
}

pub unsafe fn TestInterceptorHasOwnProperty() {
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
    let instance_templ = FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const fun_templ));
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const instance_templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(InterceptorHasOwnPropertyGetter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    let function = MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
        Local::<FunctionTemplate>::op_arrow(&raw const fun_templ),
        LocalContext::local(context),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"constructor".as_ptr())),
        Local::<Value>::new_T_373::<Function>(function),
    ));
    let mut value = CompileRun(c"var o = new constructor();o.hasOwnProperty('ostehaps');".as_ptr());
    rt::check!(
        !Value::BooleanValue(Local::<Value>::op_arrow(&raw const value), isolate),
        V8_Fatal,
        c"!value->BooleanValue(isolate)"
    );
    value = CompileRun(c"o.ostehaps = 42;o.hasOwnProperty('ostehaps');".as_ptr());
    rt::check!(
        Value::BooleanValue(Local::<Value>::op_arrow(&raw const value), isolate),
        V8_Fatal,
        c"value->BooleanValue(isolate)"
    );
    value = CompileRun(c"var p = new constructor();p.hasOwnProperty('ostehaps');".as_ptr());
    rt::check!(
        !Value::BooleanValue(Local::<Value>::op_arrow(&raw const value), isolate),
        V8_Fatal,
        c"!value->BooleanValue(isolate)"
    );
}

pub static register_InterceptorHasOwnProperty: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorHasOwnProperty() {
    RegisterThreadedTest::ctor(
        register_InterceptorHasOwnProperty.p(),
        Some(TestInterceptorHasOwnProperty),
        c"InterceptorHasOwnProperty".as_ptr(),
    );
}

pub static register_test_InterceptorHasOwnProperty: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorHasOwnProperty() {
    CcTest::ctor(
        register_test_InterceptorHasOwnProperty.p(),
        Some(TestInterceptorHasOwnProperty),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorHasOwnProperty".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorHasOwnProperty.p());
}

pub unsafe fn TestInterceptorHasOwnPropertyCausingGC() {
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
    let instance_templ = FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const fun_templ));
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const instance_templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(InterceptorHasOwnPropertyGetterGC_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    let function = MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
        Local::<FunctionTemplate>::op_arrow(&raw const fun_templ),
        LocalContext::local(context),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"constructor".as_ptr())),
        Local::<Value>::new_T_373::<Function>(function),
    ));
    // Let's first make some stuff so we can be sure to get a good GC.
    CompileRun(c"function makestr(size) {  switch (size) {    case 1: return 'f';    case 2: return 'fo';    case 3: return 'foo';  }  return makestr(size >> 1) + makestr((size + 1) >> 1);}var x = makestr(12345);x = makestr(31415);x = makestr(23456);".as_ptr());
    let value =
        CompileRun(c"var o = new constructor();o.__proto__ = new String(x);o.hasOwnProperty('ostehaps');".as_ptr());
    rt::check!(
        !Value::BooleanValue(Local::<Value>::op_arrow(&raw const value), isolate),
        V8_Fatal,
        c"!value->BooleanValue(isolate)"
    );
}

pub static register_InterceptorHasOwnPropertyCausingGC: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorHasOwnPropertyCausingGC() {
    RegisterThreadedTest::ctor(
        register_InterceptorHasOwnPropertyCausingGC.p(),
        Some(TestInterceptorHasOwnPropertyCausingGC),
        c"InterceptorHasOwnPropertyCausingGC".as_ptr(),
    );
}

pub static register_test_InterceptorHasOwnPropertyCausingGC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorHasOwnPropertyCausingGC() {
    CcTest::ctor(
        register_test_InterceptorHasOwnPropertyCausingGC.p(),
        Some(TestInterceptorHasOwnPropertyCausingGC),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorHasOwnPropertyCausingGC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorHasOwnPropertyCausingGC.p());
}

pub unsafe fn CheckInterceptorIC_fn(
    getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> Intercepted>,
    setter: Option<unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> Intercepted>,
    query: Option<unsafe fn(usize, *const PropertyCallbackInfo<Integer>) -> Intercepted>,
    definer: Option<unsafe fn(usize, *const PropertyDescriptor, *const PropertyCallbackInfo<Boolean>) -> Intercepted>,
    flags: PropertyHandlerFlags,
    source: *const i8,
    mut expected: __Cr_optional_15d95<i32>,
) {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    // deleter
    // enumerator
    // descriptor
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
            getter,
            setter,
            query,
            None,
            None,
            definer,
            None,
            Local::<Data>::new_T_373::<String_>(v8_str(c"data".as_ptr())),
            flags,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"o".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    let value = CompileRun(source);
    if expected.__Cr_to_bool_const_b2e93() {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut expected),
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const value),
                LocalContext::local(context),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"*expected == value->Int32Value(context.local()).FromJust()");
    } else {
        rt::check!(value.base.base.IsEmpty(), V8_Fatal, c"value.IsEmpty()");
    }
}

pub unsafe fn CheckInterceptorIC(
    getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> Intercepted>,
    query: Option<unsafe fn(usize, *const PropertyCallbackInfo<Integer>) -> Intercepted>,
    source: *const i8,
    expected: __Cr_optional_15d95<i32>,
) {
    CheckInterceptorIC_fn(getter, None, query, None, property_handler_flags::kNone, source, expected);
}

pub unsafe fn CheckInterceptorLoadIC(
    getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> Intercepted>,
    source: *const i8,
    expected: i32,
) {
    CheckInterceptorIC_fn(
        getter,
        None,
        None,
        None,
        property_handler_flags::kNone,
        source,
        __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(expected),
    );
}

pub unsafe fn InterceptorLoadICGetter(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    ApiTestFuzzer::Fuzz();
    let isolate = CcTest::isolate();
    let _cmp = base_CmpEQImpl_T_T_424_5d25d::<Isolate>(
        isolate,
        PropertyCallbackInfo::<Value>::GetIsolate::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info),
    );
    rt::check!(_cmp, V8_Fatal, c"isolate == info.GetIsolate()");
    let context = Isolate::GetCurrentContext(isolate);
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<String_>::op_arrow(&v8_str(c"data".as_ptr())) as *const Value,
            context,
            PropertyCallbackInfo::<Value>::DataV2::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kCallbackInfoIndex },
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            >(info)
            .v8_As_const_432_fa655::<Value>()
        )),
        V8_Fatal,
        c"v8_str(\"data\") ->Equals(context, info.DataV2().As<v8::Value>()) .FromJust()"
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<String_>::op_arrow(&v8_str(c"x".as_ptr())) as *const Value,
            context,
            Local::<Value>::new_T_373::<Name>(name)
        )),
        V8_Fatal,
        c"v8_str(\"x\")->Equals(context, name).FromJust()"
    );
    ReturnValue::<Value>::Set_T::<Integer>(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        Integer::New(isolate, 42),
    );
    intercepted::kYes
}

pub unsafe fn InterceptorLoadICGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    InterceptorLoadICGetter(rt::same_bytes(p0), p1)
}

/// This test should hit the load IC for the interceptor case.
pub unsafe fn TestInterceptorLoadIC() {
    CheckInterceptorLoadIC(
        Some(InterceptorLoadICGetter_plain),
        c"var result = 0;for (var i = 0; i < 1000; i++) {  result = o.x;}".as_ptr(),
        42,
    );
}

pub static register_InterceptorLoadIC: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorLoadIC() {
    RegisterThreadedTest::ctor(
        register_InterceptorLoadIC.p(),
        Some(TestInterceptorLoadIC),
        c"InterceptorLoadIC".as_ptr(),
    );
}

pub static register_test_InterceptorLoadIC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorLoadIC() {
    CcTest::ctor(
        register_test_InterceptorLoadIC.p(),
        Some(TestInterceptorLoadIC),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadIC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorLoadIC.p());
}

// Below go several tests which verify that JITing for various
// configurations of interceptor and explicit fields works fine
// (those cases are special cased to get better performance).

pub unsafe fn InterceptorLoadXICGetter(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    let isolate = PropertyCallbackInfo::<Value>::GetIsolate::<
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    if Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
        Local::<String_>::op_arrow(&v8_str(c"x".as_ptr())) as *const Value,
        Isolate::GetCurrentContext(isolate),
        Local::<Value>::new_T_373::<Name>(name),
    )) {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::Fuzz();
        ReturnValue::<Value>::Set_i32(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            42,
        );
        return intercepted::kYes;
    }
    intercepted::kNo
}

pub unsafe fn InterceptorLoadXICGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    InterceptorLoadXICGetter(rt::same_bytes(p0), p1)
}

pub unsafe fn InterceptorLoadXICGetterWithSideEffects(
    name: Local<Name>,
    info: *const PropertyCallbackInfo<Value>,
) -> Intercepted {
    // TODO(ishell): figure out what is the test supposed to do regarding
    // producing side effects but claiming that the interceptor hasn't
    // intercepted the operation. Is it about restarting the lookup iterator?
    ApiTestFuzzer::Fuzz();
    CompileRun(c"interceptor_getter_side_effect()".as_ptr());
    let isolate = PropertyCallbackInfo::<Value>::GetIsolate::<
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    if Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
        Local::<String_>::op_arrow(&v8_str(c"x".as_ptr())) as *const Value,
        Isolate::GetCurrentContext(isolate),
        Local::<Value>::new_T_373::<Name>(name),
    )) {
        ReturnValue::<Value>::Set_i32(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            42,
        );
        return intercepted::kYes;
    }
    intercepted::kNo
}

pub unsafe fn InterceptorLoadXICGetterWithSideEffects_plain(
    p0: usize,
    p1: *const PropertyCallbackInfo<Value>,
) -> Intercepted {
    InterceptorLoadXICGetterWithSideEffects(rt::same_bytes(p0), p1)
}

pub unsafe fn TestInterceptorLoadICWithFieldOnHolder() {
    CheckInterceptorLoadIC(
        Some(InterceptorLoadXICGetter_plain),
        c"var result = 0;o.y = 239;for (var i = 0; i < 1000; i++) {  result = o.y;}".as_ptr(),
        239,
    );
}

pub static register_InterceptorLoadICWithFieldOnHolder: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorLoadICWithFieldOnHolder() {
    RegisterThreadedTest::ctor(
        register_InterceptorLoadICWithFieldOnHolder.p(),
        Some(TestInterceptorLoadICWithFieldOnHolder),
        c"InterceptorLoadICWithFieldOnHolder".as_ptr(),
    );
}

pub static register_test_InterceptorLoadICWithFieldOnHolder: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorLoadICWithFieldOnHolder() {
    CcTest::ctor(
        register_test_InterceptorLoadICWithFieldOnHolder.p(),
        Some(TestInterceptorLoadICWithFieldOnHolder),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadICWithFieldOnHolder".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorLoadICWithFieldOnHolder.p());
}

pub unsafe fn TestInterceptorLoadICWithSubstitutedProto() {
    CheckInterceptorLoadIC(
        Some(InterceptorLoadXICGetter_plain),
        c"var result = 0;o.__proto__ = { 'y': 239 };for (var i = 0; i < 1000; i++) {  result = o.y + o.x;}".as_ptr(),
        239 + 42,
    );
}

pub static register_InterceptorLoadICWithSubstitutedProto: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorLoadICWithSubstitutedProto() {
    RegisterThreadedTest::ctor(
        register_InterceptorLoadICWithSubstitutedProto.p(),
        Some(TestInterceptorLoadICWithSubstitutedProto),
        c"InterceptorLoadICWithSubstitutedProto".as_ptr(),
    );
}

pub static register_test_InterceptorLoadICWithSubstitutedProto: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorLoadICWithSubstitutedProto() {
    CcTest::ctor(
        register_test_InterceptorLoadICWithSubstitutedProto.p(),
        Some(TestInterceptorLoadICWithSubstitutedProto),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadICWithSubstitutedProto".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorLoadICWithSubstitutedProto.p());
}

pub unsafe fn TestInterceptorLoadICWithPropertyOnProto() {
    CheckInterceptorLoadIC(
        Some(InterceptorLoadXICGetter_plain),
        c"var result = 0;o.__proto__.y = 239;for (var i = 0; i < 1000; i++) {  result = o.y + o.x;}".as_ptr(),
        239 + 42,
    );
}

pub static register_InterceptorLoadICWithPropertyOnProto: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorLoadICWithPropertyOnProto() {
    RegisterThreadedTest::ctor(
        register_InterceptorLoadICWithPropertyOnProto.p(),
        Some(TestInterceptorLoadICWithPropertyOnProto),
        c"InterceptorLoadICWithPropertyOnProto".as_ptr(),
    );
}

pub static register_test_InterceptorLoadICWithPropertyOnProto: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorLoadICWithPropertyOnProto() {
    CcTest::ctor(
        register_test_InterceptorLoadICWithPropertyOnProto.p(),
        Some(TestInterceptorLoadICWithPropertyOnProto),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadICWithPropertyOnProto".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorLoadICWithPropertyOnProto.p());
}

pub unsafe fn TestInterceptorLoadICUndefined() {
    CheckInterceptorLoadIC(
        Some(InterceptorLoadXICGetter_plain),
        c"var result = 0;for (var i = 0; i < 1000; i++) {  result = (o.y == undefined) ? 239 : 42;}".as_ptr(),
        239,
    );
}

pub static register_InterceptorLoadICUndefined: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorLoadICUndefined() {
    RegisterThreadedTest::ctor(
        register_InterceptorLoadICUndefined.p(),
        Some(TestInterceptorLoadICUndefined),
        c"InterceptorLoadICUndefined".as_ptr(),
    );
}

pub static register_test_InterceptorLoadICUndefined: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorLoadICUndefined() {
    CcTest::ctor(
        register_test_InterceptorLoadICUndefined.p(),
        Some(TestInterceptorLoadICUndefined),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadICUndefined".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorLoadICUndefined.p());
}

pub unsafe fn TestInterceptorLoadICWithOverride() {
    CheckInterceptorLoadIC(Some(InterceptorLoadXICGetter_plain), c"fst = new Object();  fst.__proto__ = o;snd = new Object();  snd.__proto__ = fst;var result1 = 0;for (var i = 0; i < 1000;  i++) {  result1 = snd.x;}fst.x = 239;var result = 0;for (var i = 0; i < 1000; i++) {  result = snd.x;}result + result1".as_ptr(), 239 + 42);
}

pub static register_InterceptorLoadICWithOverride: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorLoadICWithOverride() {
    RegisterThreadedTest::ctor(
        register_InterceptorLoadICWithOverride.p(),
        Some(TestInterceptorLoadICWithOverride),
        c"InterceptorLoadICWithOverride".as_ptr(),
    );
}

pub static register_test_InterceptorLoadICWithOverride: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorLoadICWithOverride() {
    CcTest::ctor(
        register_test_InterceptorLoadICWithOverride.p(),
        Some(TestInterceptorLoadICWithOverride),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadICWithOverride".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorLoadICWithOverride.p());
}

/// Test the case when we stored field into
/// a stub, but interceptor produced value on its own.
pub unsafe fn TestInterceptorLoadICFieldNotNeeded() {
    // Now it should be ICed and keep a reference to x defined on proto
    CheckInterceptorLoadIC(Some(InterceptorLoadXICGetter_plain), c"proto = new Object();o.__proto__ = proto;proto.x = 239;for (var i = 0; i < 1000; i++) {  o.x;}var result = 0;for (var i = 0; i < 1000; i++) {  result += o.x;}result;".as_ptr(), 42 * 1000);
}

pub static register_InterceptorLoadICFieldNotNeeded: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorLoadICFieldNotNeeded() {
    RegisterThreadedTest::ctor(
        register_InterceptorLoadICFieldNotNeeded.p(),
        Some(TestInterceptorLoadICFieldNotNeeded),
        c"InterceptorLoadICFieldNotNeeded".as_ptr(),
    );
}

pub static register_test_InterceptorLoadICFieldNotNeeded: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorLoadICFieldNotNeeded() {
    CcTest::ctor(
        register_test_InterceptorLoadICFieldNotNeeded.p(),
        Some(TestInterceptorLoadICFieldNotNeeded),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadICFieldNotNeeded".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorLoadICFieldNotNeeded.p());
}

/// Test the case when we stored field into
/// a stub, but it got invalidated later on.
pub unsafe fn TestInterceptorLoadICInvalidatedField() {
    // Now it should be ICed and keep a reference to y defined on proto2
    CheckInterceptorLoadIC(Some(InterceptorLoadXICGetter_plain), c"proto1 = new Object();proto2 = new Object();o.__proto__ = proto1;proto1.__proto__ = proto2;proto2.y = 239;for (var i = 0; i < 1000; i++) {  o.y;}proto1.y = 42;var result = 0;for (var i = 0; i < 1000; i++) {  result += o.y;}result;".as_ptr(), 42 * 1000);
}

pub static register_InterceptorLoadICInvalidatedField: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorLoadICInvalidatedField() {
    RegisterThreadedTest::ctor(
        register_InterceptorLoadICInvalidatedField.p(),
        Some(TestInterceptorLoadICInvalidatedField),
        c"InterceptorLoadICInvalidatedField".as_ptr(),
    );
}

pub static register_test_InterceptorLoadICInvalidatedField: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorLoadICInvalidatedField() {
    CcTest::ctor(
        register_test_InterceptorLoadICInvalidatedField.p(),
        Some(TestInterceptorLoadICInvalidatedField),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadICInvalidatedField".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorLoadICInvalidatedField.p());
}

pub static interceptor_load_not_handled_calls: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn InterceptorLoadNotHandled(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    *interceptor_load_not_handled_calls.p() = (*interceptor_load_not_handled_calls.p()).wrapping_add(1);
    intercepted::kNo
}

pub unsafe fn InterceptorLoadNotHandled_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    InterceptorLoadNotHandled(rt::same_bytes(p0), p1)
}

/// Test how post-interceptor lookups are done in the non-cacheable
/// case: the interceptor should not be invoked during this lookup.
pub unsafe fn TestInterceptorLoadICPostInterceptor() {
    *interceptor_load_not_handled_calls.p() = 0;
    CheckInterceptorLoadIC(Some(InterceptorLoadNotHandled_plain), c"receiver = new Object();receiver.__proto__ = o;proto = new Object();/* Make proto a slow-case object. */for (var i = 0; i < 1000; i++) {  proto[\"xxxxxxxx\" + i] = [];}proto.x = 17;o.__proto__ = proto;var result = 0;for (var i = 0; i < 1000; i++) {  result += receiver.x;}result;".as_ptr(), 17 * 1000);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1000, *interceptor_load_not_handled_calls.p());
    rt::check!(_cmp, V8_Fatal, c"1000 == interceptor_load_not_handled_calls");
}

pub static register_InterceptorLoadICPostInterceptor: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorLoadICPostInterceptor() {
    RegisterThreadedTest::ctor(
        register_InterceptorLoadICPostInterceptor.p(),
        Some(TestInterceptorLoadICPostInterceptor),
        c"InterceptorLoadICPostInterceptor".as_ptr(),
    );
}

pub static register_test_InterceptorLoadICPostInterceptor: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorLoadICPostInterceptor() {
    CcTest::ctor(
        register_test_InterceptorLoadICPostInterceptor.p(),
        Some(TestInterceptorLoadICPostInterceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadICPostInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorLoadICPostInterceptor.p());
}

/// Test the case when we stored field into
/// a stub, but it got invalidated later on due to override on
/// global object which is between interceptor and fields' holders.
pub unsafe fn TestInterceptorLoadICInvalidatedFieldViaGlobal() {
    // set a global to be a proto of o.
    // Now it should be ICed and keep a reference to y defined on
    // field_holder.
    // Assign on a global.
    CheckInterceptorLoadIC(Some(InterceptorLoadXICGetter_plain), c"o.__proto__ = this;this.__proto__.y = 239;for (var i = 0; i < 10; i++) {  if (o.y != 239) throw 'oops: ' + o.y;}this.y = 42;var result = 0;for (var i = 0; i < 10; i++) {  result += o.y;}result;".as_ptr(), 42 * 10);
}

pub static register_InterceptorLoadICInvalidatedFieldViaGlobal: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorLoadICInvalidatedFieldViaGlobal() {
    RegisterThreadedTest::ctor(
        register_InterceptorLoadICInvalidatedFieldViaGlobal.p(),
        Some(TestInterceptorLoadICInvalidatedFieldViaGlobal),
        c"InterceptorLoadICInvalidatedFieldViaGlobal".as_ptr(),
    );
}

pub static register_test_InterceptorLoadICInvalidatedFieldViaGlobal: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorLoadICInvalidatedFieldViaGlobal() {
    CcTest::ctor(
        register_test_InterceptorLoadICInvalidatedFieldViaGlobal.p(),
        Some(TestInterceptorLoadICInvalidatedFieldViaGlobal),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadICInvalidatedFieldViaGlobal".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorLoadICInvalidatedFieldViaGlobal.p());
}

pub unsafe fn SetOnHolder(name: Local<Name>, value: Local<Value>, info: *const PropertyCallbackInfo<Boolean>) {
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::CreateDataProperty_Local_Name(
        Local::<Object>::op_arrow(&PropertyCallbackInfo::<Boolean>::Holder::<
            { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kHolderIndex },
        >(info)),
        Isolate::GetCurrentContext(PropertyCallbackInfo::<Boolean>::GetIsolate::<
            { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
        >(info)),
        name,
        value,
    ));
}

pub unsafe fn SetOnHolder_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
    SetOnHolder(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

pub unsafe fn TestInterceptorLoadICWithCallbackOnHolder() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(InterceptorLoadXICGetter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    Template::SetNativeDataProperty(
        Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
        Local::<Name>::new_T_373::<String_>(v8_str(c"y".as_ptr())),
        Some(Return239Callback_plain),
        None,
        Local::<Data>::new(),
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
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"o".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    // Check the case when receiver and interceptor's holder
    // are the same objects.
    let mut value = CompileRun(c"var result = 0;for (var i = 0; i < 7; i++) {  result = o.y;}".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        239,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&raw const value),
            LocalContext::local(context),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"239 == value->Int32Value(context.local()).FromJust()");
    // Check the case when interceptor's holder is in proto chain
    // of receiver.
    value = CompileRun(c"r = { __proto__: o };var result = 0;for (var i = 0; i < 7; i++) {  result = r.y;}".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        239,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&raw const value),
            LocalContext::local(context),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"239 == value->Int32Value(context.local()).FromJust()");
}

pub static register_InterceptorLoadICWithCallbackOnHolder: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorLoadICWithCallbackOnHolder() {
    RegisterThreadedTest::ctor(
        register_InterceptorLoadICWithCallbackOnHolder.p(),
        Some(TestInterceptorLoadICWithCallbackOnHolder),
        c"InterceptorLoadICWithCallbackOnHolder".as_ptr(),
    );
}

pub static register_test_InterceptorLoadICWithCallbackOnHolder: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorLoadICWithCallbackOnHolder() {
    CcTest::ctor(
        register_test_InterceptorLoadICWithCallbackOnHolder.p(),
        Some(TestInterceptorLoadICWithCallbackOnHolder),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadICWithCallbackOnHolder".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorLoadICWithCallbackOnHolder.p());
}

pub unsafe fn TestInterceptorLoadICWithCallbackOnProto() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ_o = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const templ_o),
        &NamedPropertyHandlerConfiguration::new(
            Some(InterceptorLoadXICGetter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    let templ_p = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::SetNativeDataProperty(
        Local::<ObjectTemplate>::op_arrow(&raw const templ_p) as *mut Template,
        Local::<Name>::new_T_373::<String_>(v8_str(c"y".as_ptr())),
        Some(Return239Callback_plain),
        None,
        Local::<Data>::new(),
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
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"o".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ_o),
            LocalContext::local(context),
        ))),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"p".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ_p),
            LocalContext::local(context),
        ))),
    ));
    // Check the case when receiver and interceptor's holder
    // are the same objects.
    let mut value =
        CompileRun(c"o.__proto__ = p;var result = 0;for (var i = 0; i < 7; i++) {  result = o.x + o.y;}".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        239 + 42,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&raw const value),
            LocalContext::local(context),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"239 + 42 == value->Int32Value(context.local()).FromJust()");
    // Check the case when interceptor's holder is in proto chain
    // of receiver.
    value =
        CompileRun(c"r = { __proto__: o };var result = 0;for (var i = 0; i < 7; i++) {  result = r.x + r.y;}".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        239 + 42,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&raw const value),
            LocalContext::local(context),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"239 + 42 == value->Int32Value(context.local()).FromJust()");
}

pub static register_InterceptorLoadICWithCallbackOnProto: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorLoadICWithCallbackOnProto() {
    RegisterThreadedTest::ctor(
        register_InterceptorLoadICWithCallbackOnProto.p(),
        Some(TestInterceptorLoadICWithCallbackOnProto),
        c"InterceptorLoadICWithCallbackOnProto".as_ptr(),
    );
}

pub static register_test_InterceptorLoadICWithCallbackOnProto: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorLoadICWithCallbackOnProto() {
    CcTest::ctor(
        register_test_InterceptorLoadICWithCallbackOnProto.p(),
        Some(TestInterceptorLoadICWithCallbackOnProto),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadICWithCallbackOnProto".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorLoadICWithCallbackOnProto.p());
}

pub unsafe fn TestInterceptorLoadICForCallbackWithOverride() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(InterceptorLoadXICGetter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    Template::SetNativeDataProperty(
        Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
        Local::<Name>::new_T_373::<String_>(v8_str(c"y".as_ptr())),
        Some(Return239Callback_plain),
        None,
        Local::<Data>::new(),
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
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"o".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    let value = CompileRun(c"fst = new Object();  fst.__proto__ = o;snd = new Object();  snd.__proto__ = fst;var result1 = 0;for (var i = 0; i < 7;  i++) {  result1 = snd.x;}fst.x = 239;var result = 0;for (var i = 0; i < 7; i++) {  result = snd.x;}result + result1".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        239 + 42,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&raw const value),
            LocalContext::local(context),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"239 + 42 == value->Int32Value(context.local()).FromJust()");
}

pub static register_InterceptorLoadICForCallbackWithOverride: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorLoadICForCallbackWithOverride() {
    RegisterThreadedTest::ctor(
        register_InterceptorLoadICForCallbackWithOverride.p(),
        Some(TestInterceptorLoadICForCallbackWithOverride),
        c"InterceptorLoadICForCallbackWithOverride".as_ptr(),
    );
}

pub static register_test_InterceptorLoadICForCallbackWithOverride: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorLoadICForCallbackWithOverride() {
    CcTest::ctor(
        register_test_InterceptorLoadICForCallbackWithOverride.p(),
        Some(TestInterceptorLoadICForCallbackWithOverride),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadICForCallbackWithOverride".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorLoadICForCallbackWithOverride.p());
}

/// Test the case when we stored callback into
/// a stub, but interceptor produced value on its own.
pub unsafe fn TestInterceptorLoadICCallbackNotNeeded() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ_o = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const templ_o),
        &NamedPropertyHandlerConfiguration::new(
            Some(InterceptorLoadXICGetter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    let templ_p = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::SetNativeDataProperty(
        Local::<ObjectTemplate>::op_arrow(&raw const templ_p) as *mut Template,
        Local::<Name>::new_T_373::<String_>(v8_str(c"y".as_ptr())),
        Some(Return239Callback_plain),
        None,
        Local::<Data>::new(),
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
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"o".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ_o),
            LocalContext::local(context),
        ))),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"p".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ_p),
            LocalContext::local(context),
        ))),
    ));
    // Now it should be ICed and keep a reference to x defined on p
    let value = CompileRun(c"o.__proto__ = p;for (var i = 0; i < 7; i++) {  o.x;}var result = 0;for (var i = 0; i < 7; i++) {  result += o.x;}result".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        42 * 7,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&raw const value),
            LocalContext::local(context),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"42 * 7 == value->Int32Value(context.local()).FromJust()");
}

pub static register_InterceptorLoadICCallbackNotNeeded: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorLoadICCallbackNotNeeded() {
    RegisterThreadedTest::ctor(
        register_InterceptorLoadICCallbackNotNeeded.p(),
        Some(TestInterceptorLoadICCallbackNotNeeded),
        c"InterceptorLoadICCallbackNotNeeded".as_ptr(),
    );
}

pub static register_test_InterceptorLoadICCallbackNotNeeded: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorLoadICCallbackNotNeeded() {
    CcTest::ctor(
        register_test_InterceptorLoadICCallbackNotNeeded.p(),
        Some(TestInterceptorLoadICCallbackNotNeeded),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadICCallbackNotNeeded".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorLoadICCallbackNotNeeded.p());
}

/// Test the case when we stored callback into
/// a stub, but it got invalidated later on.
pub unsafe fn TestInterceptorLoadICInvalidatedCallback() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ_o = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const templ_o),
        &NamedPropertyHandlerConfiguration::new(
            Some(InterceptorLoadXICGetter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    let templ_p = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::SetNativeDataProperty(
        Local::<ObjectTemplate>::op_arrow(&raw const templ_p) as *mut Template,
        Local::<Name>::new_T_373::<String_>(v8_str(c"y".as_ptr())),
        Some(Return239Callback_plain),
        Some(SetOnHolder_plain),
        Local::<Data>::new(),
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
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"o".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ_o),
            LocalContext::local(context),
        ))),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"p".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ_p),
            LocalContext::local(context),
        ))),
    ));
    // Now it should be ICed and keep a reference to y defined on p
    let value = CompileRun(c"inbetween = new Object();o.__proto__ = inbetween;inbetween.__proto__ = p;for (var i = 0; i < 10; i++) {  o.y;}inbetween.y = 42;var result = 0;for (var i = 0; i < 10; i++) {  result += o.y;}result".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        42 * 10,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&raw const value),
            LocalContext::local(context),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"42 * 10 == value->Int32Value(context.local()).FromJust()");
}

pub static register_InterceptorLoadICInvalidatedCallback: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorLoadICInvalidatedCallback() {
    RegisterThreadedTest::ctor(
        register_InterceptorLoadICInvalidatedCallback.p(),
        Some(TestInterceptorLoadICInvalidatedCallback),
        c"InterceptorLoadICInvalidatedCallback".as_ptr(),
    );
}

pub static register_test_InterceptorLoadICInvalidatedCallback: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorLoadICInvalidatedCallback() {
    CcTest::ctor(
        register_test_InterceptorLoadICInvalidatedCallback.p(),
        Some(TestInterceptorLoadICInvalidatedCallback),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadICInvalidatedCallback".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorLoadICInvalidatedCallback.p());
}

/// Test the case when we stored callback into
/// a stub, but it got invalidated later on due to override on
/// global object which is between interceptor and callbacks' holders.
pub unsafe fn TestInterceptorLoadICInvalidatedCallbackViaGlobal() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ_o = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const templ_o),
        &NamedPropertyHandlerConfiguration::new(
            Some(InterceptorLoadXICGetter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    let templ_p = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::SetNativeDataProperty(
        Local::<ObjectTemplate>::op_arrow(&raw const templ_p) as *mut Template,
        Local::<Name>::new_T_373::<String_>(v8_str(c"y".as_ptr())),
        Some(Return239Callback_plain),
        Some(SetOnHolder_plain),
        Local::<Data>::new(),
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
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"o".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ_o),
            LocalContext::local(context),
        ))),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"p".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ_p),
            LocalContext::local(context),
        ))),
    ));
    // Now it should be ICed and keep a reference to y defined on p
    let value = CompileRun(c"o.__proto__ = this;this.__proto__ = p;for (var i = 0; i < 10; i++) {  if (o.y != 239) throw 'oops: ' + o.y;}this.y = 42;var result = 0;for (var i = 0; i < 10; i++) {  result += o.y;}result".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        42 * 10,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&raw const value),
            LocalContext::local(context),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"42 * 10 == value->Int32Value(context.local()).FromJust()");
}

pub static register_InterceptorLoadICInvalidatedCallbackViaGlobal: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_InterceptorLoadICInvalidatedCallbackViaGlobal() {
    RegisterThreadedTest::ctor(
        register_InterceptorLoadICInvalidatedCallbackViaGlobal.p(),
        Some(TestInterceptorLoadICInvalidatedCallbackViaGlobal),
        c"InterceptorLoadICInvalidatedCallbackViaGlobal".as_ptr(),
    );
}

pub static register_test_InterceptorLoadICInvalidatedCallbackViaGlobal: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorLoadICInvalidatedCallbackViaGlobal() {
    CcTest::ctor(
        register_test_InterceptorLoadICInvalidatedCallbackViaGlobal.p(),
        Some(TestInterceptorLoadICInvalidatedCallbackViaGlobal),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadICInvalidatedCallbackViaGlobal".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorLoadICInvalidatedCallbackViaGlobal.p());
}

/// Test load of a non-existing global when a global object has an interceptor.
pub unsafe fn InterceptorLoadGlobalICGlobalWithInterceptor(masking: bool) {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ_global = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    let mut config = NamedPropertyHandlerConfiguration::new(
        Some(EmptyInterceptorGetter_plain),
        Some(EmptyInterceptorSetter_plain),
        None,
        None,
        None,
        Local::<Data>::new(),
        property_handler_flags::kNone,
    );
    if !masking {
        config.flags = property_handler_flags::kNonMasking;
    }
    ObjectTemplate::SetHandler(Local::<ObjectTemplate>::op_arrow(&raw const templ_global), &raw const config);
    rt::local!(context, LocalContext);
    LocalContext::ctor(context, std::ptr::null_mut::<ExtensionConfiguration>(), templ_global, Local::<Value>::new());
    let _context = rt::guard(context);
    let global_proxy = Utils::OpenDirectHandle_Object_JSReceiver(Context::Global(LocalContext::op_arrow(context)));
    rt::check!(
        IsJSGlobalProxy_Tagged_HeapObject(global_proxy.internal_op_deref_const_6bcd5().base),
        V8_Fatal,
        c"IsJSGlobalProxy(*global_proxy)"
    );
    let global =
        DirectHandle::<JSGlobalObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<JSReceiver, Null>, JSGlobalObject>(
                Map::prototype(
                    HeapObject::map(
                        global_proxy.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                    )
                    .op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            CcTest::i_isolate(),
        );
    rt::check!(
        Map::has_named_interceptor(
            HeapObject::map(global.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow()
        ),
        V8_Fatal,
        c"global->map()->has_named_interceptor()"
    );
    let mut value = CompileRun(c"var f = function() {   try {    x1;  } catch(e) {  }  return typeof x1 === 'undefined';};for (var i = 0; i < 10; i++) {  f();};f();".as_ptr());
    rt::check!(
        Value::BooleanValue(Local::<Value>::op_arrow(&raw const value), isolate),
        V8_Fatal,
        c"value->BooleanValue(isolate)"
    );
    value = CompileRun(c"var f = function() {   try {    x2;    return false;  } catch(e) {    return true;  }};for (var i = 0; i < 10; i++) {  f();};f();".as_ptr());
    rt::check!(
        Value::BooleanValue(Local::<Value>::op_arrow(&raw const value), isolate),
        V8_Fatal,
        c"value->BooleanValue(isolate)"
    );
    value = CompileRun(c"var f = function() {   try {    typeof(x3);    return true;  } catch(e) {    return false;  }};for (var i = 0; i < 10; i++) {  f();};f();".as_ptr());
    rt::check!(
        Value::BooleanValue(Local::<Value>::op_arrow(&raw const value), isolate),
        V8_Fatal,
        c"value->BooleanValue(isolate)"
    );
}

pub unsafe fn TestInterceptorLoadGlobalICGlobalWithNonMaskingInterceptor() {
    let masking = false;
    InterceptorLoadGlobalICGlobalWithInterceptor(masking);
}

pub static register_InterceptorLoadGlobalICGlobalWithNonMaskingInterceptor: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_InterceptorLoadGlobalICGlobalWithNonMaskingInterceptor() {
    RegisterThreadedTest::ctor(
        register_InterceptorLoadGlobalICGlobalWithNonMaskingInterceptor.p(),
        Some(TestInterceptorLoadGlobalICGlobalWithNonMaskingInterceptor),
        c"InterceptorLoadGlobalICGlobalWithNonMaskingInterceptor".as_ptr(),
    );
}

pub static register_test_InterceptorLoadGlobalICGlobalWithNonMaskingInterceptor: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorLoadGlobalICGlobalWithNonMaskingInterceptor() {
    CcTest::ctor(
        register_test_InterceptorLoadGlobalICGlobalWithNonMaskingInterceptor.p(),
        Some(TestInterceptorLoadGlobalICGlobalWithNonMaskingInterceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadGlobalICGlobalWithNonMaskingInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorLoadGlobalICGlobalWithNonMaskingInterceptor.p());
}

pub unsafe fn TestInterceptorLoadGlobalICGlobalWithMaskingInterceptor() {
    let masking = true;
    InterceptorLoadGlobalICGlobalWithInterceptor(masking);
}

pub static register_InterceptorLoadGlobalICGlobalWithMaskingInterceptor: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_InterceptorLoadGlobalICGlobalWithMaskingInterceptor() {
    RegisterThreadedTest::ctor(
        register_InterceptorLoadGlobalICGlobalWithMaskingInterceptor.p(),
        Some(TestInterceptorLoadGlobalICGlobalWithMaskingInterceptor),
        c"InterceptorLoadGlobalICGlobalWithMaskingInterceptor".as_ptr(),
    );
}

pub static register_test_InterceptorLoadGlobalICGlobalWithMaskingInterceptor: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorLoadGlobalICGlobalWithMaskingInterceptor() {
    CcTest::ctor(
        register_test_InterceptorLoadGlobalICGlobalWithMaskingInterceptor.p(),
        Some(TestInterceptorLoadGlobalICGlobalWithMaskingInterceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadGlobalICGlobalWithMaskingInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorLoadGlobalICGlobalWithMaskingInterceptor.p());
}

/// Test load of a non-existing global through prototype chain when a global
/// object has an interceptor.
pub unsafe fn InterceptorLoadICGlobalWithInterceptor(masking: bool) {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ_global = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    let mut config = NamedPropertyHandlerConfiguration::new(
        Some(GenericInterceptorGetter_plain),
        Some(GenericInterceptorSetter_plain),
        None,
        None,
        None,
        Local::<Data>::new(),
        property_handler_flags::kNone,
    );
    if !masking {
        config.flags = property_handler_flags::kNonMasking;
    }
    ObjectTemplate::SetHandler(Local::<ObjectTemplate>::op_arrow(&raw const templ_global), &raw const config);
    rt::local!(context, LocalContext);
    LocalContext::ctor(context, std::ptr::null_mut::<ExtensionConfiguration>(), templ_global, Local::<Value>::new());
    let _context = rt::guard(context);
    let global_proxy = Utils::OpenDirectHandle_Object_JSReceiver(Context::Global(LocalContext::op_arrow(context)));
    rt::check!(
        IsJSGlobalProxy_Tagged_HeapObject(global_proxy.internal_op_deref_const_6bcd5().base),
        V8_Fatal,
        c"IsJSGlobalProxy(*global_proxy)"
    );
    let global =
        DirectHandle::<JSGlobalObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<JSReceiver, Null>, JSGlobalObject>(
                Map::prototype(
                    HeapObject::map(
                        global_proxy.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                    )
                    .op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            CcTest::i_isolate(),
        );
    rt::check!(
        Map::has_named_interceptor(
            HeapObject::map(global.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow()
        ),
        V8_Fatal,
        c"global->map()->has_named_interceptor()"
    );
    ExpectInt32(c"(function() {  var f = function(obj) {     return obj.$foo;  };  this._str_$foo = 42;  var obj = { __proto__: this };  for (var i = 0; i < 1500; i++) obj['p' + i] = 0;  /* Ensure that |obj| is in dictionary mode. */  if (%HasFastProperties(obj)) return -1;  for (var i = 0; i < 3; i++) {    f(obj);  };  return f(obj);})();".as_ptr(), 42);
}

pub unsafe fn TestInterceptorLoadICGlobalWithNonMaskingInterceptor() {
    let masking = false;
    InterceptorLoadICGlobalWithInterceptor(masking);
}

pub static register_InterceptorLoadICGlobalWithNonMaskingInterceptor: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_InterceptorLoadICGlobalWithNonMaskingInterceptor() {
    RegisterThreadedTest::ctor(
        register_InterceptorLoadICGlobalWithNonMaskingInterceptor.p(),
        Some(TestInterceptorLoadICGlobalWithNonMaskingInterceptor),
        c"InterceptorLoadICGlobalWithNonMaskingInterceptor".as_ptr(),
    );
}

pub static register_test_InterceptorLoadICGlobalWithNonMaskingInterceptor: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorLoadICGlobalWithNonMaskingInterceptor() {
    CcTest::ctor(
        register_test_InterceptorLoadICGlobalWithNonMaskingInterceptor.p(),
        Some(TestInterceptorLoadICGlobalWithNonMaskingInterceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadICGlobalWithNonMaskingInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorLoadICGlobalWithNonMaskingInterceptor.p());
}

pub unsafe fn TestInterceptorLoadICGlobalWithMaskingInterceptor() {
    let masking = true;
    InterceptorLoadICGlobalWithInterceptor(masking);
}

pub static register_InterceptorLoadICGlobalWithMaskingInterceptor: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_InterceptorLoadICGlobalWithMaskingInterceptor() {
    RegisterThreadedTest::ctor(
        register_InterceptorLoadICGlobalWithMaskingInterceptor.p(),
        Some(TestInterceptorLoadICGlobalWithMaskingInterceptor),
        c"InterceptorLoadICGlobalWithMaskingInterceptor".as_ptr(),
    );
}

pub static register_test_InterceptorLoadICGlobalWithMaskingInterceptor: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorLoadICGlobalWithMaskingInterceptor() {
    CcTest::ctor(
        register_test_InterceptorLoadICGlobalWithMaskingInterceptor.p(),
        Some(TestInterceptorLoadICGlobalWithMaskingInterceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadICGlobalWithMaskingInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorLoadICGlobalWithMaskingInterceptor.p());
}

pub unsafe fn InterceptorLoadICGetter0(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    ApiTestFuzzer::Fuzz();
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<String_>::op_arrow(&v8_str(c"x".as_ptr())) as *const Value,
            Isolate::GetCurrentContext(PropertyCallbackInfo::<Value>::GetIsolate::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            >(info)),
            Local::<Value>::new_T_373::<Name>(name)
        )),
        V8_Fatal,
        c"v8_str(\"x\") ->Equals(info.GetIsolate()->GetCurrentContext(), name) .FromJust()"
    );
    ReturnValue::<Value>::Set_i32(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        0,
    );
    intercepted::kYes
}

pub unsafe fn InterceptorLoadICGetter0_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    InterceptorLoadICGetter0(rt::same_bytes(p0), p1)
}

pub unsafe fn TestInterceptorReturningZero() {
    CheckInterceptorLoadIC(Some(InterceptorLoadICGetter0_plain), c"o.x == undefined ? 1 : 0".as_ptr(), 0);
}

pub static register_InterceptorReturningZero: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorReturningZero() {
    RegisterThreadedTest::ctor(
        register_InterceptorReturningZero.p(),
        Some(TestInterceptorReturningZero),
        c"InterceptorReturningZero".as_ptr(),
    );
}

pub static register_test_InterceptorReturningZero: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorReturningZero() {
    CcTest::ctor(
        register_test_InterceptorReturningZero.p(),
        Some(TestInterceptorReturningZero),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorReturningZero".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorReturningZero.p());
}

pub unsafe fn HasICQuery_u32_64(name: u32, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    let isolate = CcTest::isolate();
    let _cmp = base_CmpEQImpl_T_T_424_5d25d::<Isolate>(
        isolate,
        PropertyCallbackInfo::<Integer>::GetIsolate::<
            { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
        >(info),
    );
    rt::check!(_cmp, V8_Fatal, c"isolate == info.GetIsolate()");
    if 64 != ABSENT {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::Fuzz();
        ReturnValue::<Integer>::Set_i32(
            &mut PropertyCallbackInfo::<Integer>::GetReturnValue::<
                { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kReturnValueIndex },
            >(info),
            64,
        );
        return intercepted::kYes;
    }
    intercepted::kNo
}

pub unsafe fn HasICQuery_u32_0(name: u32, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    let isolate = CcTest::isolate();
    let _cmp = base_CmpEQImpl_T_T_424_5d25d::<Isolate>(
        isolate,
        PropertyCallbackInfo::<Integer>::GetIsolate::<
            { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
        >(info),
    );
    rt::check!(_cmp, V8_Fatal, c"isolate == info.GetIsolate()");
    if 0 != ABSENT {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::Fuzz();
        ReturnValue::<Integer>::Set_i32(
            &mut PropertyCallbackInfo::<Integer>::GetReturnValue::<
                { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kReturnValueIndex },
            >(info),
            0,
        );
        return intercepted::kYes;
    }
    intercepted::kNo
}

pub unsafe fn HasICQuery<const ATTRIBUTE: u32, const N: i32>(
    name: Local<Name>,
    info: *const PropertyCallbackInfo<Integer>,
) -> Intercepted {
    let isolate = CcTest::isolate();
    let _cmp = base_CmpEQImpl_T_T_424_5d25d::<Isolate>(
        isolate,
        PropertyCallbackInfo::<Integer>::GetIsolate::<
            { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
        >(info),
    );
    rt::check!(_cmp, V8_Fatal, c"isolate == info.GetIsolate()");
    if ATTRIBUTE != ABSENT {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::Fuzz();
        ReturnValue::<Integer>::Set_i32(
            &mut PropertyCallbackInfo::<Integer>::GetReturnValue::<
                { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kReturnValueIndex },
            >(info),
            N,
        );
        return intercepted::kYes;
    }
    intercepted::kNo
}

pub unsafe fn HasICQuery_Local_Name_64_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    HasICQuery::<64, 64>(rt::same_bytes(p0), p1)
}

pub unsafe fn HasICQuery_Local_Name_0_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    HasICQuery::<0, 0>(rt::same_bytes(p0), p1)
}

pub unsafe fn HasICQueryToggle_u32(name: u32, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    *HasICQueryToggle_u32_is_absent.p() = !*HasICQueryToggle_u32_is_absent.p();
    let isolate = CcTest::isolate();
    let _cmp = base_CmpEQImpl_T_T_424_5d25d::<Isolate>(
        isolate,
        PropertyCallbackInfo::<Integer>::GetIsolate::<
            { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
        >(info),
    );
    rt::check!(_cmp, V8_Fatal, c"isolate == info.GetIsolate()");
    if !*HasICQueryToggle_u32_is_absent.p() {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::Fuzz();
        ReturnValue::<Integer>::Set_i32(
            &mut PropertyCallbackInfo::<Integer>::GetReturnValue::<
                { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kReturnValueIndex },
            >(info),
            None_ as i32,
        );
        return intercepted::kYes;
    }
    intercepted::kNo
}

pub unsafe fn HasICQueryToggle_Local_Name(
    name: Local<Name>,
    info: *const PropertyCallbackInfo<Integer>,
) -> Intercepted {
    *HasICQueryToggle_Local_Name_is_absent.p() = !*HasICQueryToggle_Local_Name_is_absent.p();
    let isolate = CcTest::isolate();
    let _cmp = base_CmpEQImpl_T_T_424_5d25d::<Isolate>(
        isolate,
        PropertyCallbackInfo::<Integer>::GetIsolate::<
            { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
        >(info),
    );
    rt::check!(_cmp, V8_Fatal, c"isolate == info.GetIsolate()");
    if !*HasICQueryToggle_Local_Name_is_absent.p() {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::Fuzz();
        ReturnValue::<Integer>::Set_i32(
            &mut PropertyCallbackInfo::<Integer>::GetReturnValue::<
                { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kReturnValueIndex },
            >(info),
            None_ as i32,
        );
        return intercepted::kYes;
    }
    intercepted::kNo
}

pub unsafe fn HasICQueryToggle_Local_Name_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    HasICQueryToggle_Local_Name(rt::same_bytes(p0), p1)
}

pub static HasICQueryToggle_u32_is_absent: rt::Global<bool> = rt::Global::new(false);

pub static HasICQueryToggle_Local_Name_is_absent: rt::Global<bool> = rt::Global::new(false);

pub unsafe fn HasICQuerySideEffect<const ATTRIBUTE: u32, const N: i32>(
    name: Local<Name>,
    info: *const PropertyCallbackInfo<Integer>,
) -> Intercepted {
    if ATTRIBUTE != ABSENT {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::Fuzz();
    }
    let isolate = CcTest::isolate();
    let _cmp = base_CmpEQImpl_T_T_424_5d25d::<Isolate>(
        isolate,
        PropertyCallbackInfo::<Integer>::GetIsolate::<
            { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
        >(info),
    );
    rt::check!(_cmp, V8_Fatal, c"isolate == info.GetIsolate()");
    CompileRun(c"interceptor_query_side_effect()".as_ptr());
    if ATTRIBUTE != ABSENT {
        ReturnValue::<Integer>::Set_i32(
            &mut PropertyCallbackInfo::<Integer>::GetReturnValue::<
                { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kReturnValueIndex },
            >(info),
            N,
        );
        return intercepted::kYes;
    }
    intercepted::kNo
}

pub unsafe fn HasICQuerySideEffect_Local_Name_64_plain(
    p0: usize,
    p1: *const PropertyCallbackInfo<Integer>,
) -> Intercepted {
    HasICQuerySideEffect::<64, 64>(rt::same_bytes(p0), p1)
}

pub unsafe fn HasICQuerySideEffect_Local_Name_0_plain(
    p0: usize,
    p1: *const PropertyCallbackInfo<Integer>,
) -> Intercepted {
    HasICQuerySideEffect::<0, 0>(rt::same_bytes(p0), p1)
}

pub static named_query_counter: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn NamedQueryCallback(name: Local<Name>, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    *named_query_counter.p() = (*named_query_counter.p()).wrapping_add(1);
    intercepted::kNo
}

pub unsafe fn NamedQueryCallback_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    NamedQueryCallback(rt::same_bytes(p0), p1)
}

pub unsafe fn TestInterceptorHasIC() {
    *named_query_counter.p() = 0;
    CheckInterceptorIC(
        None,
        Some(NamedQueryCallback_plain),
        c"var result = 0;for (var i = 0; i < 1000; i++) {  'x' in o;}".as_ptr(),
        __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(0),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1000, *named_query_counter.p());
    rt::check!(_cmp, V8_Fatal, c"1000 == named_query_counter");
}

pub static register_InterceptorHasIC: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorHasIC() {
    RegisterThreadedTest::ctor(register_InterceptorHasIC.p(), Some(TestInterceptorHasIC), c"InterceptorHasIC".as_ptr());
}

pub static register_test_InterceptorHasIC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorHasIC() {
    CcTest::ctor(
        register_test_InterceptorHasIC.p(),
        Some(TestInterceptorHasIC),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorHasIC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorHasIC.p());
}

pub unsafe fn TestInterceptorHasICQueryAbsent() {
    CheckInterceptorIC(
        None,
        Some(HasICQuery_Local_Name_64_plain),
        c"var result = 0;for (var i = 0; i < 1000; i++) {  if ('x' in o) ++result;}".as_ptr(),
        __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(0),
    );
}

pub static register_InterceptorHasICQueryAbsent: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorHasICQueryAbsent() {
    RegisterThreadedTest::ctor(
        register_InterceptorHasICQueryAbsent.p(),
        Some(TestInterceptorHasICQueryAbsent),
        c"InterceptorHasICQueryAbsent".as_ptr(),
    );
}

pub static register_test_InterceptorHasICQueryAbsent: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorHasICQueryAbsent() {
    CcTest::ctor(
        register_test_InterceptorHasICQueryAbsent.p(),
        Some(TestInterceptorHasICQueryAbsent),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorHasICQueryAbsent".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorHasICQueryAbsent.p());
}

pub unsafe fn TestInterceptorHasICQueryNone() {
    CheckInterceptorIC(
        None,
        Some(HasICQuery_Local_Name_0_plain),
        c"var result = 0;for (var i = 0; i < 1000; i++) {  if ('x' in o) ++result;}".as_ptr(),
        __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(1000),
    );
}

pub static register_InterceptorHasICQueryNone: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorHasICQueryNone() {
    RegisterThreadedTest::ctor(
        register_InterceptorHasICQueryNone.p(),
        Some(TestInterceptorHasICQueryNone),
        c"InterceptorHasICQueryNone".as_ptr(),
    );
}

pub static register_test_InterceptorHasICQueryNone: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorHasICQueryNone() {
    CcTest::ctor(
        register_test_InterceptorHasICQueryNone.p(),
        Some(TestInterceptorHasICQueryNone),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorHasICQueryNone".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorHasICQueryNone.p());
}

pub unsafe fn TestInterceptorHasICGetter() {
    CheckInterceptorIC(
        Some(InterceptorLoadICGetter_plain),
        None,
        c"var result = 0;for (var i = 0; i < 1000; i++) {  if ('x' in o) ++result;}".as_ptr(),
        __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(1000),
    );
}

pub static register_InterceptorHasICGetter: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorHasICGetter() {
    RegisterThreadedTest::ctor(
        register_InterceptorHasICGetter.p(),
        Some(TestInterceptorHasICGetter),
        c"InterceptorHasICGetter".as_ptr(),
    );
}

pub static register_test_InterceptorHasICGetter: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorHasICGetter() {
    CcTest::ctor(
        register_test_InterceptorHasICGetter.p(),
        Some(TestInterceptorHasICGetter),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorHasICGetter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorHasICGetter.p());
}

pub unsafe fn TestInterceptorHasICQueryGetter() {
    CheckInterceptorIC(
        Some(InterceptorLoadICGetter_plain),
        Some(HasICQuery_Local_Name_64_plain),
        c"var result = 0;for (var i = 0; i < 1000; i++) {  if ('x' in o) ++result;}".as_ptr(),
        __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(0),
    );
}

pub static register_InterceptorHasICQueryGetter: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorHasICQueryGetter() {
    RegisterThreadedTest::ctor(
        register_InterceptorHasICQueryGetter.p(),
        Some(TestInterceptorHasICQueryGetter),
        c"InterceptorHasICQueryGetter".as_ptr(),
    );
}

pub static register_test_InterceptorHasICQueryGetter: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorHasICQueryGetter() {
    CcTest::ctor(
        register_test_InterceptorHasICQueryGetter.p(),
        Some(TestInterceptorHasICQueryGetter),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorHasICQueryGetter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorHasICQueryGetter.p());
}

pub unsafe fn TestInterceptorHasICQueryToggle() {
    CheckInterceptorIC(
        Some(InterceptorLoadICGetter_plain),
        Some(HasICQueryToggle_Local_Name_plain),
        c"var result = 0;for (var i = 0; i < 1000; i++) {  if ('x' in o) ++result;}".as_ptr(),
        __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(500),
    );
}

pub static register_InterceptorHasICQueryToggle: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorHasICQueryToggle() {
    RegisterThreadedTest::ctor(
        register_InterceptorHasICQueryToggle.p(),
        Some(TestInterceptorHasICQueryToggle),
        c"InterceptorHasICQueryToggle".as_ptr(),
    );
}

pub static register_test_InterceptorHasICQueryToggle: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorHasICQueryToggle() {
    CcTest::ctor(
        register_test_InterceptorHasICQueryToggle.p(),
        Some(TestInterceptorHasICQueryToggle),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorHasICQueryToggle".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorHasICQueryToggle.p());
}

pub unsafe fn TestInterceptorStoreICWithSideEffectfulCallbacks1() {
    CheckInterceptorIC(Some(EmptyInterceptorGetter_plain), Some(HasICQuerySideEffect_Local_Name_0_plain), c"let r;let inside_side_effect = false;let interceptor_query_side_effect = function() {  if (!inside_side_effect) {    inside_side_effect = true;    r.x = 153;    inside_side_effect = false;  }};for (var i = 0; i < 20; i++) {  r = { __proto__: o };  r.x = i;}".as_ptr(), __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(19));
}

pub static register_InterceptorStoreICWithSideEffectfulCallbacks1: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_InterceptorStoreICWithSideEffectfulCallbacks1() {
    RegisterThreadedTest::ctor(
        register_InterceptorStoreICWithSideEffectfulCallbacks1.p(),
        Some(TestInterceptorStoreICWithSideEffectfulCallbacks1),
        c"InterceptorStoreICWithSideEffectfulCallbacks1".as_ptr(),
    );
}

pub static register_test_InterceptorStoreICWithSideEffectfulCallbacks1: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorStoreICWithSideEffectfulCallbacks1() {
    CcTest::ctor(
        register_test_InterceptorStoreICWithSideEffectfulCallbacks1.p(),
        Some(TestInterceptorStoreICWithSideEffectfulCallbacks1),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorStoreICWithSideEffectfulCallbacks1".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorStoreICWithSideEffectfulCallbacks1.p());
}

pub unsafe fn TestCrash_InterceptorStoreICWithSideEffectfulCallbacks1() {
    CheckInterceptorIC(Some(EmptyInterceptorGetter_plain), Some(HasICQuerySideEffect_Local_Name_64_plain), c"let r;let inside_side_effect = false;let interceptor_query_side_effect = function() {  if (!inside_side_effect) {    inside_side_effect = true;    r.x = 153;    inside_side_effect = false;  }};for (var i = 0; i < 20; i++) {  r = { __proto__: o };  r.x = i;}".as_ptr(), __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(19));
}

pub static register_test_Crash_InterceptorStoreICWithSideEffectfulCallbacks1: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_Crash_InterceptorStoreICWithSideEffectfulCallbacks1() {
    CcTest::ctor(
        register_test_Crash_InterceptorStoreICWithSideEffectfulCallbacks1.p(),
        Some(TestCrash_InterceptorStoreICWithSideEffectfulCallbacks1),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"Crash_InterceptorStoreICWithSideEffectfulCallbacks1".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_Crash_InterceptorStoreICWithSideEffectfulCallbacks1.p());
}

pub unsafe fn TestCrash_InterceptorStoreICWithSideEffectfulCallbacks2() {
    CheckInterceptorIC(Some(InterceptorLoadXICGetterWithSideEffects_plain), /* query callback is not provided */ None, c"let r;let inside_side_effect = false;let interceptor_getter_side_effect = function() {  if (!inside_side_effect) {    inside_side_effect = true;    r.y = 153;    inside_side_effect = false;  }};for (var i = 0; i < 20; i++) {  r = { __proto__: o };  r.y = i;}".as_ptr(), __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(19));
}

pub static register_test_Crash_InterceptorStoreICWithSideEffectfulCallbacks2: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_Crash_InterceptorStoreICWithSideEffectfulCallbacks2() {
    CcTest::ctor(
        register_test_Crash_InterceptorStoreICWithSideEffectfulCallbacks2.p(),
        Some(TestCrash_InterceptorStoreICWithSideEffectfulCallbacks2),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"Crash_InterceptorStoreICWithSideEffectfulCallbacks2".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_Crash_InterceptorStoreICWithSideEffectfulCallbacks2.p());
}

pub unsafe fn TestInterceptorDefineICWithSideEffectfulCallbacks() {
    // Accept the request.
    CheckInterceptorIC_fn(Some(EmptyInterceptorGetter_plain), Some(EmptyInterceptorSetter_plain), Some(EmptyInterceptorQuery_plain), Some(EmptyInterceptorDefinerWithSideEffect_plain), property_handler_flags::kNonMasking, c"let inside_side_effect = false;let interceptor_definer_side_effect = function() {  if (!inside_side_effect) {    inside_side_effect = true;    o.y = 153;    inside_side_effect = false;  }  return true;};class Base {  constructor(arg) {    return arg;  }}class ClassWithField extends Base {  y = (() => {    return 42;  })();  constructor(arg) {    super(arg);  }}new ClassWithField(o);o.y".as_ptr(), __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(153));
}

pub static register_InterceptorDefineICWithSideEffectfulCallbacks: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_InterceptorDefineICWithSideEffectfulCallbacks() {
    RegisterThreadedTest::ctor(
        register_InterceptorDefineICWithSideEffectfulCallbacks.p(),
        Some(TestInterceptorDefineICWithSideEffectfulCallbacks),
        c"InterceptorDefineICWithSideEffectfulCallbacks".as_ptr(),
    );
}

pub static register_test_InterceptorDefineICWithSideEffectfulCallbacks: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorDefineICWithSideEffectfulCallbacks() {
    CcTest::ctor(
        register_test_InterceptorDefineICWithSideEffectfulCallbacks.p(),
        Some(TestInterceptorDefineICWithSideEffectfulCallbacks),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorDefineICWithSideEffectfulCallbacks".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorDefineICWithSideEffectfulCallbacks.p());
}

pub unsafe fn TestCrash_InterceptorDefineICWithSideEffectfulCallbacks() {
    // Decline the request.
    CheckInterceptorIC_fn(Some(EmptyInterceptorGetter_plain), Some(EmptyInterceptorSetter_plain), Some(EmptyInterceptorQuery_plain), Some(EmptyInterceptorDefinerWithSideEffect_plain), property_handler_flags::kNonMasking, c"let inside_side_effect = false;let interceptor_definer_side_effect = function() {  if (!inside_side_effect) {    inside_side_effect = true;    o.y = 153;    inside_side_effect = false;  }  return null;};class Base {  constructor(arg) {    return arg;  }}class ClassWithField extends Base {  y = (() => {    return 42;  })();  constructor(arg) {    super(arg);  }}new ClassWithField(o);o.y".as_ptr(), __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(42));
}

pub static register_test_Crash_InterceptorDefineICWithSideEffectfulCallbacks: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_Crash_InterceptorDefineICWithSideEffectfulCallbacks() {
    CcTest::ctor(
        register_test_Crash_InterceptorDefineICWithSideEffectfulCallbacks.p(),
        Some(TestCrash_InterceptorDefineICWithSideEffectfulCallbacks),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"Crash_InterceptorDefineICWithSideEffectfulCallbacks".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_Crash_InterceptorDefineICWithSideEffectfulCallbacks.p());
}

pub unsafe fn InterceptorStoreICSetter(
    key: Local<Name>,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    let context = Isolate::GetCurrentContext(PropertyCallbackInfo::<Boolean>::GetIsolate::<
        { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
    >(info));
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<String_>::op_arrow(&v8_str(c"x".as_ptr())) as *const Value,
            context,
            Local::<Value>::new_T_373::<Name>(key)
        )),
        V8_Fatal,
        c"v8_str(\"x\")->Equals(context, key).FromJust()"
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        42,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const value), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"42 == value->Int32Value(context).FromJust()");
    intercepted::kYes
}

pub unsafe fn InterceptorStoreICSetter_plain(
    p0: usize,
    p1: usize,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    InterceptorStoreICSetter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

/// This test should hit the store IC for the interceptor case.
pub unsafe fn TestInterceptorStoreIC() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(InterceptorLoadICGetter_plain),
            Some(InterceptorStoreICSetter_plain),
            None,
            None,
            None,
            Local::<Data>::new_T_373::<String_>(v8_str(c"data".as_ptr())),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"o".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    CompileRun(c"for (var i = 0; i < 1000; i++) {  o.x = 42;}".as_ptr());
}

pub static register_InterceptorStoreIC: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorStoreIC() {
    RegisterThreadedTest::ctor(
        register_InterceptorStoreIC.p(),
        Some(TestInterceptorStoreIC),
        c"InterceptorStoreIC".as_ptr(),
    );
}

pub static register_test_InterceptorStoreIC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorStoreIC() {
    CcTest::ctor(
        register_test_InterceptorStoreIC.p(),
        Some(TestInterceptorStoreIC),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorStoreIC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorStoreIC.p());
}

pub unsafe fn TestInterceptorStoreICWithNoSetter() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(InterceptorLoadXICGetter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"o".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    let value = CompileRun(c"for (var i = 0; i < 1000; i++) {  o.y = 239;}42 + o.y".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        239 + 42,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&raw const value),
            LocalContext::local(context),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"239 + 42 == value->Int32Value(context.local()).FromJust()");
}

pub static register_InterceptorStoreICWithNoSetter: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorStoreICWithNoSetter() {
    RegisterThreadedTest::ctor(
        register_InterceptorStoreICWithNoSetter.p(),
        Some(TestInterceptorStoreICWithNoSetter),
        c"InterceptorStoreICWithNoSetter".as_ptr(),
    );
}

pub static register_test_InterceptorStoreICWithNoSetter: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorStoreICWithNoSetter() {
    CcTest::ctor(
        register_test_InterceptorStoreICWithNoSetter.p(),
        Some(TestInterceptorStoreICWithNoSetter),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorStoreICWithNoSetter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorStoreICWithNoSetter.p());
}

pub unsafe fn TestEmptyInterceptorDoesNotShadowReadOnlyProperty() {
    // Interceptor should not shadow readonly property 'x' on the prototype, and
    // attempt to store to 'x' must throw.
    CheckInterceptorIC(Some(EmptyInterceptorGetter_plain), Some(HasICQuery_Local_Name_64_plain), c"'use strict';let p = {};Object.defineProperty(p, 'x',                       {value: 153, writable: false});o.__proto__ = p;let result = 0;let r;for (var i = 0; i < 20; i++) {  r = { __proto__: o };  try {    r.x = i;  } catch (e) {    result++;  }}result".as_ptr(), __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(20));
}

pub static register_EmptyInterceptorDoesNotShadowReadOnlyProperty: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_EmptyInterceptorDoesNotShadowReadOnlyProperty() {
    RegisterThreadedTest::ctor(
        register_EmptyInterceptorDoesNotShadowReadOnlyProperty.p(),
        Some(TestEmptyInterceptorDoesNotShadowReadOnlyProperty),
        c"EmptyInterceptorDoesNotShadowReadOnlyProperty".as_ptr(),
    );
}

pub static register_test_EmptyInterceptorDoesNotShadowReadOnlyProperty: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_EmptyInterceptorDoesNotShadowReadOnlyProperty() {
    CcTest::ctor(
        register_test_EmptyInterceptorDoesNotShadowReadOnlyProperty.p(),
        Some(TestEmptyInterceptorDoesNotShadowReadOnlyProperty),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"EmptyInterceptorDoesNotShadowReadOnlyProperty".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_EmptyInterceptorDoesNotShadowReadOnlyProperty.p());
}

pub unsafe fn TestInterceptorShadowsReadOnlyProperty() {
    // Interceptor claims that it has a writable property 'x', so the existence
    // of the readonly property 'x' on the prototype should not cause exceptions.
    CheckInterceptorIC(Some(InterceptorLoadXICGetter_plain), /* query callback */ None, c"'use strict';let p = {};Object.defineProperty(p, 'x',                       {value: 153, writable: false});o.__proto__ = p;let result = 0;let r;for (var i = 0; i < 20; i++) {  r = { __proto__: o };  try {    r.x = i;    result++;  } catch (e) {}}result".as_ptr(), __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(20));
}

pub static register_InterceptorShadowsReadOnlyProperty: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorShadowsReadOnlyProperty() {
    RegisterThreadedTest::ctor(
        register_InterceptorShadowsReadOnlyProperty.p(),
        Some(TestInterceptorShadowsReadOnlyProperty),
        c"InterceptorShadowsReadOnlyProperty".as_ptr(),
    );
}

pub static register_test_InterceptorShadowsReadOnlyProperty: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorShadowsReadOnlyProperty() {
    CcTest::ctor(
        register_test_InterceptorShadowsReadOnlyProperty.p(),
        Some(TestInterceptorShadowsReadOnlyProperty),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorShadowsReadOnlyProperty".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorShadowsReadOnlyProperty.p());
}

pub unsafe fn TestEmptyInterceptorDoesNotShadowAccessors() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let parent = FunctionTemplate::New(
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
    let child = FunctionTemplate::New(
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
    FunctionTemplate::Inherit(Local::<FunctionTemplate>::op_arrow(&raw const child), parent);
    AddAccessor(
        isolate,
        parent,
        Local::<Name>::new_T_373::<String_>(v8_str(c"age".as_ptr())),
        Some(SimpleGetterCallback),
        Some(SimpleSetterCallback),
    );
    AddInterceptor(child, Some(EmptyInterceptorGetter_plain), Some(EmptyInterceptorSetter_plain));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"Child".as_ptr())),
        Local::<Value>::new_T_373::<Function>(MaybeLocal::<Function>::ToLocalChecked(
            &mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const child),
                LocalContext::local(env),
            ),
        )),
    ));
    CompileRun(c"var child = new Child;child.age = 10;".as_ptr());
    ExpectBoolean(c"child.hasOwnProperty('age')".as_ptr(), false);
    ExpectInt32(c"child.age".as_ptr(), 10);
    ExpectInt32(c"child.accessor_age".as_ptr(), 10);
}

pub static register_EmptyInterceptorDoesNotShadowAccessors: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_EmptyInterceptorDoesNotShadowAccessors() {
    RegisterThreadedTest::ctor(
        register_EmptyInterceptorDoesNotShadowAccessors.p(),
        Some(TestEmptyInterceptorDoesNotShadowAccessors),
        c"EmptyInterceptorDoesNotShadowAccessors".as_ptr(),
    );
}

pub static register_test_EmptyInterceptorDoesNotShadowAccessors: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_EmptyInterceptorDoesNotShadowAccessors() {
    CcTest::ctor(
        register_test_EmptyInterceptorDoesNotShadowAccessors.p(),
        Some(TestEmptyInterceptorDoesNotShadowAccessors),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"EmptyInterceptorDoesNotShadowAccessors".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_EmptyInterceptorDoesNotShadowAccessors.p());
}

pub unsafe fn TestEmptyInterceptorVsStoreGlobalICs() {
    // In sloppy mode storing to global must succeed.
    CheckInterceptorIC(Some(EmptyInterceptorGetter_plain), Some(HasICQuery_Local_Name_64_plain), c"globalThis.__proto__ = o;let result = 0;for (var i = 0; i < 20; i++) {  try {    x = i;    result++;  } catch (e) {}}result + x".as_ptr(), __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(20 + 19));
    // In strict mode storing to global must throw.
    CheckInterceptorIC(Some(EmptyInterceptorGetter_plain), Some(HasICQuery_Local_Name_64_plain), c"'use strict';globalThis.__proto__ = o;let result = 0;for (var i = 0; i < 20; i++) {  try {    x = i;  } catch (e) {    result++;  }}result + (typeof(x) === 'undefined' ? 100 : 0)".as_ptr(), __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(120));
}

pub static register_EmptyInterceptorVsStoreGlobalICs: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_EmptyInterceptorVsStoreGlobalICs() {
    RegisterThreadedTest::ctor(
        register_EmptyInterceptorVsStoreGlobalICs.p(),
        Some(TestEmptyInterceptorVsStoreGlobalICs),
        c"EmptyInterceptorVsStoreGlobalICs".as_ptr(),
    );
}

pub static register_test_EmptyInterceptorVsStoreGlobalICs: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_EmptyInterceptorVsStoreGlobalICs() {
    CcTest::ctor(
        register_test_EmptyInterceptorVsStoreGlobalICs.p(),
        Some(TestEmptyInterceptorVsStoreGlobalICs),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"EmptyInterceptorVsStoreGlobalICs".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_EmptyInterceptorVsStoreGlobalICs.p());
}

pub unsafe fn CheckGlobalInterceptorIC(
    getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> Intercepted>,
    setter: Option<unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> Intercepted>,
    query: Option<unsafe fn(usize, *const PropertyCallbackInfo<Integer>) -> Intercepted>,
    flags: PropertyHandlerFlags,
    source: *const i8,
    mut expected: __Cr_optional_15d95<i32>,
) {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ_global = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    // deleter
    // enumerator
    // definer
    // descriptor
    let config = NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
        getter,
        setter,
        query,
        None,
        None,
        None,
        None,
        Local::<Data>::new(),
        flags,
    );
    ObjectTemplate::SetHandler(Local::<ObjectTemplate>::op_arrow(&raw const templ_global), &raw const config);
    rt::local!(context, LocalContext);
    LocalContext::ctor(context, std::ptr::null_mut::<ExtensionConfiguration>(), templ_global, Local::<Value>::new());
    let _context = rt::guard(context);
    let global_proxy = Utils::OpenDirectHandle_Object_JSReceiver(Context::Global(LocalContext::op_arrow(context)));
    rt::check!(
        IsJSGlobalProxy_Tagged_HeapObject(global_proxy.internal_op_deref_const_6bcd5().base),
        V8_Fatal,
        c"IsJSGlobalProxy(*global_proxy)"
    );
    let global =
        DirectHandle::<JSGlobalObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<JSReceiver, Null>, JSGlobalObject>(
                Map::prototype(
                    HeapObject::map(
                        global_proxy.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                    )
                    .op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            CcTest::i_isolate(),
        );
    rt::check!(
        Map::has_named_interceptor(
            HeapObject::map(global.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow()
        ),
        V8_Fatal,
        c"global->map()->has_named_interceptor()"
    );
    let value = CompileRun(source);
    if expected.__Cr_to_bool_const_b2e93() {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut expected),
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const value),
                LocalContext::local(context),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"*expected == value->Int32Value(context.local()).FromJust()");
    } else {
        rt::check!(value.base.base.IsEmpty(), V8_Fatal, c"value.IsEmpty()");
    }
}

pub unsafe fn StoreGlobalICWithGlobalInterceptor(masking: bool) {
    let mut flags = property_handler_flags::kNone;
    if !masking {
        flags = property_handler_flags::kNonMasking;
    }
    // In sloppy mode storing to global must succeed.
    //
    //
    //
    //
    //
    CheckGlobalInterceptorIC(Some(GenericInterceptorGetter_plain), Some(GenericInterceptorSetter_plain), Some(GenericInterceptorQuery_plain), flags, c"\n        // Make interceptor behave like it has a read-only property \"$y\".\n        Object.defineProperty(globalThis, '_str_$y',\n                              {value: 153, writable: false});\n\n        let result = 0;\n\n        result += (typeof($x) === 'undefined' ? 0 : 10000);\n        result += ($y === 153                 ? 0 : 10000);\n\n        for (var i = 0; i < 20; i++) {\n          try {\n            $x = i;  // not intercepted, absent variable\n            result++;\n          } catch (e) {\n          }\n        }\n        for (var i = 0; i < 20; i++) {\n          try {\n            $y = i;  // intercepted, read only property\n            result++;\n          } catch (e) {\n          }\n        }\n\n        // Check contextual stores succeeded.\n        result += ($x === 19  ? 0 : 100);\n        result += ($y === 153 ? 0 : 1000);\n\n        result\n      ".as_ptr(), __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(40));
    // In strict mode storing to global must throw.
    //
    //
    //
    //
    CheckGlobalInterceptorIC(Some(GenericInterceptorGetter_plain), Some(GenericInterceptorSetter_plain), Some(GenericInterceptorQuery_plain), flags, c"\n        'use strict';\n\n        // Make interceptor behave like it has a read-only property \"$y\".\n        Object.defineProperty(globalThis, '_str_$y',\n                              {value: 153, writable: false});\n\n        let result = 0;\n\n        result += (typeof($x) === 'undefined' ? 0 : 10000);\n        result += ($y === 153                 ? 0 : 10000);\n\n        for (var i = 0; i < 20; i++) {\n          try {\n            $x = i;  // not intercepted, absent variable\n          } catch (e) {\n            result++;\n          }\n        }\n        for (var i = 0; i < 20; i++) {\n          try {\n            $y = i;  // intercepted, read only property\n          } catch (e) {\n            result++;\n          }\n        }\n\n        // Check contextual stores did not happen.\n        result += (typeof($x) === 'undefined' ? 0 : 100);\n        result += ($y === 153                 ? 0 : 1000);\n\n        result\n      ".as_ptr(), __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(40));
}

/// Checks correctness of global objects with interceptor vs contextual stores.
pub unsafe fn TestStoreGlobalICWithGlobalNonMaskingInterceptor() {
    let masking = false;
    StoreGlobalICWithGlobalInterceptor(masking);
}

pub static register_StoreGlobalICWithGlobalNonMaskingInterceptor: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_StoreGlobalICWithGlobalNonMaskingInterceptor() {
    RegisterThreadedTest::ctor(
        register_StoreGlobalICWithGlobalNonMaskingInterceptor.p(),
        Some(TestStoreGlobalICWithGlobalNonMaskingInterceptor),
        c"StoreGlobalICWithGlobalNonMaskingInterceptor".as_ptr(),
    );
}

pub static register_test_StoreGlobalICWithGlobalNonMaskingInterceptor: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_StoreGlobalICWithGlobalNonMaskingInterceptor() {
    CcTest::ctor(
        register_test_StoreGlobalICWithGlobalNonMaskingInterceptor.p(),
        Some(TestStoreGlobalICWithGlobalNonMaskingInterceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"StoreGlobalICWithGlobalNonMaskingInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_StoreGlobalICWithGlobalNonMaskingInterceptor.p());
}

pub unsafe fn TestStoreGlobalICWithGlobalMaskingInterceptor() {
    let masking = true;
    StoreGlobalICWithGlobalInterceptor(masking);
}

pub static register_StoreGlobalICWithGlobalMaskingInterceptor: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_StoreGlobalICWithGlobalMaskingInterceptor() {
    RegisterThreadedTest::ctor(
        register_StoreGlobalICWithGlobalMaskingInterceptor.p(),
        Some(TestStoreGlobalICWithGlobalMaskingInterceptor),
        c"StoreGlobalICWithGlobalMaskingInterceptor".as_ptr(),
    );
}

pub static register_test_StoreGlobalICWithGlobalMaskingInterceptor: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_StoreGlobalICWithGlobalMaskingInterceptor() {
    CcTest::ctor(
        register_test_StoreGlobalICWithGlobalMaskingInterceptor.p(),
        Some(TestStoreGlobalICWithGlobalMaskingInterceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"StoreGlobalICWithGlobalMaskingInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_StoreGlobalICWithGlobalMaskingInterceptor.p());
}

pub unsafe fn TestLegacyInterceptorDoesNotSeeSymbols() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let parent = FunctionTemplate::New(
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
    let child = FunctionTemplate::New(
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
    let age = Symbol::New(isolate, v8_str(c"age".as_ptr()));
    FunctionTemplate::Inherit(Local::<FunctionTemplate>::op_arrow(&raw const child), parent);
    AddAccessor(
        isolate,
        parent,
        Local::<Name>::new_T_373::<Symbol>(age),
        Some(SymbolGetterCallback),
        Some(SymbolSetterCallback),
    );
    AddStringOnlyInterceptor(child, Some(InterceptorGetter_plain), Some(InterceptorSetter_plain));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"Child".as_ptr())),
        Local::<Value>::new_T_373::<Function>(MaybeLocal::<Function>::ToLocalChecked(
            &mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const child),
                LocalContext::local(env),
            ),
        )),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"age".as_ptr())),
        Local::<Value>::new_T_373::<Symbol>(age),
    ));
    CompileRun(c"var child = new Child;child[age] = 10;".as_ptr());
    ExpectInt32(c"child[age]".as_ptr(), 10);
    ExpectBoolean(c"child.hasOwnProperty('age')".as_ptr(), false);
    ExpectBoolean(c"child.hasOwnProperty('accessor_age')".as_ptr(), true);
}

pub static register_LegacyInterceptorDoesNotSeeSymbols: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_LegacyInterceptorDoesNotSeeSymbols() {
    RegisterThreadedTest::ctor(
        register_LegacyInterceptorDoesNotSeeSymbols.p(),
        Some(TestLegacyInterceptorDoesNotSeeSymbols),
        c"LegacyInterceptorDoesNotSeeSymbols".as_ptr(),
    );
}

pub static register_test_LegacyInterceptorDoesNotSeeSymbols: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_LegacyInterceptorDoesNotSeeSymbols() {
    CcTest::ctor(
        register_test_LegacyInterceptorDoesNotSeeSymbols.p(),
        Some(TestLegacyInterceptorDoesNotSeeSymbols),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"LegacyInterceptorDoesNotSeeSymbols".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_LegacyInterceptorDoesNotSeeSymbols.p());
}

pub unsafe fn TestGenericInterceptorDoesSeeSymbols() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let parent = FunctionTemplate::New(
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
    let child = FunctionTemplate::New(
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
    let age = Symbol::New(isolate, v8_str(c"age".as_ptr()));
    let anon = Symbol::New(isolate, Local::<String_>::new());
    FunctionTemplate::Inherit(Local::<FunctionTemplate>::op_arrow(&raw const child), parent);
    AddAccessor(
        isolate,
        parent,
        Local::<Name>::new_T_373::<Symbol>(age),
        Some(SymbolGetterCallback),
        Some(SymbolSetterCallback),
    );
    AddInterceptor(child, Some(GenericInterceptorGetter_plain), Some(GenericInterceptorSetter_plain));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"Child".as_ptr())),
        Local::<Value>::new_T_373::<Function>(MaybeLocal::<Function>::ToLocalChecked(
            &mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const child),
                LocalContext::local(env),
            ),
        )),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"age".as_ptr())),
        Local::<Value>::new_T_373::<Symbol>(age),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"anon".as_ptr())),
        Local::<Value>::new_T_373::<Symbol>(anon),
    ));
    CompileRun(c"var child = new Child;child[age] = 10;".as_ptr());
    ExpectInt32(c"child[age]".as_ptr(), 10);
    ExpectInt32(c"child._sym_age".as_ptr(), 10);
    // Check that it also sees strings.
    CompileRun(c"child.$foo = 47".as_ptr());
    ExpectInt32(c"child.$foo".as_ptr(), 47);
    ExpectInt32(c"child._str_$foo".as_ptr(), 47);
    // Check that the interceptor can punt (in this case, on anonymous symbols).
    CompileRun(c"child[anon] = 31337".as_ptr());
    ExpectInt32(c"child[anon]".as_ptr(), 31337);
}

pub static register_GenericInterceptorDoesSeeSymbols: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_GenericInterceptorDoesSeeSymbols() {
    RegisterThreadedTest::ctor(
        register_GenericInterceptorDoesSeeSymbols.p(),
        Some(TestGenericInterceptorDoesSeeSymbols),
        c"GenericInterceptorDoesSeeSymbols".as_ptr(),
    );
}

pub static register_test_GenericInterceptorDoesSeeSymbols: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_GenericInterceptorDoesSeeSymbols() {
    CcTest::ctor(
        register_test_GenericInterceptorDoesSeeSymbols.p(),
        Some(TestGenericInterceptorDoesSeeSymbols),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"GenericInterceptorDoesSeeSymbols".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_GenericInterceptorDoesSeeSymbols.p());
}

pub unsafe fn TestNamedPropertyHandlerGetter() {
    *echo_named_call_count.p() = 0;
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
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::new(
            Some(EchoNamedProperty_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new_T_373::<String_>(v8_str(c"data".as_ptr())),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
            Local::<Function>::op_arrow(&MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, *echo_named_call_count.p());
    rt::check!(_cmp, V8_Fatal, c"0 == echo_named_call_count");
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&v8_compile(c"obj.x".as_ptr())),
        LocalContext::local(env),
    ));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, *echo_named_call_count.p());
    rt::check!(_cmp, V8_Fatal, c"1 == echo_named_call_count");
    let code: *const i8 = c"var str = 'oddle'; obj[str] + obj.poddle;".as_ptr();
    let str_ = CompileRun(code);
    rt::local!(value, String__Utf8Value);
    String__Utf8Value::ctor(value, isolate, str_);
    let _value = rt::guard(value);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(String__Utf8Value::op_deref(value), c"oddlepoddle".as_ptr()));
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(*value, \"oddlepoddle\")");
    // Check default behavior
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        10,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&v8_compile(c"obj.flob = 10;".as_ptr())),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"10 == v8_compile(\"obj.flob = 10;\") ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()");
    rt::check!(
        Value::BooleanValue(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&v8_compile(c"'myProperty' in obj".as_ptr())),
                LocalContext::local(env)
            ))),
            isolate
        ),
        V8_Fatal,
        c"v8_compile(\"'myProperty' in obj\") ->Run(env.local()) .ToLocalChecked() ->BooleanValue(isolate)"
    );
    rt::check!(
        Value::BooleanValue(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&v8_compile(c"delete obj.myProperty".as_ptr())),
                LocalContext::local(env)
            ))),
            isolate
        ),
        V8_Fatal,
        c"v8_compile(\"delete obj.myProperty\") ->Run(env.local()) .ToLocalChecked() ->BooleanValue(isolate)"
    );
}

pub static register_NamedPropertyHandlerGetter: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_NamedPropertyHandlerGetter() {
    RegisterThreadedTest::ctor(
        register_NamedPropertyHandlerGetter.p(),
        Some(TestNamedPropertyHandlerGetter),
        c"NamedPropertyHandlerGetter".as_ptr(),
    );
}

pub static register_test_NamedPropertyHandlerGetter: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NamedPropertyHandlerGetter() {
    CcTest::ctor(
        register_test_NamedPropertyHandlerGetter.p(),
        Some(TestNamedPropertyHandlerGetter),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"NamedPropertyHandlerGetter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_NamedPropertyHandlerGetter.p());
}

pub unsafe fn NotInterceptingPropertyDefineCallback(
    name: Local<Name>,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    intercepted::kNo
}

pub unsafe fn NotInterceptingPropertyDefineCallback_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    NotInterceptingPropertyDefineCallback(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn InterceptingPropertyDefineCallback(
    name: Local<Name>,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    intercepted::kYes
}

pub unsafe fn InterceptingPropertyDefineCallback_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    InterceptingPropertyDefineCallback(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn CheckDescriptorInDefineCallback(
    name: Local<Name>,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    rt::check!(!PropertyDescriptor::has_writable(desc), V8_Fatal, c"!desc.has_writable()");
    rt::check!(!PropertyDescriptor::has_value(desc), V8_Fatal, c"!desc.has_value()");
    rt::check!(!PropertyDescriptor::has_enumerable(desc), V8_Fatal, c"!desc.has_enumerable()");
    rt::check!(PropertyDescriptor::has_configurable(desc), V8_Fatal, c"desc.has_configurable()");
    rt::check!(!PropertyDescriptor::configurable(desc), V8_Fatal, c"!desc.configurable()");
    rt::check!(PropertyDescriptor::has_get(desc), V8_Fatal, c"desc.has_get()");
    rt::check!(
        Value::IsFunction(Local::<Value>::op_arrow(&PropertyDescriptor::get(desc))),
        V8_Fatal,
        c"desc.get()->IsFunction()"
    );
    rt::check!(PropertyDescriptor::has_set(desc), V8_Fatal, c"desc.has_set()");
    rt::check!(
        Value::IsUndefined(Local::<Value>::op_arrow(&PropertyDescriptor::set(desc))),
        V8_Fatal,
        c"desc.set()->IsUndefined()"
    );
    intercepted::kYes
}

pub unsafe fn CheckDescriptorInDefineCallback_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    CheckDescriptorInDefineCallback(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn TestPropertyDefinerCallback() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    // Intercept defineProperty()
    let templ = FunctionTemplate::New(
        CcTest::isolate(),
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
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandlerFla(
            None,
            None,
            None,
            None,
            None,
            Some(NotInterceptingPropertyDefineCallback_plain),
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
            Local::<Function>::op_arrow(&MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    let code: *const i8 = c"obj.x = 17; Object.defineProperty(obj, 'x', {value: 42});obj.x;".as_ptr();
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        42,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&v8_compile(code)),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        )),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"42 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
    // Intercept defineProperty() for correct accessor descriptor
    let templ = FunctionTemplate::New(
        CcTest::isolate(),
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
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandlerFla(
            None,
            None,
            None,
            None,
            None,
            Some(CheckDescriptorInDefineCallback_plain),
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
            Local::<Function>::op_arrow(&MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    let code: *const i8 = c"obj.x = 17; Object.defineProperty(obj, 'x', {get: function(){ return 42; }, set: undefined,configurable: 0});obj.x;".as_ptr();
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        17,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&v8_compile(code)),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        )),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"17 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
    // Do not intercept defineProperty()
    let templ2 = FunctionTemplate::New(
        CcTest::isolate(),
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
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const templ2,
        ))),
        &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandlerFla(
            None,
            None,
            None,
            None,
            None,
            Some(InterceptingPropertyDefineCallback_plain),
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
            Local::<Function>::op_arrow(&MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const templ2),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    let code: *const i8 = c"obj.x = 17; Object.defineProperty(obj, 'x', {value: 42});obj.x;".as_ptr();
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        17,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&v8_compile(code)),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        )),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"17 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
}

pub static register_PropertyDefinerCallback: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_PropertyDefinerCallback() {
    RegisterThreadedTest::ctor(
        register_PropertyDefinerCallback.p(),
        Some(TestPropertyDefinerCallback),
        c"PropertyDefinerCallback".as_ptr(),
    );
}

pub static register_test_PropertyDefinerCallback: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_PropertyDefinerCallback() {
    CcTest::ctor(
        register_test_PropertyDefinerCallback.p(),
        Some(TestPropertyDefinerCallback),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"PropertyDefinerCallback".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_PropertyDefinerCallback.p());
}

pub unsafe fn NotInterceptingPropertyDefineCallbackIndexed(
    index: u32,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    intercepted::kNo
}

pub unsafe fn InterceptingPropertyDefineCallbackIndexed(
    index: u32,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    intercepted::kYes
}

pub unsafe fn CheckDescriptorInDefineCallbackIndexed(
    index: u32,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    rt::check!(!PropertyDescriptor::has_writable(desc), V8_Fatal, c"!desc.has_writable()");
    rt::check!(!PropertyDescriptor::has_value(desc), V8_Fatal, c"!desc.has_value()");
    rt::check!(PropertyDescriptor::has_enumerable(desc), V8_Fatal, c"desc.has_enumerable()");
    rt::check!(PropertyDescriptor::enumerable(desc), V8_Fatal, c"desc.enumerable()");
    rt::check!(!PropertyDescriptor::has_configurable(desc), V8_Fatal, c"!desc.has_configurable()");
    rt::check!(PropertyDescriptor::has_get(desc), V8_Fatal, c"desc.has_get()");
    rt::check!(
        Value::IsFunction(Local::<Value>::op_arrow(&PropertyDescriptor::get(desc))),
        V8_Fatal,
        c"desc.get()->IsFunction()"
    );
    rt::check!(PropertyDescriptor::has_set(desc), V8_Fatal, c"desc.has_set()");
    rt::check!(
        Value::IsUndefined(Local::<Value>::op_arrow(&PropertyDescriptor::set(desc))),
        V8_Fatal,
        c"desc.set()->IsUndefined()"
    );
    intercepted::kYes
}

pub unsafe fn TestPropertyDefinerCallbackIndexed() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    // Intercept defineProperty()
    let templ = FunctionTemplate::New(
        CcTest::isolate(),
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
    ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const templ,
        ))),
        &IndexedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandlerFla(
            None,
            None,
            None,
            None,
            None,
            Some(NotInterceptingPropertyDefineCallbackIndexed),
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
            Local::<Function>::op_arrow(&MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    let code: *const i8 = c"obj[2] = 17; Object.defineProperty(obj, 2, {value: 42});obj[2];".as_ptr();
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        42,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&v8_compile(code)),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        )),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"42 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
    // Intercept defineProperty() for correct accessor descriptor
    let templ = FunctionTemplate::New(
        CcTest::isolate(),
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
    ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const templ,
        ))),
        &IndexedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandlerFla(
            None,
            None,
            None,
            None,
            None,
            Some(CheckDescriptorInDefineCallbackIndexed),
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
            Local::<Function>::op_arrow(&MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    let code: *const i8 = c"obj[2] = 17; Object.defineProperty(obj, 2, {get: function(){ return 42; }, set: undefined,enumerable: true});obj[2];".as_ptr();
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        17,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&v8_compile(code)),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        )),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"17 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
    // Do not intercept defineProperty()
    let templ2 = FunctionTemplate::New(
        CcTest::isolate(),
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
    ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const templ2,
        ))),
        &IndexedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandlerFla(
            None,
            None,
            None,
            None,
            None,
            Some(InterceptingPropertyDefineCallbackIndexed),
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
            Local::<Function>::op_arrow(&MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const templ2),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    let code: *const i8 = c"obj[2] = 17; Object.defineProperty(obj, 2, {value: 42});obj[2];".as_ptr();
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        17,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&v8_compile(code)),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        )),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"17 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
}

pub static register_PropertyDefinerCallbackIndexed: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_PropertyDefinerCallbackIndexed() {
    RegisterThreadedTest::ctor(
        register_PropertyDefinerCallbackIndexed.p(),
        Some(TestPropertyDefinerCallbackIndexed),
        c"PropertyDefinerCallbackIndexed".as_ptr(),
    );
}

pub static register_test_PropertyDefinerCallbackIndexed: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_PropertyDefinerCallbackIndexed() {
    CcTest::ctor(
        register_test_PropertyDefinerCallbackIndexed.p(),
        Some(TestPropertyDefinerCallbackIndexed),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"PropertyDefinerCallbackIndexed".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_PropertyDefinerCallbackIndexed.p());
}

/// Test that freeze() is intercepted.
pub unsafe fn TestPropertyDefinerCallbackForFreeze() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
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
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandlerFla(
            None,
            None,
            None,
            None,
            None,
            Some(InterceptingPropertyDefineCallback_plain),
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
            Local::<Function>::op_arrow(&MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    let code: *const i8 = c"obj.x = 17; Object.freeze(obj.x); Object.isFrozen(obj.x);".as_ptr();
    rt::check!(
        Value::BooleanValue(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&v8_compile(code)),
                LocalContext::local(env)
            ))),
            isolate
        ),
        V8_Fatal,
        c"v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->BooleanValue(isolate)"
    );
}

pub static register_PropertyDefinerCallbackForFreeze: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_PropertyDefinerCallbackForFreeze() {
    RegisterThreadedTest::ctor(
        register_PropertyDefinerCallbackForFreeze.p(),
        Some(TestPropertyDefinerCallbackForFreeze),
        c"PropertyDefinerCallbackForFreeze".as_ptr(),
    );
}

pub static register_test_PropertyDefinerCallbackForFreeze: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_PropertyDefinerCallbackForFreeze() {
    CcTest::ctor(
        register_test_PropertyDefinerCallbackForFreeze.p(),
        Some(TestPropertyDefinerCallbackForFreeze),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"PropertyDefinerCallbackForFreeze".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_PropertyDefinerCallbackForFreeze.p());
}

// Check that the descriptor passed to the callback is enumerable.

pub unsafe fn CheckEnumerablePropertyDefineCallback(
    name: Local<Name>,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    rt::check!(PropertyDescriptor::has_value(desc), V8_Fatal, c"desc.has_value()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        42,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&PropertyDescriptor::value(desc)),
            Isolate::GetCurrentContext(PropertyCallbackInfo::<Boolean>::GetIsolate::<
                { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
            >(info)),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"42 == desc.value() ->Int32Value(info.GetIsolate()->GetCurrentContext()) .FromJust()");
    rt::check!(PropertyDescriptor::has_enumerable(desc), V8_Fatal, c"desc.has_enumerable()");
    rt::check!(PropertyDescriptor::enumerable(desc), V8_Fatal, c"desc.enumerable()");
    rt::check!(!PropertyDescriptor::has_writable(desc), V8_Fatal, c"!desc.has_writable()");
    intercepted::kYes
}

pub unsafe fn CheckEnumerablePropertyDefineCallback_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    CheckEnumerablePropertyDefineCallback(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn TestPropertyDefinerCallbackEnumerable() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let templ = FunctionTemplate::New(
        CcTest::isolate(),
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
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandlerFla(
            None,
            None,
            None,
            None,
            None,
            Some(CheckEnumerablePropertyDefineCallback_plain),
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
            Local::<Function>::op_arrow(&MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    let code: *const i8 = c"obj.x = 17; Object.defineProperty(obj, 'x', {value: 42, enumerable: true});obj.x;".as_ptr();
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        17,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&v8_compile(code)),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        )),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"17 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
}

pub static register_PropertyDefinerCallbackEnumerable: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_PropertyDefinerCallbackEnumerable() {
    RegisterThreadedTest::ctor(
        register_PropertyDefinerCallbackEnumerable.p(),
        Some(TestPropertyDefinerCallbackEnumerable),
        c"PropertyDefinerCallbackEnumerable".as_ptr(),
    );
}

pub static register_test_PropertyDefinerCallbackEnumerable: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_PropertyDefinerCallbackEnumerable() {
    CcTest::ctor(
        register_test_PropertyDefinerCallbackEnumerable.p(),
        Some(TestPropertyDefinerCallbackEnumerable),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"PropertyDefinerCallbackEnumerable".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_PropertyDefinerCallbackEnumerable.p());
}

// Check that the descriptor passed to the callback is configurable.

pub unsafe fn CheckConfigurablePropertyDefineCallback(
    name: Local<Name>,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    rt::check!(PropertyDescriptor::has_value(desc), V8_Fatal, c"desc.has_value()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        42,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&PropertyDescriptor::value(desc)),
            Isolate::GetCurrentContext(PropertyCallbackInfo::<Boolean>::GetIsolate::<
                { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
            >(info)),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"42 == desc.value() ->Int32Value(info.GetIsolate()->GetCurrentContext()) .FromJust()");
    rt::check!(PropertyDescriptor::has_configurable(desc), V8_Fatal, c"desc.has_configurable()");
    rt::check!(PropertyDescriptor::configurable(desc), V8_Fatal, c"desc.configurable()");
    intercepted::kYes
}

pub unsafe fn CheckConfigurablePropertyDefineCallback_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    CheckConfigurablePropertyDefineCallback(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn TestPropertyDefinerCallbackConfigurable() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let templ = FunctionTemplate::New(
        CcTest::isolate(),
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
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandlerFla(
            None,
            None,
            None,
            None,
            None,
            Some(CheckConfigurablePropertyDefineCallback_plain),
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
            Local::<Function>::op_arrow(&MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    let code: *const i8 =
        c"obj.x = 17; Object.defineProperty(obj, 'x', {value: 42, configurable: true});obj.x;".as_ptr();
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        17,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&v8_compile(code)),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        )),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"17 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
}

pub static register_PropertyDefinerCallbackConfigurable: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_PropertyDefinerCallbackConfigurable() {
    RegisterThreadedTest::ctor(
        register_PropertyDefinerCallbackConfigurable.p(),
        Some(TestPropertyDefinerCallbackConfigurable),
        c"PropertyDefinerCallbackConfigurable".as_ptr(),
    );
}

pub static register_test_PropertyDefinerCallbackConfigurable: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_PropertyDefinerCallbackConfigurable() {
    CcTest::ctor(
        register_test_PropertyDefinerCallbackConfigurable.p(),
        Some(TestPropertyDefinerCallbackConfigurable),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"PropertyDefinerCallbackConfigurable".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_PropertyDefinerCallbackConfigurable.p());
}

// Check that the descriptor passed to the callback is writable.

pub unsafe fn CheckWritablePropertyDefineCallback(
    name: Local<Name>,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    rt::check!(PropertyDescriptor::has_writable(desc), V8_Fatal, c"desc.has_writable()");
    rt::check!(PropertyDescriptor::writable(desc), V8_Fatal, c"desc.writable()");
    intercepted::kYes
}

pub unsafe fn CheckWritablePropertyDefineCallback_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    CheckWritablePropertyDefineCallback(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn TestPropertyDefinerCallbackWritable() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let templ = FunctionTemplate::New(
        CcTest::isolate(),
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
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandlerFla(
            None,
            None,
            None,
            None,
            None,
            Some(CheckWritablePropertyDefineCallback_plain),
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
            Local::<Function>::op_arrow(&MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    let code: *const i8 = c"obj.x = 17; Object.defineProperty(obj, 'x', {value: 42, writable: true});obj.x;".as_ptr();
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        17,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&v8_compile(code)),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        )),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"17 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
}

pub static register_PropertyDefinerCallbackWritable: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_PropertyDefinerCallbackWritable() {
    RegisterThreadedTest::ctor(
        register_PropertyDefinerCallbackWritable.p(),
        Some(TestPropertyDefinerCallbackWritable),
        c"PropertyDefinerCallbackWritable".as_ptr(),
    );
}

pub static register_test_PropertyDefinerCallbackWritable: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_PropertyDefinerCallbackWritable() {
    CcTest::ctor(
        register_test_PropertyDefinerCallbackWritable.p(),
        Some(TestPropertyDefinerCallbackWritable),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"PropertyDefinerCallbackWritable".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_PropertyDefinerCallbackWritable.p());
}

// Check that the descriptor passed to the callback has a getter.

pub unsafe fn CheckGetterPropertyDefineCallback(
    name: Local<Name>,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    rt::check!(PropertyDescriptor::has_get(desc), V8_Fatal, c"desc.has_get()");
    rt::check!(!PropertyDescriptor::has_set(desc), V8_Fatal, c"!desc.has_set()");
    intercepted::kYes
}

pub unsafe fn CheckGetterPropertyDefineCallback_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    CheckGetterPropertyDefineCallback(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn TestPropertyDefinerCallbackWithGetter() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let templ = FunctionTemplate::New(
        CcTest::isolate(),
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
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandlerFla(
            None,
            None,
            None,
            None,
            None,
            Some(CheckGetterPropertyDefineCallback_plain),
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
            Local::<Function>::op_arrow(&MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    let code: *const i8 = c"obj.x = 17;Object.defineProperty(obj, 'x', {get: function() {return 42;}});obj.x;".as_ptr();
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        17,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&v8_compile(code)),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        )),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"17 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
}

pub static register_PropertyDefinerCallbackWithGetter: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_PropertyDefinerCallbackWithGetter() {
    RegisterThreadedTest::ctor(
        register_PropertyDefinerCallbackWithGetter.p(),
        Some(TestPropertyDefinerCallbackWithGetter),
        c"PropertyDefinerCallbackWithGetter".as_ptr(),
    );
}

pub static register_test_PropertyDefinerCallbackWithGetter: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_PropertyDefinerCallbackWithGetter() {
    CcTest::ctor(
        register_test_PropertyDefinerCallbackWithGetter.p(),
        Some(TestPropertyDefinerCallbackWithGetter),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"PropertyDefinerCallbackWithGetter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_PropertyDefinerCallbackWithGetter.p());
}

// Check that the descriptor passed to the callback has a setter.

pub unsafe fn CheckSetterPropertyDefineCallback(
    name: Local<Name>,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    rt::check!(PropertyDescriptor::has_set(desc), V8_Fatal, c"desc.has_set()");
    rt::check!(!PropertyDescriptor::has_get(desc), V8_Fatal, c"!desc.has_get()");
    intercepted::kYes
}

pub unsafe fn CheckSetterPropertyDefineCallback_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    CheckSetterPropertyDefineCallback(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn TestPropertyDefinerCallbackWithSetter() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let templ = FunctionTemplate::New(
        CcTest::isolate(),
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
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandlerFla(
            None,
            None,
            None,
            None,
            None,
            Some(CheckSetterPropertyDefineCallback_plain),
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
            Local::<Function>::op_arrow(&MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    let code: *const i8 = c"Object.defineProperty(obj, 'x', {set: function() {return 42;}});obj.x = 17;".as_ptr();
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        17,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&v8_compile(code)),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        )),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"17 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
}

pub static register_PropertyDefinerCallbackWithSetter: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_PropertyDefinerCallbackWithSetter() {
    RegisterThreadedTest::ctor(
        register_PropertyDefinerCallbackWithSetter.p(),
        Some(TestPropertyDefinerCallbackWithSetter),
        c"PropertyDefinerCallbackWithSetter".as_ptr(),
    );
}

pub static register_test_PropertyDefinerCallbackWithSetter: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_PropertyDefinerCallbackWithSetter() {
    CcTest::ctor(
        register_test_PropertyDefinerCallbackWithSetter.p(),
        Some(TestPropertyDefinerCallbackWithSetter),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"PropertyDefinerCallbackWithSetter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_PropertyDefinerCallbackWithSetter.p());
}

pub static definer_calls: rt::Global<vector_string> = rt::Global::zeroed();

pub unsafe fn start_definer_calls() {
    rt::at_exit!(definer_calls.p());
}

pub unsafe fn LogDefinerCallsAndContinueCallback(
    name: Local<Name>,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    rt::local!(utf8, String__Utf8Value);
    String__Utf8Value::ctor(
        utf8,
        PropertyCallbackInfo::<Boolean>::GetIsolate::<
            { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
        >(info),
        Local::<Value>::new_T_373::<Name>(name),
    );
    let _utf8 = rt::guard(utf8);
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), String__Utf8Value::op_deref(utf8), rt::zeroed!(allocator<i8>));
        vector_string::__Cr_push_back_string_ref_206d1(definer_calls.p(), t_1.live());
    }
    intercepted::kNo
}

pub unsafe fn LogDefinerCallsAndContinueCallback_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    LogDefinerCallsAndContinueCallback(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn LogDefinerCallsAndStopCallback(
    name: Local<Name>,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    rt::local!(utf8, String__Utf8Value);
    String__Utf8Value::ctor(
        utf8,
        PropertyCallbackInfo::<Boolean>::GetIsolate::<
            { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
        >(info),
        Local::<Value>::new_T_373::<Name>(name),
    );
    let _utf8 = rt::guard(utf8);
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), String__Utf8Value::op_deref(utf8), rt::zeroed!(allocator<i8>));
        vector_string::__Cr_push_back_string_ref_206d1(definer_calls.p(), t_1.live());
    }
    intercepted::kYes
}

pub unsafe fn LogDefinerCallsAndStopCallback_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    LogDefinerCallsAndStopCallback(rt::same_bytes(p0), p1, p2)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefineNamedOwnICInterceptorConfig {
    pub code: basic_string<i8>,
    pub intercepted_defines: vector_string,
}

impl rt::Destroy for DefineNamedOwnICInterceptorConfig {
    #[inline(always)]
    unsafe fn destroy(this: *mut DefineNamedOwnICInterceptorConfig) { DefineNamedOwnICInterceptorConfig::dtor(this) }
}

impl DefineNamedOwnICInterceptorConfig {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).code, &raw const (*p1).code);
        vector_string::__Cr_ctor_vector_string_ref_80f08(
            &raw mut (*this).intercepted_defines,
            &raw const (*p1).intercepted_defines,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_string::__Cr_dtor_617c0(&raw mut (*this).intercepted_defines);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).code);
    }
}

pub static configs: rt::Global<vector_4d61> = rt::Global::zeroed();

pub unsafe fn start_configs() {
    {
        rt::temp!(t_3, [basic_string<i8>; 3]);
        rt::temp!(t_6, [basic_string<i8>; 3]);
        rt::temp!(t_9, [basic_string<i8>; 3]);
        rt::temp!(t_12, [basic_string<i8>; 3]);
        rt::temp!(t_1, [DefineNamedOwnICInterceptorConfig; 4]);
        let a_2 = t_1.p() as *mut DefineNamedOwnICInterceptorConfig;
        <basic_string<i8>>::ctor_0(&raw mut (*a_2).code, c"\n          class ClassWithNormalField extends Base {\n            field = (() => {\n              Object.defineProperty(\n                this,\n                'normalField',\n                { writable: true, configurable: true, value: 'initial'}\n              );\n              return 1;\n            })();\n            normalField = 'written';\n            constructor(arg) {\n              super(arg);\n            }\n          }\n          new ClassWithNormalField(obj);\n          stop ? (obj.field === undefined && obj.normalField === undefined)\n            : (obj.field === 1 && obj.normalField === 'written')".as_ptr(), rt::zeroed!(allocator<i8>));
        let a_4 = t_3.p() as *mut basic_string<i8>;
        <basic_string<i8>>::ctor_0(a_4, c"normalField".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::ctor_0(a_4.add(1), c"field".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::ctor_0(a_4.add(2), c"normalField".as_ptr(), rt::zeroed!(allocator<i8>));
        vector_string::__Cr_ctor_initializer_list_string_a6bf0(
            &raw mut (*a_2).intercepted_defines,
            /* intercepted defines */
            initializer_list::<basic_string<i8>> { __begin_: t_3.live() as *const basic_string<i8>, __size_: 3 },
        );
        let v_5 = a_2.add(1);
        <basic_string<i8>>::ctor_0(&raw mut (*v_5).code, c"\n            let setterCalled = false;\n            class ClassWithSetterField extends Base {\n              field = (() => {\n                Object.defineProperty(\n                  this,\n                  'setterField',\n                  { configurable: true, set(val) { setterCalled = true; } }\n                );\n                return 1;\n              })();\n              setterField = 'written';\n              constructor(arg) {\n                super(arg);\n              }\n            }\n            new ClassWithSetterField(obj);\n            !setterCalled &&\n              (stop ? (obj.field === undefined && obj.setterField === undefined)\n                : (obj.field === 1 && obj.setterField === 'written'))".as_ptr(), rt::zeroed!(allocator<i8>));
        let a_7 = t_6.p() as *mut basic_string<i8>;
        <basic_string<i8>>::ctor_0(a_7, c"setterField".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::ctor_0(a_7.add(1), c"field".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::ctor_0(a_7.add(2), c"setterField".as_ptr(), rt::zeroed!(allocator<i8>));
        vector_string::__Cr_ctor_initializer_list_string_a6bf0(
            &raw mut (*v_5).intercepted_defines,
            /* intercepted defines */
            initializer_list::<basic_string<i8>> { __begin_: t_6.live() as *const basic_string<i8>, __size_: 3 },
        );
        let v_8 = a_2.add(2);
        <basic_string<i8>>::ctor_0(&raw mut (*v_8).code, c"\n          class ClassWithReadOnlyField extends Base {\n            field = (() => {\n              Object.defineProperty(\n                this,\n                'readOnlyField',\n                { writable: false, configurable: true, value: 'initial'}\n              );\n              return 1;\n            })();\n            readOnlyField = 'written';\n            constructor(arg) {\n              super(arg);\n            }\n          }\n          new ClassWithReadOnlyField(obj);\n          stop ? (obj.field === undefined && obj.readOnlyField === undefined)\n            : (obj.field === 1 && obj.readOnlyField === 'written')".as_ptr(), rt::zeroed!(allocator<i8>));
        let a_10 = t_9.p() as *mut basic_string<i8>;
        <basic_string<i8>>::ctor_0(a_10, c"readOnlyField".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::ctor_0(a_10.add(1), c"field".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::ctor_0(a_10.add(2), c"readOnlyField".as_ptr(), rt::zeroed!(allocator<i8>));
        vector_string::__Cr_ctor_initializer_list_string_a6bf0(
            &raw mut (*v_8).intercepted_defines,
            /* intercepted defines */
            initializer_list::<basic_string<i8>> { __begin_: t_9.live() as *const basic_string<i8>, __size_: 3 },
        );
        let v_11 = a_2.add(3);
        <basic_string<i8>>::ctor_0(&raw mut (*v_11).code, c"\n          class ClassWithNonConfigurableField extends Base {\n            field = (() => {\n              Object.defineProperty(\n                this,\n                'nonConfigurableField',\n                { writable: false, configurable: false, value: 'initial'}\n              );\n              return 1;\n            })();\n            nonConfigurableField = 'configured';\n            constructor(arg) {\n              super(arg);\n            }\n          }\n          let nonConfigurableThrown = false;\n          try { new ClassWithNonConfigurableField(obj); }\n          catch { nonConfigurableThrown = true; }\n          stop ? (!nonConfigurableThrown && obj.field === undefined\n                  && obj.nonConfigurableField === undefined)\n              : (nonConfigurableThrown && obj.field === 1\n                && obj.nonConfigurableField === 'initial')".as_ptr(), rt::zeroed!(allocator<i8>));
        let a_13 = t_12.p() as *mut basic_string<i8>;
        <basic_string<i8>>::ctor_0(a_13, c"nonConfigurableField".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::ctor_0(a_13.add(1), c"field".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::ctor_0(a_13.add(2), c"nonConfigurableField".as_ptr(), rt::zeroed!(allocator<i8>));
        vector_string::__Cr_ctor_initializer_list_string_a6bf0(
            &raw mut (*v_11).intercepted_defines,
            initializer_list::<basic_string<i8>> { __begin_: t_12.live() as *const basic_string<i8>, __size_: 3 },
        );
        vector_4d61::ctor_initializer_list_e826(
            configs.p(),
            initializer_list::<DefineNamedOwnICInterceptorConfig> {
                __begin_: t_1.live() as *const DefineNamedOwnICInterceptorConfig,
                __size_: 4,
            },
        );
    }
    rt::at_exit!(configs.p());
}

pub unsafe fn CheckPropertyDefinerCallbackInDefineNamedOwnIC(context: Local<Context>, stop: bool) {
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&v8_compile(
            c"\n    class Base {\n      constructor(arg) {\n        return arg;\n      }\n    }".as_ptr(),
        )),
        context,
    ));
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&v8_compile(if stop {
            c"var stop = true;".as_ptr()
        } else {
            c"var stop = false;".as_ptr()
        })),
        context,
    ));
    for config in rt::each(vector_4d61::begin(configs.p()).__i_, vector_4d61::end(configs.p()).__i_) {
        rt::printf(
            c"stop = %s, running...\n%s\n".as_ptr(),
            rt::va!(
                if stop { c"true".as_ptr() } else { c"false".as_ptr() },
                <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*config).code)
            ),
        );
        vector_string::__Cr_clear_1091c(definer_calls.p());
        // Create the object with interceptors.
        let templ = FunctionTemplate::New(
            CcTest::isolate(),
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
        ObjectTemplate::SetHandler(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
            )),
            &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
                None,
                None,
                None,
                None,
                None,
                if stop {
                    Some(LogDefinerCallsAndStopCallback_plain)
                } else {
                    Some(LogDefinerCallsAndContinueCallback_plain)
                },
                None,
                Local::<Data>::new(),
                property_handler_flags::kNone,
            ),
        );
        let obj = MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
            Local::<Function>::op_arrow(&MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
                context,
            ))),
            context,
        ));
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const context))),
            context,
            Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
            Local::<Value>::new_T_373::<Object>(obj),
        ));
        rt::check!(
            Value::IsTrue(Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&v8_compile(<basic_string<i8>>::__Cr_c_str_const_e0295(
                    &raw const (*config).code
                ))),
                context
            )))),
            V8_Fatal,
            c"v8_compile(config.code.c_str()) ->Run(context) .ToLocalChecked() ->IsTrue()"
        );
        let mut i: usize = 0;
        while i < vector_string::size(definer_calls.p()) {
            rt::printf(
                c"define %s\n".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(vector_string::op_index(definer_calls.p(), i))),
            );
            i = i.wrapping_add(1);
        }
        let _cmp = CmpEQImpl_usize_usize(
            vector_string::size(&raw const (*config).intercepted_defines),
            vector_string::size(definer_calls.p()),
        );
        rt::check!(_cmp, V8_Fatal, c"config.intercepted_defines.size() == definer_calls.size()");
        for i in 0..vector_string::size(&raw const (*config).intercepted_defines) {
            let _cmp = CmpEQImpl_string_ref_string_ref(
                vector_string::op_index(&raw mut (*config).intercepted_defines, i),
                vector_string::op_index(definer_calls.p(), i),
            );
            rt::check!(_cmp, V8_Fatal, c"config.intercepted_defines[i] == definer_calls[i]");
        }
    }
}

pub unsafe fn TestPropertyDefinerCallbackInDefineNamedOwnIC() {
    {
        rt::local!(env, LocalContext);
        LocalContext::ctor(
            env,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new(),
        );
        let _env = rt::guard(env);
        let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
        CheckPropertyDefinerCallbackInDefineNamedOwnIC(LocalContext::local(env), true);
    }
    {
        rt::local!(env, LocalContext);
        LocalContext::ctor(
            env,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new(),
        );
        let _env_2 = rt::guard(env);
        let _scope_2 = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
        CheckPropertyDefinerCallbackInDefineNamedOwnIC(LocalContext::local(env), false);
    }
    {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).lazy_feedback_allocation, false);
        FlagList::EnforceFlagImplications();
        rt::local!(env, LocalContext);
        LocalContext::ctor(
            env,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new(),
        );
        let _env_3 = rt::guard(env);
        let _scope_3 = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
        CheckPropertyDefinerCallbackInDefineNamedOwnIC(LocalContext::local(env), true);
    }
    {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).lazy_feedback_allocation, false);
        FlagList::EnforceFlagImplications();
        rt::local!(env, LocalContext);
        LocalContext::ctor(
            env,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new(),
        );
        let _env_4 = rt::guard(env);
        let _scope_4 = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
        CheckPropertyDefinerCallbackInDefineNamedOwnIC(LocalContext::local(env), false);
    }
}

pub static register_PropertyDefinerCallbackInDefineNamedOwnIC: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_PropertyDefinerCallbackInDefineNamedOwnIC() {
    RegisterThreadedTest::ctor(
        register_PropertyDefinerCallbackInDefineNamedOwnIC.p(),
        Some(TestPropertyDefinerCallbackInDefineNamedOwnIC),
        c"PropertyDefinerCallbackInDefineNamedOwnIC".as_ptr(),
    );
}

pub static register_test_PropertyDefinerCallbackInDefineNamedOwnIC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_PropertyDefinerCallbackInDefineNamedOwnIC() {
    CcTest::ctor(
        register_test_PropertyDefinerCallbackInDefineNamedOwnIC.p(),
        Some(TestPropertyDefinerCallbackInDefineNamedOwnIC),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"PropertyDefinerCallbackInDefineNamedOwnIC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_PropertyDefinerCallbackInDefineNamedOwnIC.p());
}

pub static descriptor_callback_count: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn CheckDescriptorInDefineNamedOwnICCallback(
    name: Local<Name>,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    *descriptor_callback_count.p() = (*descriptor_callback_count.p()).wrapping_add(1);
    rt::check!(PropertyDescriptor::has_value(desc), V8_Fatal, c"desc.has_value()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        42,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&PropertyDescriptor::value(desc)),
            Isolate::GetCurrentContext(PropertyCallbackInfo::<Boolean>::GetIsolate::<
                { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
            >(info)),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"42 == desc.value() ->Int32Value(info.GetIsolate()->GetCurrentContext()) .FromJust()");
    rt::check!(PropertyDescriptor::has_writable(desc), V8_Fatal, c"desc.has_writable()");
    rt::check!(PropertyDescriptor::writable(desc), V8_Fatal, c"desc.writable()");
    rt::check!(PropertyDescriptor::has_enumerable(desc), V8_Fatal, c"desc.has_enumerable()");
    rt::check!(PropertyDescriptor::enumerable(desc), V8_Fatal, c"desc.enumerable()");
    rt::check!(PropertyDescriptor::has_configurable(desc), V8_Fatal, c"desc.has_configurable()");
    rt::check!(PropertyDescriptor::configurable(desc), V8_Fatal, c"desc.configurable()");
    intercepted::kYes
}

pub unsafe fn CheckDescriptorInDefineNamedOwnICCallback_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    CheckDescriptorInDefineNamedOwnICCallback(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn TestPropertyDefinerCallbackDescriptorInDefineNamedOwnIC() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let templ = FunctionTemplate::New(
        CcTest::isolate(),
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
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandlerFla(
            None,
            None,
            None,
            None,
            None,
            Some(CheckDescriptorInDefineNamedOwnICCallback_plain),
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    let obj = MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
        Local::<Function>::op_arrow(&MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local::<FunctionTemplate>::op_arrow(&raw const templ),
            LocalContext::local(env),
        ))),
        LocalContext::local(env),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(obj),
    ));
    *descriptor_callback_count.p() = 0;
    CompileRun(c"\n    class Base {\n      constructor(arg) {\n        return arg;\n      }\n    }\n    class Derived extends Base {\n      field = 42;\n    }\n    new Derived(obj);\n  ".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, *descriptor_callback_count.p());
    rt::check!(_cmp, V8_Fatal, c"1 == descriptor_callback_count");
}

pub static register_PropertyDefinerCallbackDescriptorInDefineNamedOwnIC: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_PropertyDefinerCallbackDescriptorInDefineNamedOwnIC() {
    RegisterThreadedTest::ctor(
        register_PropertyDefinerCallbackDescriptorInDefineNamedOwnIC.p(),
        Some(TestPropertyDefinerCallbackDescriptorInDefineNamedOwnIC),
        c"PropertyDefinerCallbackDescriptorInDefineNamedOwnIC".as_ptr(),
    );
}

pub static register_test_PropertyDefinerCallbackDescriptorInDefineNamedOwnIC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_PropertyDefinerCallbackDescriptorInDefineNamedOwnIC() {
    CcTest::ctor(
        register_test_PropertyDefinerCallbackDescriptorInDefineNamedOwnIC.p(),
        Some(TestPropertyDefinerCallbackDescriptorInDefineNamedOwnIC),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"PropertyDefinerCallbackDescriptorInDefineNamedOwnIC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_PropertyDefinerCallbackDescriptorInDefineNamedOwnIC.p());
}

pub unsafe fn EmptyPropertyDescriptorCallback(
    name: Local<Name>,
    info: *const PropertyCallbackInfo<Value>,
) -> Intercepted {
    intercepted::kNo
}

pub unsafe fn EmptyPropertyDescriptorCallback_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    EmptyPropertyDescriptorCallback(rt::same_bytes(p0), p1)
}

pub unsafe fn InterceptingPropertyDescriptorCallback(
    name: Local<Name>,
    info: *const PropertyCallbackInfo<Value>,
) -> Intercepted {
    // Intercept the operation and return some descriptor.
    let code: *const i8 = c"var desc = {value: 42};desc;".as_ptr();
    let descriptor = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&v8_compile(code)),
        Isolate::GetCurrentContext(PropertyCallbackInfo::<Value>::GetIsolate::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info)),
    ));
    ReturnValue::<Value>::Set_T::<Value>(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        descriptor,
    );
    intercepted::kYes
}

pub unsafe fn InterceptingPropertyDescriptorCallback_plain(
    p0: usize,
    p1: *const PropertyCallbackInfo<Value>,
) -> Intercepted {
    InterceptingPropertyDescriptorCallback(rt::same_bytes(p0), p1)
}

pub unsafe fn TestPropertyDescriptorCallback() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    // Normal behavior of getOwnPropertyDescriptor() with empty callback.
    let templ = FunctionTemplate::New(
        CcTest::isolate(),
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
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandlerFla(
            None,
            None,
            Some(EmptyPropertyDescriptorCallback_plain),
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
            Local::<Function>::op_arrow(&MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    let code: *const i8 = c"obj.x = 17; var desc = Object.getOwnPropertyDescriptor(obj, 'x');desc.value;".as_ptr();
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        17,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&v8_compile(code)),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        )),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"17 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
    // Intercept getOwnPropertyDescriptor().
    let templ = FunctionTemplate::New(
        CcTest::isolate(),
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
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandlerFla(
            None,
            None,
            Some(InterceptingPropertyDescriptorCallback_plain),
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
            Local::<Function>::op_arrow(&MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    let code: *const i8 = c"obj.x = 17; var desc = Object.getOwnPropertyDescriptor(obj, 'x');desc.value;".as_ptr();
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        42,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&v8_compile(code)),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        )),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"42 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
}

pub static register_PropertyDescriptorCallback: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_PropertyDescriptorCallback() {
    RegisterThreadedTest::ctor(
        register_PropertyDescriptorCallback.p(),
        Some(TestPropertyDescriptorCallback),
        c"PropertyDescriptorCallback".as_ptr(),
    );
}

pub static register_test_PropertyDescriptorCallback: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_PropertyDescriptorCallback() {
    CcTest::ctor(
        register_test_PropertyDescriptorCallback.p(),
        Some(TestPropertyDescriptorCallback),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"PropertyDescriptorCallback".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_PropertyDescriptorCallback.p());
}

pub static echo_indexed_call_count: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn EchoIndexedProperty(index: u32, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    ApiTestFuzzer::Fuzz();
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<Number>::op_arrow(&v8_num(637.0)) as *const Value,
            Isolate::GetCurrentContext(PropertyCallbackInfo::<Value>::GetIsolate::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            >(info)),
            PropertyCallbackInfo::<Value>::DataV2::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kCallbackInfoIndex },
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            >(info)
            .v8_As_const_432_fa655::<Value>()
        )),
        V8_Fatal,
        c"v8_num(637) ->Equals(info.GetIsolate()->GetCurrentContext(), info.DataV2().As<v8::Value>()) .FromJust()"
    );
    *echo_indexed_call_count.p() = (*echo_indexed_call_count.p()).wrapping_add(1);
    ReturnValue::<Value>::Set_T::<Number>(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        v8_num(index as f64),
    );
    intercepted::kYes
}

pub unsafe fn TestIndexedPropertyHandlerGetter() {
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
    ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const templ,
        ))),
        &IndexedPropertyHandlerConfiguration::new(
            Some(EchoIndexedProperty),
            None,
            None,
            None,
            None,
            Local::<Data>::new_T_373::<Number>(v8_num(637.0)),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
            Local::<Function>::op_arrow(&MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    let script = v8_compile(c"obj[900]".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        900,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&raw const script),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        )),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"900 == script->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
}

pub static register_IndexedPropertyHandlerGetter: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_IndexedPropertyHandlerGetter() {
    RegisterThreadedTest::ctor(
        register_IndexedPropertyHandlerGetter.p(),
        Some(TestIndexedPropertyHandlerGetter),
        c"IndexedPropertyHandlerGetter".as_ptr(),
    );
}

pub static register_test_IndexedPropertyHandlerGetter: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IndexedPropertyHandlerGetter() {
    CcTest::ctor(
        register_test_IndexedPropertyHandlerGetter.p(),
        Some(TestIndexedPropertyHandlerGetter),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"IndexedPropertyHandlerGetter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_IndexedPropertyHandlerGetter.p());
}

pub unsafe fn TestPropertyHandlerInPrototype() {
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
    // Originally, the interceptor callbacks used to check receiver value passed
    // to the callbacks, but this functionality was removed, so now the test just
    // triggers interceptor callbacks which don't handle the requests.
    ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const templ,
        ))),
        &IndexedPropertyHandlerConfiguration::new(
            Some(DummyIndexedPropertyGetter),
            Some(DummyIndexedPropertySetter_plain),
            Some(DummyIndexedPropertyQuery),
            Some(DummyIndexedPropertyDeleter),
            Some(DummyIndexedPropertyEnumerator),
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::new(
            Some(DummyNamedPropertyGetter_plain),
            Some(DummyNamedPropertySetter_plain),
            Some(DummyNamedPropertyQuery_plain),
            Some(DummyNamedPropertyDeleter_plain),
            Some(DummyNamedPropertyEnumerator),
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    let bottom = MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
        Local::<Function>::op_arrow(&MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local::<FunctionTemplate>::op_arrow(&raw const templ),
            LocalContext::local(env),
        ))),
        LocalContext::local(env),
    ));
    let top = MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
        Local::<Function>::op_arrow(&MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local::<FunctionTemplate>::op_arrow(&raw const templ),
            LocalContext::local(env),
        ))),
        LocalContext::local(env),
    ));
    let middle = MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
        Local::<Function>::op_arrow(&MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local::<FunctionTemplate>::op_arrow(&raw const templ),
            LocalContext::local(env),
        ))),
        LocalContext::local(env),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::SetPrototype(
        Local::<Object>::op_arrow(&raw const bottom),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<Object>(middle),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::SetPrototype(
        Local::<Object>::op_arrow(&raw const middle),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<Object>(top),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(bottom),
    ));
    // Indexed and named get.
    CompileRun(c"obj[0]".as_ptr());
    CompileRun(c"obj.x".as_ptr());
    // Indexed and named set.
    CompileRun(c"obj[1] = 42".as_ptr());
    CompileRun(c"obj.y = 42".as_ptr());
    // Indexed and named query.
    CompileRun(c"0 in obj".as_ptr());
    CompileRun(c"'x' in obj".as_ptr());
    // Indexed and named deleter.
    CompileRun(c"delete obj[0]".as_ptr());
    CompileRun(c"delete obj.x".as_ptr());
    // Enumerators.
    CompileRun(c"for (var p in obj) ;".as_ptr());
}

pub static register_PropertyHandlerInPrototype: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_PropertyHandlerInPrototype() {
    RegisterThreadedTest::ctor(
        register_PropertyHandlerInPrototype.p(),
        Some(TestPropertyHandlerInPrototype),
        c"PropertyHandlerInPrototype".as_ptr(),
    );
}

pub static register_test_PropertyHandlerInPrototype: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_PropertyHandlerInPrototype() {
    CcTest::ctor(
        register_test_PropertyHandlerInPrototype.p(),
        Some(TestPropertyHandlerInPrototype),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"PropertyHandlerInPrototype".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_PropertyHandlerInPrototype.p());
}

pub unsafe fn TestPropertyHandlerInPrototypeWithDefine() {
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
    // Originally, the interceptor callbacks used to check receiver value passed
    // to the callbacks, but this functionality was removed, so now the test just
    // triggers interceptor callbacks which don't handle the requests.
    ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const templ,
        ))),
        &IndexedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandlerFla(
            Some(DummyIndexedPropertyGetter),
            Some(DummyIndexedPropertySetter_plain),
            Some(DummyIndexedPropertyDescriptor),
            Some(DummyIndexedPropertyDeleter),
            Some(DummyIndexedPropertyEnumerator),
            Some(DummyIndexedPropertyDefiner),
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandlerFla(
            Some(DummyNamedPropertyGetter_plain),
            Some(DummyNamedPropertySetter_plain),
            Some(DummyNamedPropertyDescriptor_plain),
            Some(DummyNamedPropertyDeleter_plain),
            Some(DummyNamedPropertyEnumerator),
            Some(DummyNamedPropertyDefiner_plain),
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    let bottom = MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
        Local::<Function>::op_arrow(&MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local::<FunctionTemplate>::op_arrow(&raw const templ),
            LocalContext::local(env),
        ))),
        LocalContext::local(env),
    ));
    let top = MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
        Local::<Function>::op_arrow(&MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local::<FunctionTemplate>::op_arrow(&raw const templ),
            LocalContext::local(env),
        ))),
        LocalContext::local(env),
    ));
    let middle = MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
        Local::<Function>::op_arrow(&MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local::<FunctionTemplate>::op_arrow(&raw const templ),
            LocalContext::local(env),
        ))),
        LocalContext::local(env),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::SetPrototype(
        Local::<Object>::op_arrow(&raw const bottom),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<Object>(middle),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::SetPrototype(
        Local::<Object>::op_arrow(&raw const middle),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<Object>(top),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(bottom),
    ));
    // Indexed and named get.
    CompileRun(c"obj[0]".as_ptr());
    CompileRun(c"obj.x".as_ptr());
    // Indexed and named set.
    CompileRun(c"obj[1] = 42".as_ptr());
    CompileRun(c"obj.y = 42".as_ptr());
    // Indexed and named deleter.
    CompileRun(c"delete obj[0]".as_ptr());
    CompileRun(c"delete obj.x".as_ptr());
    // Enumerators.
    CompileRun(c"for (var p in obj) ;".as_ptr());
    // Indexed and named definer.
    CompileRun(c"Object.defineProperty(obj, 2, {});".as_ptr());
    CompileRun(c"Object.defineProperty(obj, 'z', {});".as_ptr());
    // Indexed and named propertyDescriptor.
    CompileRun(c"Object.getOwnPropertyDescriptor(obj, 2);".as_ptr());
    CompileRun(c"Object.getOwnPropertyDescriptor(obj, 'z');".as_ptr());
}

pub static register_test_PropertyHandlerInPrototypeWithDefine: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_PropertyHandlerInPrototypeWithDefine() {
    CcTest::ctor(
        register_test_PropertyHandlerInPrototypeWithDefine.p(),
        Some(TestPropertyHandlerInPrototypeWithDefine),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"PropertyHandlerInPrototypeWithDefine".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_PropertyHandlerInPrototypeWithDefine.p());
}

pub static is_bootstrapping: rt::Global<bool> = rt::Global::new(false);

pub unsafe fn PrePropertyHandlerGet(key: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    if !*is_bootstrapping.p()
        && Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<String_>::op_arrow(&v8_str(c"pre".as_ptr())) as *const Value,
            Isolate::GetCurrentContext(PropertyCallbackInfo::<Value>::GetIsolate::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            >(info)),
            Local::<Value>::new_T_373::<Name>(key),
        ))
    {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::Fuzz();
        ReturnValue::<Value>::Set_T::<String_>(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            v8_str(c"PrePropertyHandler: pre".as_ptr()),
        );
        return intercepted::kYes;
    }
    intercepted::kNo
}

pub unsafe fn PrePropertyHandlerGet_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    PrePropertyHandlerGet(rt::same_bytes(p0), p1)
}

pub unsafe fn PrePropertyHandlerQuery(key: Local<Name>, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    if !*is_bootstrapping.p()
        && Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<String_>::op_arrow(&v8_str(c"pre".as_ptr())) as *const Value,
            Isolate::GetCurrentContext(PropertyCallbackInfo::<Integer>::GetIsolate::<
                { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
            >(info)),
            Local::<Value>::new_T_373::<Name>(key),
        ))
    {
        ReturnValue::<Integer>::Set_i32(
            &mut PropertyCallbackInfo::<Integer>::GetReturnValue::<
                { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kReturnValueIndex },
            >(info),
            None_ as i32,
        );
        return intercepted::kYes;
    }
    intercepted::kNo
}

pub unsafe fn PrePropertyHandlerQuery_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    PrePropertyHandlerQuery(rt::same_bytes(p0), p1)
}

pub unsafe fn TestPrePropertyHandler() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let desc = FunctionTemplate::New(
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
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const desc,
        ))),
        &NamedPropertyHandlerConfiguration::new(
            Some(PrePropertyHandlerGet_plain),
            None,
            Some(PrePropertyHandlerQuery_plain),
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    *is_bootstrapping.p() = true;
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const desc)),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    *is_bootstrapping.p() = false;
    CompileRun(c"var pre = 'Object: pre'; var on = 'Object: on';".as_ptr());
    let result_pre = CompileRun(c"pre".as_ptr());
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<String_>::op_arrow(&v8_str(c"PrePropertyHandler: pre".as_ptr())) as *const Value,
            LocalContext::local(env),
            result_pre
        )),
        V8_Fatal,
        c"v8_str(\"PrePropertyHandler: pre\") ->Equals(env.local(), result_pre) .FromJust()"
    );
    let result_on = CompileRun(c"on".as_ptr());
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<String_>::op_arrow(&v8_str(c"Object: on".as_ptr())) as *const Value,
            LocalContext::local(env),
            result_on
        )),
        V8_Fatal,
        c"v8_str(\"Object: on\")->Equals(env.local(), result_on).FromJust()"
    );
    let result_post = CompileRun(c"post".as_ptr());
    rt::check!(result_post.base.base.IsEmpty(), V8_Fatal, c"result_post.IsEmpty()");
}

pub static register_PrePropertyHandler: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_PrePropertyHandler() {
    RegisterThreadedTest::ctor(
        register_PrePropertyHandler.p(),
        Some(TestPrePropertyHandler),
        c"PrePropertyHandler".as_ptr(),
    );
}

pub static register_test_PrePropertyHandler: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_PrePropertyHandler() {
    CcTest::ctor(
        register_test_PrePropertyHandler.p(),
        Some(TestPrePropertyHandler),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"PrePropertyHandler".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_PrePropertyHandler.p());
}

pub unsafe fn TestEmptyInterceptorBreakTransitions() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let templ = FunctionTemplate::New(
        CcTest::isolate(),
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
    AddInterceptor(templ, Some(EmptyInterceptorGetter_plain), Some(EmptyInterceptorSetter_plain));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"Constructor".as_ptr())),
        Local::<Value>::new_T_373::<Function>(MaybeLocal::<Function>::ToLocalChecked(
            &mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
                LocalContext::local(env),
            ),
        )),
    ));
    // Ensure a and x share the descriptor array.
    CompileRun(c"var o1 = new Constructor;o1.a = 1;Object.defineProperty(o1, 'x', {value: 10});".as_ptr());
    CompileRun(c"var o2 = new Constructor;o2.a = 1;Object.defineProperty(o2, 'x', {value: 10});".as_ptr());
}

pub static register_EmptyInterceptorBreakTransitions: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_EmptyInterceptorBreakTransitions() {
    RegisterThreadedTest::ctor(
        register_EmptyInterceptorBreakTransitions.p(),
        Some(TestEmptyInterceptorBreakTransitions),
        c"EmptyInterceptorBreakTransitions".as_ptr(),
    );
}

pub static register_test_EmptyInterceptorBreakTransitions: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_EmptyInterceptorBreakTransitions() {
    CcTest::ctor(
        register_test_EmptyInterceptorBreakTransitions.p(),
        Some(TestEmptyInterceptorBreakTransitions),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"EmptyInterceptorBreakTransitions".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_EmptyInterceptorBreakTransitions.p());
}

pub unsafe fn TestEmptyInterceptorDoesNotShadowJSAccessors() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let parent = FunctionTemplate::New(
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
    let child = FunctionTemplate::New(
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
    FunctionTemplate::Inherit(Local::<FunctionTemplate>::op_arrow(&raw const child), parent);
    AddInterceptor(child, Some(EmptyInterceptorGetter_plain), Some(EmptyInterceptorSetter_plain));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"Child".as_ptr())),
        Local::<Value>::new_T_373::<Function>(MaybeLocal::<Function>::ToLocalChecked(
            &mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const child),
                LocalContext::local(env),
            ),
        )),
    ));
    CompileRun(c"var child = new Child;var parent = child.__proto__;Object.defineProperty(parent, 'age',   {get: function(){ return this.accessor_age; },    set: function(v){ this.accessor_age = v; },    enumerable: true, configurable: true});child.age = 10;".as_ptr());
    ExpectBoolean(c"child.hasOwnProperty('age')".as_ptr(), false);
    ExpectInt32(c"child.age".as_ptr(), 10);
    ExpectInt32(c"child.accessor_age".as_ptr(), 10);
}

pub static register_EmptyInterceptorDoesNotShadowJSAccessors: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_EmptyInterceptorDoesNotShadowJSAccessors() {
    RegisterThreadedTest::ctor(
        register_EmptyInterceptorDoesNotShadowJSAccessors.p(),
        Some(TestEmptyInterceptorDoesNotShadowJSAccessors),
        c"EmptyInterceptorDoesNotShadowJSAccessors".as_ptr(),
    );
}

pub static register_test_EmptyInterceptorDoesNotShadowJSAccessors: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_EmptyInterceptorDoesNotShadowJSAccessors() {
    CcTest::ctor(
        register_test_EmptyInterceptorDoesNotShadowJSAccessors.p(),
        Some(TestEmptyInterceptorDoesNotShadowJSAccessors),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"EmptyInterceptorDoesNotShadowJSAccessors".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_EmptyInterceptorDoesNotShadowJSAccessors.p());
}

pub unsafe fn TestEmptyInterceptorDoesNotShadowApiAccessors() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let parent = FunctionTemplate::New(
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
    let returns_42 = FunctionTemplate::New(
        isolate,
        Some(Returns42),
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
    Template::SetAccessorProperty(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const parent,
        ))) as *mut Template,
        Local::<Name>::new_T_373::<String_>(v8_str(c"age".as_ptr())),
        returns_42,
        Local::<FunctionTemplate>::new(),
        None_,
    );
    let child = FunctionTemplate::New(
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
    FunctionTemplate::Inherit(Local::<FunctionTemplate>::op_arrow(&raw const child), parent);
    AddInterceptor(child, Some(EmptyInterceptorGetter_plain), Some(EmptyInterceptorSetter_plain));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"Child".as_ptr())),
        Local::<Value>::new_T_373::<Function>(MaybeLocal::<Function>::ToLocalChecked(
            &mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const child),
                LocalContext::local(env),
            ),
        )),
    ));
    CompileRun(c"var child = new Child;var parent = child.__proto__;".as_ptr());
    ExpectBoolean(c"child.hasOwnProperty('age')".as_ptr(), false);
    ExpectInt32(c"child.age".as_ptr(), 42);
    // Check interceptor followup.
    ExpectInt32(c"var result;for (var i = 0; i < 4; ++i) {  result = child.age;}result".as_ptr(), 42);
}

pub static register_EmptyInterceptorDoesNotShadowApiAccessors: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_EmptyInterceptorDoesNotShadowApiAccessors() {
    RegisterThreadedTest::ctor(
        register_EmptyInterceptorDoesNotShadowApiAccessors.p(),
        Some(TestEmptyInterceptorDoesNotShadowApiAccessors),
        c"EmptyInterceptorDoesNotShadowApiAccessors".as_ptr(),
    );
}

pub static register_test_EmptyInterceptorDoesNotShadowApiAccessors: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_EmptyInterceptorDoesNotShadowApiAccessors() {
    CcTest::ctor(
        register_test_EmptyInterceptorDoesNotShadowApiAccessors.p(),
        Some(TestEmptyInterceptorDoesNotShadowApiAccessors),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"EmptyInterceptorDoesNotShadowApiAccessors".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_EmptyInterceptorDoesNotShadowApiAccessors.p());
}

pub unsafe fn TestEmptyInterceptorDoesNotAffectJSProperties() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let parent = FunctionTemplate::New(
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
    let child = FunctionTemplate::New(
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
    FunctionTemplate::Inherit(Local::<FunctionTemplate>::op_arrow(&raw const child), parent);
    AddInterceptor(child, Some(EmptyInterceptorGetter_plain), Some(EmptyInterceptorSetter_plain));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"Child".as_ptr())),
        Local::<Value>::new_T_373::<Function>(MaybeLocal::<Function>::ToLocalChecked(
            &mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const child),
                LocalContext::local(env),
            ),
        )),
    ));
    CompileRun(c"var child = new Child;var parent = child.__proto__;parent.name = 'Alice';".as_ptr());
    ExpectBoolean(c"child.hasOwnProperty('name')".as_ptr(), false);
    ExpectString(c"child.name".as_ptr(), c"Alice".as_ptr());
    CompileRun(c"child.name = 'Bob';".as_ptr());
    ExpectString(c"child.name".as_ptr(), c"Bob".as_ptr());
    ExpectBoolean(c"child.hasOwnProperty('name')".as_ptr(), true);
    ExpectString(c"parent.name".as_ptr(), c"Alice".as_ptr());
}

pub static register_EmptyInterceptorDoesNotAffectJSProperties: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_EmptyInterceptorDoesNotAffectJSProperties() {
    RegisterThreadedTest::ctor(
        register_EmptyInterceptorDoesNotAffectJSProperties.p(),
        Some(TestEmptyInterceptorDoesNotAffectJSProperties),
        c"EmptyInterceptorDoesNotAffectJSProperties".as_ptr(),
    );
}

pub static register_test_EmptyInterceptorDoesNotAffectJSProperties: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_EmptyInterceptorDoesNotAffectJSProperties() {
    CcTest::ctor(
        register_test_EmptyInterceptorDoesNotAffectJSProperties.p(),
        Some(TestEmptyInterceptorDoesNotAffectJSProperties),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"EmptyInterceptorDoesNotAffectJSProperties".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_EmptyInterceptorDoesNotAffectJSProperties.p());
}

pub unsafe fn TestSwitchFromInterceptorToAccessor() {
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
    AddAccessor(
        isolate,
        templ,
        Local::<Name>::new_T_373::<String_>(v8_str(c"age".as_ptr())),
        Some(SimpleGetterCallback),
        Some(SimpleSetterCallback),
    );
    AddInterceptor(templ, Some(InterceptorGetter_plain), Some(InterceptorSetter_plain));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"Obj".as_ptr())),
        Local::<Value>::new_T_373::<Function>(MaybeLocal::<Function>::ToLocalChecked(
            &mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
                LocalContext::local(env),
            ),
        )),
    ));
    CompileRun(
        c"var obj = new Obj;function setAge(i){ obj.age = i; };for(var i = 0; i <= 10000; i++) setAge(i);".as_ptr(),
    );
    // All i < 10000 go to the interceptor.
    ExpectInt32(c"obj.interceptor_age".as_ptr(), 9999);
    // The last i goes to the accessor.
    ExpectInt32(c"obj.accessor_age".as_ptr(), 10000);
}

pub static register_SwitchFromInterceptorToAccessor: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_SwitchFromInterceptorToAccessor() {
    RegisterThreadedTest::ctor(
        register_SwitchFromInterceptorToAccessor.p(),
        Some(TestSwitchFromInterceptorToAccessor),
        c"SwitchFromInterceptorToAccessor".as_ptr(),
    );
}

pub static register_test_SwitchFromInterceptorToAccessor: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SwitchFromInterceptorToAccessor() {
    CcTest::ctor(
        register_test_SwitchFromInterceptorToAccessor.p(),
        Some(TestSwitchFromInterceptorToAccessor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"SwitchFromInterceptorToAccessor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_SwitchFromInterceptorToAccessor.p());
}

pub unsafe fn TestSwitchFromAccessorToInterceptor() {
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
    AddAccessor(
        isolate,
        templ,
        Local::<Name>::new_T_373::<String_>(v8_str(c"age".as_ptr())),
        Some(SimpleGetterCallback),
        Some(SimpleSetterCallback),
    );
    AddInterceptor(templ, Some(InterceptorGetter_plain), Some(InterceptorSetter_plain));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"Obj".as_ptr())),
        Local::<Value>::new_T_373::<Function>(MaybeLocal::<Function>::ToLocalChecked(
            &mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
                LocalContext::local(env),
            ),
        )),
    ));
    CompileRun(
        c"var obj = new Obj;function setAge(i){ obj.age = i; };for(var i = 20000; i >= 9999; i--) setAge(i);".as_ptr(),
    );
    // All i >= 10000 go to the accessor.
    ExpectInt32(c"obj.accessor_age".as_ptr(), 10000);
    // The last i goes to the interceptor.
    ExpectInt32(c"obj.interceptor_age".as_ptr(), 9999);
}

pub static register_SwitchFromAccessorToInterceptor: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_SwitchFromAccessorToInterceptor() {
    RegisterThreadedTest::ctor(
        register_SwitchFromAccessorToInterceptor.p(),
        Some(TestSwitchFromAccessorToInterceptor),
        c"SwitchFromAccessorToInterceptor".as_ptr(),
    );
}

pub static register_test_SwitchFromAccessorToInterceptor: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SwitchFromAccessorToInterceptor() {
    CcTest::ctor(
        register_test_SwitchFromAccessorToInterceptor.p(),
        Some(TestSwitchFromAccessorToInterceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"SwitchFromAccessorToInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_SwitchFromAccessorToInterceptor.p());
}

pub unsafe fn TestSwitchFromInterceptorToAccessorWithInheritance() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let parent = FunctionTemplate::New(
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
    let child = FunctionTemplate::New(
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
    FunctionTemplate::Inherit(Local::<FunctionTemplate>::op_arrow(&raw const child), parent);
    AddAccessor(
        isolate,
        parent,
        Local::<Name>::new_T_373::<String_>(v8_str(c"age".as_ptr())),
        Some(SimpleGetterCallback),
        Some(SimpleSetterCallback),
    );
    AddInterceptor(child, Some(InterceptorGetter_plain), Some(InterceptorSetter_plain));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"Child".as_ptr())),
        Local::<Value>::new_T_373::<Function>(MaybeLocal::<Function>::ToLocalChecked(
            &mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const child),
                LocalContext::local(env),
            ),
        )),
    ));
    CompileRun(
        c"var child = new Child;function setAge(i){ child.age = i; };for(var i = 0; i <= 10000; i++) setAge(i);"
            .as_ptr(),
    );
    // All i < 10000 go to the interceptor.
    ExpectInt32(c"child.interceptor_age".as_ptr(), 9999);
    // The last i goes to the accessor.
    ExpectInt32(c"child.accessor_age".as_ptr(), 10000);
}

pub static register_SwitchFromInterceptorToAccessorWithInheritance: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_SwitchFromInterceptorToAccessorWithInheritance() {
    RegisterThreadedTest::ctor(
        register_SwitchFromInterceptorToAccessorWithInheritance.p(),
        Some(TestSwitchFromInterceptorToAccessorWithInheritance),
        c"SwitchFromInterceptorToAccessorWithInheritance".as_ptr(),
    );
}

pub static register_test_SwitchFromInterceptorToAccessorWithInheritance: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SwitchFromInterceptorToAccessorWithInheritance() {
    CcTest::ctor(
        register_test_SwitchFromInterceptorToAccessorWithInheritance.p(),
        Some(TestSwitchFromInterceptorToAccessorWithInheritance),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"SwitchFromInterceptorToAccessorWithInheritance".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_SwitchFromInterceptorToAccessorWithInheritance.p());
}

pub unsafe fn TestSwitchFromAccessorToInterceptorWithInheritance() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let parent = FunctionTemplate::New(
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
    let child = FunctionTemplate::New(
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
    FunctionTemplate::Inherit(Local::<FunctionTemplate>::op_arrow(&raw const child), parent);
    AddAccessor(
        isolate,
        parent,
        Local::<Name>::new_T_373::<String_>(v8_str(c"age".as_ptr())),
        Some(SimpleGetterCallback),
        Some(SimpleSetterCallback),
    );
    AddInterceptor(child, Some(InterceptorGetter_plain), Some(InterceptorSetter_plain));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"Child".as_ptr())),
        Local::<Value>::new_T_373::<Function>(MaybeLocal::<Function>::ToLocalChecked(
            &mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const child),
                LocalContext::local(env),
            ),
        )),
    ));
    CompileRun(
        c"var child = new Child;function setAge(i){ child.age = i; };for(var i = 20000; i >= 9999; i--) setAge(i);"
            .as_ptr(),
    );
    // All i >= 10000 go to the accessor.
    ExpectInt32(c"child.accessor_age".as_ptr(), 10000);
    // The last i goes to the interceptor.
    ExpectInt32(c"child.interceptor_age".as_ptr(), 9999);
}

pub static register_SwitchFromAccessorToInterceptorWithInheritance: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_SwitchFromAccessorToInterceptorWithInheritance() {
    RegisterThreadedTest::ctor(
        register_SwitchFromAccessorToInterceptorWithInheritance.p(),
        Some(TestSwitchFromAccessorToInterceptorWithInheritance),
        c"SwitchFromAccessorToInterceptorWithInheritance".as_ptr(),
    );
}

pub static register_test_SwitchFromAccessorToInterceptorWithInheritance: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SwitchFromAccessorToInterceptorWithInheritance() {
    CcTest::ctor(
        register_test_SwitchFromAccessorToInterceptorWithInheritance.p(),
        Some(TestSwitchFromAccessorToInterceptorWithInheritance),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"SwitchFromAccessorToInterceptorWithInheritance".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_SwitchFromAccessorToInterceptorWithInheritance.p());
}

pub unsafe fn TestSwitchFromInterceptorToJSAccessor() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let templ = FunctionTemplate::New(
        CcTest::isolate(),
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
    AddInterceptor(templ, Some(InterceptorGetter_plain), Some(InterceptorSetter_plain));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"Obj".as_ptr())),
        Local::<Value>::new_T_373::<Function>(MaybeLocal::<Function>::ToLocalChecked(
            &mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
                LocalContext::local(env),
            ),
        )),
    ));
    CompileRun(c"var obj = new Obj;function setter(i) { this.accessor_age = i; };function getter() { return this.accessor_age; };function setAge(i) { obj.age = i; };Object.defineProperty(obj, 'age', { get:getter, set:setter });for(var i = 0; i <= 10000; i++) setAge(i);".as_ptr());
    // All i < 10000 go to the interceptor.
    ExpectInt32(c"obj.interceptor_age".as_ptr(), 9999);
    // The last i goes to the JavaScript accessor.
    ExpectInt32(c"obj.accessor_age".as_ptr(), 10000);
    // The installed JavaScript getter is still intact.
    // This last part is a regression test for issue 1651 and relies on the fact
    // that both interceptor and accessor are being installed on the same object.
    ExpectInt32(c"obj.age".as_ptr(), 10000);
    ExpectBoolean(c"obj.hasOwnProperty('age')".as_ptr(), true);
    ExpectUndefined(c"Object.getOwnPropertyDescriptor(obj, 'age').value".as_ptr());
}

pub static register_SwitchFromInterceptorToJSAccessor: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_SwitchFromInterceptorToJSAccessor() {
    RegisterThreadedTest::ctor(
        register_SwitchFromInterceptorToJSAccessor.p(),
        Some(TestSwitchFromInterceptorToJSAccessor),
        c"SwitchFromInterceptorToJSAccessor".as_ptr(),
    );
}

pub static register_test_SwitchFromInterceptorToJSAccessor: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SwitchFromInterceptorToJSAccessor() {
    CcTest::ctor(
        register_test_SwitchFromInterceptorToJSAccessor.p(),
        Some(TestSwitchFromInterceptorToJSAccessor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"SwitchFromInterceptorToJSAccessor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_SwitchFromInterceptorToJSAccessor.p());
}

pub unsafe fn TestSwitchFromJSAccessorToInterceptor() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let templ = FunctionTemplate::New(
        CcTest::isolate(),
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
    AddInterceptor(templ, Some(InterceptorGetter_plain), Some(InterceptorSetter_plain));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"Obj".as_ptr())),
        Local::<Value>::new_T_373::<Function>(MaybeLocal::<Function>::ToLocalChecked(
            &mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
                LocalContext::local(env),
            ),
        )),
    ));
    CompileRun(c"var obj = new Obj;function setter(i) { this.accessor_age = i; };function getter() { return this.accessor_age; };function setAge(i) { obj.age = i; };Object.defineProperty(obj, 'age', { get:getter, set:setter });for(var i = 20000; i >= 9999; i--) setAge(i);".as_ptr());
    // All i >= 10000 go to the accessor.
    ExpectInt32(c"obj.accessor_age".as_ptr(), 10000);
    // The last i goes to the interceptor.
    ExpectInt32(c"obj.interceptor_age".as_ptr(), 9999);
    // The installed JavaScript getter is still intact.
    // This last part is a regression test for issue 1651 and relies on the fact
    // that both interceptor and accessor are being installed on the same object.
    ExpectInt32(c"obj.age".as_ptr(), 10000);
    ExpectBoolean(c"obj.hasOwnProperty('age')".as_ptr(), true);
    ExpectUndefined(c"Object.getOwnPropertyDescriptor(obj, 'age').value".as_ptr());
}

pub static register_SwitchFromJSAccessorToInterceptor: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_SwitchFromJSAccessorToInterceptor() {
    RegisterThreadedTest::ctor(
        register_SwitchFromJSAccessorToInterceptor.p(),
        Some(TestSwitchFromJSAccessorToInterceptor),
        c"SwitchFromJSAccessorToInterceptor".as_ptr(),
    );
}

pub static register_test_SwitchFromJSAccessorToInterceptor: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SwitchFromJSAccessorToInterceptor() {
    CcTest::ctor(
        register_test_SwitchFromJSAccessorToInterceptor.p(),
        Some(TestSwitchFromJSAccessorToInterceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"SwitchFromJSAccessorToInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_SwitchFromJSAccessorToInterceptor.p());
}

pub unsafe fn TestSwitchFromInterceptorToProperty() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let parent = FunctionTemplate::New(
        CcTest::isolate(),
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
    let child = FunctionTemplate::New(
        CcTest::isolate(),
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
    FunctionTemplate::Inherit(Local::<FunctionTemplate>::op_arrow(&raw const child), parent);
    AddInterceptor(child, Some(InterceptorGetter_plain), Some(InterceptorSetter_plain));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"Child".as_ptr())),
        Local::<Value>::new_T_373::<Function>(MaybeLocal::<Function>::ToLocalChecked(
            &mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const child),
                LocalContext::local(env),
            ),
        )),
    ));
    CompileRun(
        c"var child = new Child;function setAge(i){ child.age = i; };for(var i = 0; i <= 10000; i++) setAge(i);"
            .as_ptr(),
    );
    // All i < 10000 go to the interceptor.
    ExpectInt32(c"child.interceptor_age".as_ptr(), 9999);
    // The last i goes to child's own property.
    ExpectInt32(c"child.age".as_ptr(), 10000);
}

pub static register_SwitchFromInterceptorToProperty: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_SwitchFromInterceptorToProperty() {
    RegisterThreadedTest::ctor(
        register_SwitchFromInterceptorToProperty.p(),
        Some(TestSwitchFromInterceptorToProperty),
        c"SwitchFromInterceptorToProperty".as_ptr(),
    );
}

pub static register_test_SwitchFromInterceptorToProperty: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SwitchFromInterceptorToProperty() {
    CcTest::ctor(
        register_test_SwitchFromInterceptorToProperty.p(),
        Some(TestSwitchFromInterceptorToProperty),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"SwitchFromInterceptorToProperty".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_SwitchFromInterceptorToProperty.p());
}

pub unsafe fn TestSwitchFromPropertyToInterceptor() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let parent = FunctionTemplate::New(
        CcTest::isolate(),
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
    let child = FunctionTemplate::New(
        CcTest::isolate(),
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
    FunctionTemplate::Inherit(Local::<FunctionTemplate>::op_arrow(&raw const child), parent);
    AddInterceptor(child, Some(InterceptorGetter_plain), Some(InterceptorSetter_plain));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"Child".as_ptr())),
        Local::<Value>::new_T_373::<Function>(MaybeLocal::<Function>::ToLocalChecked(
            &mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const child),
                LocalContext::local(env),
            ),
        )),
    ));
    CompileRun(
        c"var child = new Child;function setAge(i){ child.age = i; };for(var i = 20000; i >= 9999; i--) setAge(i);"
            .as_ptr(),
    );
    // All i >= 10000 go to child's own property.
    ExpectInt32(c"child.age".as_ptr(), 10000);
    // The last i goes to the interceptor.
    ExpectInt32(c"child.interceptor_age".as_ptr(), 9999);
}

pub static register_SwitchFromPropertyToInterceptor: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_SwitchFromPropertyToInterceptor() {
    RegisterThreadedTest::ctor(
        register_SwitchFromPropertyToInterceptor.p(),
        Some(TestSwitchFromPropertyToInterceptor),
        c"SwitchFromPropertyToInterceptor".as_ptr(),
    );
}

pub static register_test_SwitchFromPropertyToInterceptor: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SwitchFromPropertyToInterceptor() {
    CcTest::ctor(
        register_test_SwitchFromPropertyToInterceptor.p(),
        Some(TestSwitchFromPropertyToInterceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"SwitchFromPropertyToInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_SwitchFromPropertyToInterceptor.p());
}

pub static interceptor_for_hidden_properties_called: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn InterceptorForHiddenProperties(
    name: Local<Name>,
    info: *const PropertyCallbackInfo<Value>,
) -> Intercepted {
    *interceptor_for_hidden_properties_called.p() = true;
    intercepted::kNo
}

pub unsafe fn InterceptorForHiddenProperties_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    InterceptorForHiddenProperties(rt::same_bytes(p0), p1)
}

pub unsafe fn TestNoSideEffectPropertyHandler() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(EmptyInterceptorGetter_plain),
            Some(EmptyInterceptorSetter_plain),
            Some(EmptyInterceptorQuery_plain),
            Some(EmptyInterceptorDeleter_plain),
            Some(EmptyInterceptorEnumerator),
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    let object = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        LocalContext::local(context),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(object),
    ));
    rt::check!(EvaluateGlobal(isolate, v8_str(c"obj.x".as_ptr()), evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect, false).IsEmpty(), V8_Fatal, c"v8::debug::EvaluateGlobal( isolate, v8_str(\"obj.x\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
    rt::check!(EvaluateGlobal(isolate, v8_str(c"obj.x = 1".as_ptr()), evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect, false).IsEmpty(), V8_Fatal, c"v8::debug::EvaluateGlobal( isolate, v8_str(\"obj.x = 1\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
    rt::check!(EvaluateGlobal(isolate, v8_str(c"'x' in obj".as_ptr()), evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect, false).IsEmpty(), V8_Fatal, c"v8::debug::EvaluateGlobal( isolate, v8_str(\"'x' in obj\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
    rt::check!(EvaluateGlobal(isolate, v8_str(c"delete obj.x".as_ptr()), evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect, false).IsEmpty(), V8_Fatal, c"v8::debug::EvaluateGlobal( isolate, v8_str(\"delete obj.x\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
    // Wrap the variable declaration since declaring globals is a side effect.
    rt::check!(EvaluateGlobal(isolate, v8_str(c"(function() { for (var p in obj) ; })()".as_ptr()), evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect, false).IsEmpty(), V8_Fatal, c"v8::debug::EvaluateGlobal( isolate, v8_str(\"(function() { for (var p in obj) ; })()\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
    // Side-effect-free version.
    let templ2 = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const templ2),
        &NamedPropertyHandlerConfiguration::new(
            Some(EmptyInterceptorGetter_plain),
            Some(EmptyInterceptorSetter_plain),
            Some(EmptyInterceptorQuery_plain),
            Some(EmptyInterceptorDeleter_plain),
            Some(EmptyInterceptorEnumerator),
            Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
            property_handler_flags::kHasNoSideEffect,
        ),
    );
    let object2 = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
        Local::<ObjectTemplate>::op_arrow(&raw const templ2),
        LocalContext::local(context),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj2".as_ptr())),
        Local::<Value>::new_T_373::<Object>(object2),
    ));
    MaybeLocal::<Value>::ToLocalChecked(&mut EvaluateGlobal(
        isolate,
        v8_str(c"obj2.x".as_ptr()),
        evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect,
        false,
    ));
    rt::check!(EvaluateGlobal(isolate, v8_str(c"obj2.x = 1".as_ptr()), evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect, false).IsEmpty(), V8_Fatal, c"v8::debug::EvaluateGlobal( isolate, v8_str(\"obj2.x = 1\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
    MaybeLocal::<Value>::ToLocalChecked(&mut EvaluateGlobal(
        isolate,
        v8_str(c"'x' in obj2".as_ptr()),
        evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect,
        false,
    ));
    rt::check!(EvaluateGlobal(isolate, v8_str(c"delete obj2.x".as_ptr()), evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect, false).IsEmpty(), V8_Fatal, c"v8::debug::EvaluateGlobal( isolate, v8_str(\"delete obj2.x\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
    MaybeLocal::<Value>::ToLocalChecked(&mut EvaluateGlobal(
        isolate,
        v8_str(c"(function() { for (var p in obj2) ; })()".as_ptr()),
        evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect,
        false,
    ));
}

pub static register_NoSideEffectPropertyHandler: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_NoSideEffectPropertyHandler() {
    RegisterThreadedTest::ctor(
        register_NoSideEffectPropertyHandler.p(),
        Some(TestNoSideEffectPropertyHandler),
        c"NoSideEffectPropertyHandler".as_ptr(),
    );
}

pub static register_test_NoSideEffectPropertyHandler: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NoSideEffectPropertyHandler() {
    CcTest::ctor(
        register_test_NoSideEffectPropertyHandler.p(),
        Some(TestNoSideEffectPropertyHandler),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"NoSideEffectPropertyHandler".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_NoSideEffectPropertyHandler.p());
}

pub unsafe fn TestHiddenPropertiesWithInterceptors() {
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
    *interceptor_for_hidden_properties_called.p() = false;
    let key = Private::New(isolate, v8_str(c"api-test::hidden-key".as_ptr()));
    // Associate an interceptor with an object and start setting hidden values.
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
    let instance_templ = FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const fun_templ));
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const instance_templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(InterceptorForHiddenProperties_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    let function = MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
        Local::<FunctionTemplate>::op_arrow(&raw const fun_templ),
        LocalContext::local(context),
    ));
    let obj = MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
        Local::<Function>::op_arrow(&raw const function),
        LocalContext::local(context),
    ));
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::SetPrivate(
            Local::<Object>::op_arrow(&raw const obj),
            LocalContext::local(context),
            key,
            Local::<Value>::new_T_373::<Integer>(Integer::New(isolate, 2302))
        )),
        V8_Fatal,
        c"obj->SetPrivate(context.local(), key, v8::Integer::New(isolate, 2302)) .FromJust()"
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        2302,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Object::GetPrivate(
                Local::<Object>::op_arrow(&raw const obj),
                LocalContext::local(context),
                key,
            ))),
            LocalContext::local(context),
        )),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"2302 == obj->GetPrivate(context.local(), key) .ToLocalChecked() ->Int32Value(context.local()) .FromJust()"
    );
    rt::check!(!*interceptor_for_hidden_properties_called.p(), V8_Fatal, c"!interceptor_for_hidden_properties_called");
}

pub static register_HiddenPropertiesWithInterceptors: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_HiddenPropertiesWithInterceptors() {
    RegisterThreadedTest::ctor(
        register_HiddenPropertiesWithInterceptors.p(),
        Some(TestHiddenPropertiesWithInterceptors),
        c"HiddenPropertiesWithInterceptors".as_ptr(),
    );
}

pub static register_test_HiddenPropertiesWithInterceptors: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HiddenPropertiesWithInterceptors() {
    CcTest::ctor(
        register_test_HiddenPropertiesWithInterceptors.p(),
        Some(TestHiddenPropertiesWithInterceptors),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"HiddenPropertiesWithInterceptors".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_HiddenPropertiesWithInterceptors.p());
}

pub unsafe fn XPropertyGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    XPropertyGetter(rt::same_bytes(p0), p1)
}

pub unsafe fn XPropertyGetter(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    ApiTestFuzzer::Fuzz();
    rt::check!(
        Value::IsUndefined(Local::<Value>::op_arrow(
            &PropertyCallbackInfo::<Value>::DataV2::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kCallbackInfoIndex },
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            >(info)
            .v8_As_const_432_fa655::<Value>()
        )),
        V8_Fatal,
        c"info.DataV2().As<v8::Value>()->IsUndefined()"
    );
    ReturnValue::<Value>::Set_T::<Name>(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        property,
    );
    intercepted::kYes
}

pub unsafe fn TestNamedInterceptorPropertyRead() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(XPropertyGetter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    let script = v8_compile(c"obj.x".as_ptr());
    for _ in 0..10i32 {
        let result = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
            Local::<Script>::op_arrow(&raw const script),
            LocalContext::local(context),
        ));
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
                Local::<Value>::op_arrow(&raw const result),
                LocalContext::local(context),
                Local::<Value>::new_T_373::<String_>(v8_str(c"x".as_ptr()))
            )),
            V8_Fatal,
            c"result->Equals(context.local(), v8_str(\"x\")).FromJust()"
        );
    }
}

pub static register_NamedInterceptorPropertyRead: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_NamedInterceptorPropertyRead() {
    RegisterThreadedTest::ctor(
        register_NamedInterceptorPropertyRead.p(),
        Some(TestNamedInterceptorPropertyRead),
        c"NamedInterceptorPropertyRead".as_ptr(),
    );
}

pub static register_test_NamedInterceptorPropertyRead: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NamedInterceptorPropertyRead() {
    CcTest::ctor(
        register_test_NamedInterceptorPropertyRead.p(),
        Some(TestNamedInterceptorPropertyRead),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"NamedInterceptorPropertyRead".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_NamedInterceptorPropertyRead.p());
}

pub unsafe fn TestNamedInterceptorDictionaryIC() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(XPropertyGetter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    // Create an object with a named interceptor.
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"interceptor_obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    let script = v8_compile(c"interceptor_obj.x".as_ptr());
    for _ in 0..10i32 {
        let result = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
            Local::<Script>::op_arrow(&raw const script),
            LocalContext::local(context),
        ));
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
                Local::<Value>::op_arrow(&raw const result),
                LocalContext::local(context),
                Local::<Value>::new_T_373::<String_>(v8_str(c"x".as_ptr()))
            )),
            V8_Fatal,
            c"result->Equals(context.local(), v8_str(\"x\")).FromJust()"
        );
    }
    // Create a slow case object and a function accessing a property in
    // that slow case object (with dictionary probing in generated
    // code). Then force object with a named interceptor into slow-case,
    // pass it to the function, and check that the interceptor is called
    // instead of accessing the local property.
    let result = CompileRun(c"function get_x(o) { return o.x; };var obj = { x : 42, y : 0 };delete obj.y;for (var i = 0; i < 10; i++) get_x(obj);interceptor_obj.x = 42;interceptor_obj.y = 10;delete interceptor_obj.y;for (var i = 0; i < 10; i++) get_x(interceptor_obj);".as_ptr());
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<Value>::op_arrow(&raw const result),
            LocalContext::local(context),
            Local::<Value>::new_T_373::<String_>(v8_str(c"x".as_ptr()))
        )),
        V8_Fatal,
        c"result->Equals(context.local(), v8_str(\"x\")).FromJust()"
    );
}

pub static register_NamedInterceptorDictionaryIC: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_NamedInterceptorDictionaryIC() {
    RegisterThreadedTest::ctor(
        register_NamedInterceptorDictionaryIC.p(),
        Some(TestNamedInterceptorDictionaryIC),
        c"NamedInterceptorDictionaryIC".as_ptr(),
    );
}

pub static register_test_NamedInterceptorDictionaryIC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NamedInterceptorDictionaryIC() {
    CcTest::ctor(
        register_test_NamedInterceptorDictionaryIC.p(),
        Some(TestNamedInterceptorDictionaryIC),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"NamedInterceptorDictionaryIC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_NamedInterceptorDictionaryIC.p());
}

pub unsafe fn TestNamedInterceptorDictionaryICMultipleContext() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context1 = Context::New(
        isolate,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::new(),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    Context::Enter(Local::<Context>::op_arrow(&raw const context1));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(XPropertyGetter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    // Create an object with a named interceptor.
    let object = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        context1,
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const context1))),
        context1,
        Local::<Value>::new_T_373::<String_>(v8_str(c"interceptor_obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(object),
    ));
    // Force the object into the slow case.
    CompileRun(c"interceptor_obj.y = 0;delete interceptor_obj.y;".as_ptr());
    Context::Exit(Local::<Context>::op_arrow(&raw const context1));
    {
        // Introduce the object into a different context.
        // Repeat named loads to exercise ICs.
        rt::local!(context2, LocalContext);
        LocalContext::ctor(
            context2,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new(),
        );
        let _context2 = rt::guard(context2);
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context2))),
            LocalContext::local(context2),
            Local::<Value>::new_T_373::<String_>(v8_str(c"interceptor_obj".as_ptr())),
            Local::<Value>::new_T_373::<Object>(object),
        ));
        let result = CompileRun(c"function get_x(o) { return o.x; }interceptor_obj.x = 42;for (var i=0; i != 10; i++) {  get_x(interceptor_obj);}get_x(interceptor_obj)".as_ptr());
        // Check that the interceptor was actually invoked.
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
                Local::<Value>::op_arrow(&raw const result),
                LocalContext::local(context2),
                Local::<Value>::new_T_373::<String_>(v8_str(c"x".as_ptr()))
            )),
            V8_Fatal,
            c"result->Equals(context2.local(), v8_str(\"x\")).FromJust()"
        );
    }
    // Return to the original context and force some object to the slow case
    // to cause the NormalizedMapCache to verify.
    Context::Enter(Local::<Context>::op_arrow(&raw const context1));
    CompileRun(c"var obj = { x : 0 }; delete obj.x;".as_ptr());
    Context::Exit(Local::<Context>::op_arrow(&raw const context1));
}

pub static register_NamedInterceptorDictionaryICMultipleContext: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_NamedInterceptorDictionaryICMultipleContext() {
    RegisterThreadedTest::ctor(
        register_NamedInterceptorDictionaryICMultipleContext.p(),
        Some(TestNamedInterceptorDictionaryICMultipleContext),
        c"NamedInterceptorDictionaryICMultipleContext".as_ptr(),
    );
}

pub static register_test_NamedInterceptorDictionaryICMultipleContext: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NamedInterceptorDictionaryICMultipleContext() {
    CcTest::ctor(
        register_test_NamedInterceptorDictionaryICMultipleContext.p(),
        Some(TestNamedInterceptorDictionaryICMultipleContext),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"NamedInterceptorDictionaryICMultipleContext".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_NamedInterceptorDictionaryICMultipleContext.p());
}

pub unsafe fn SetXOnPrototypeGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    SetXOnPrototypeGetter(rt::same_bytes(p0), p1)
}

pub unsafe fn SetXOnPrototypeGetter(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    // Set x on the prototype object and do not handle the get request.
    let proto = Object::GetPrototype(Local::<Object>::op_arrow(&PropertyCallbackInfo::<Value>::Holder::<
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
    >(info)));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&proto.v8_As_const_432_fa655::<Object>()),
        Isolate::GetCurrentContext(PropertyCallbackInfo::<Value>::GetIsolate::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info)),
        Local::<Value>::new_T_373::<String_>(v8_str(c"x".as_ptr())),
        Local::<Value>::new_T_373::<Integer>(Integer::New(
            PropertyCallbackInfo::<Value>::GetIsolate::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            23,
        )),
    ));
    intercepted::kNo
}

/// This is a regression test for http://crbug.com/20104. Map
/// transitions should not interfere with post interceptor lookup.
pub unsafe fn TestNamedInterceptorMapTransitionRead() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function_template = FunctionTemplate::New(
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
    let instance_template =
        FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const function_template));
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const instance_template),
        &NamedPropertyHandlerConfiguration::new(
            Some(SetXOnPrototypeGetter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"F".as_ptr())),
        Local::<Value>::new_T_373::<Function>(MaybeLocal::<Function>::ToLocalChecked(
            &mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const function_template),
                LocalContext::local(context),
            ),
        )),
    ));
    // Create an instance of F and introduce a map transition for x.
    CompileRun(c"var o = new F(); o.x = 23;".as_ptr());
    // Create an instance of F and invoke the getter. The result should be 23.
    let result = CompileRun(c"o = new F(); o.x".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        23,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&raw const result),
            LocalContext::local(context),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"23 == result->Int32Value(context.local()).FromJust()");
}

pub static register_NamedInterceptorMapTransitionRead: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_NamedInterceptorMapTransitionRead() {
    RegisterThreadedTest::ctor(
        register_NamedInterceptorMapTransitionRead.p(),
        Some(TestNamedInterceptorMapTransitionRead),
        c"NamedInterceptorMapTransitionRead".as_ptr(),
    );
}

pub static register_test_NamedInterceptorMapTransitionRead: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NamedInterceptorMapTransitionRead() {
    CcTest::ctor(
        register_test_NamedInterceptorMapTransitionRead.p(),
        Some(TestNamedInterceptorMapTransitionRead),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"NamedInterceptorMapTransitionRead".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_NamedInterceptorMapTransitionRead.p());
}

pub unsafe fn IndexedPropertyGetter(index: u32, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    if index == 37 {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::Fuzz();
        ReturnValue::<Value>::Set_T::<Number>(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            v8_num(625.0),
        );
        return intercepted::kYes;
    }
    intercepted::kNo
}

pub unsafe fn IndexedPropertySetter(
    index: u32,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    if index == 39 {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::Fuzz();
        return intercepted::kYes;
    }
    intercepted::kNo
}

pub unsafe fn IndexedPropertySetter_plain(p0: u32, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> Intercepted {
    IndexedPropertySetter(p0, rt::same_bytes(p1), p2)
}

pub unsafe fn TestIndexedInterceptorWithIndexedAccessor() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &IndexedPropertyHandlerConfiguration::new(
            Some(IndexedPropertyGetter),
            Some(IndexedPropertySetter_plain),
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    let getter_script = v8_compile(c"obj.__defineGetter__(\"3\", function(){return 5;});obj[3];".as_ptr());
    let setter_script =
        v8_compile(c"obj.__defineSetter__(\"17\", function(val){this.foo = val;});obj[17] = 23;obj.foo;".as_ptr());
    let interceptor_setter_script =
        v8_compile(c"obj.__defineSetter__(\"39\", function(val){this.foo = \"hit\";});obj[39] = 47;obj.foo;".as_ptr()); // This setter should not run, due to the interceptor.
    let interceptor_getter_script = v8_compile(c"obj[37];".as_ptr());
    let mut result = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&raw const getter_script),
        LocalContext::local(context),
    ));
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<Number>::op_arrow(&v8_num(5.0)) as *const Value,
            LocalContext::local(context),
            result
        )),
        V8_Fatal,
        c"v8_num(5)->Equals(context.local(), result).FromJust()"
    );
    result = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&raw const setter_script),
        LocalContext::local(context),
    ));
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<Number>::op_arrow(&v8_num(23.0)) as *const Value,
            LocalContext::local(context),
            result
        )),
        V8_Fatal,
        c"v8_num(23)->Equals(context.local(), result).FromJust()"
    );
    result = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&raw const interceptor_setter_script),
        LocalContext::local(context),
    ));
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<Number>::op_arrow(&v8_num(23.0)) as *const Value,
            LocalContext::local(context),
            result
        )),
        V8_Fatal,
        c"v8_num(23)->Equals(context.local(), result).FromJust()"
    );
    result = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&raw const interceptor_getter_script),
        LocalContext::local(context),
    ));
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<Number>::op_arrow(&v8_num(625.0)) as *const Value,
            LocalContext::local(context),
            result
        )),
        V8_Fatal,
        c"v8_num(625)->Equals(context.local(), result).FromJust()"
    );
}

pub static register_IndexedInterceptorWithIndexedAccessor: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_IndexedInterceptorWithIndexedAccessor() {
    RegisterThreadedTest::ctor(
        register_IndexedInterceptorWithIndexedAccessor.p(),
        Some(TestIndexedInterceptorWithIndexedAccessor),
        c"IndexedInterceptorWithIndexedAccessor".as_ptr(),
    );
}

pub static register_test_IndexedInterceptorWithIndexedAccessor: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IndexedInterceptorWithIndexedAccessor() {
    CcTest::ctor(
        register_test_IndexedInterceptorWithIndexedAccessor.p(),
        Some(TestIndexedInterceptorWithIndexedAccessor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"IndexedInterceptorWithIndexedAccessor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_IndexedInterceptorWithIndexedAccessor.p());
}

pub unsafe fn UnboxedDoubleIndexedPropertyGetter(index: u32, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    if index < 25 {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::Fuzz();
        ReturnValue::<Value>::Set_T::<Number>(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            v8_num(index as f64),
        );
        return intercepted::kYes;
    }
    intercepted::kNo
}

pub unsafe fn UnboxedDoubleIndexedPropertySetter(
    index: u32,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    if index < 25 {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::Fuzz();
        return intercepted::kYes;
    }
    intercepted::kNo
}

pub unsafe fn UnboxedDoubleIndexedPropertySetter_plain(
    p0: u32,
    p1: usize,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    UnboxedDoubleIndexedPropertySetter(p0, rt::same_bytes(p1), p2)
}

pub unsafe fn UnboxedDoubleIndexedPropertyEnumerator(info: *const PropertyCallbackInfo<Array>) {
    // Force the list of returned keys to be stored in a FastDoubleArray.
    let indexed_property_names_script = v8_compile(
        c"keys = new Array(); keys[125000] = 1;for(i = 0; i < 80000; i++) { keys[i] = i; };keys.length = 25; keys;"
            .as_ptr(),
    );
    let result = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&raw const indexed_property_names_script),
        Isolate::GetCurrentContext(PropertyCallbackInfo::<Array>::GetIsolate::<
            { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
        >(info)),
    ));
    ReturnValue::<Array>::Set_T::<Array>(
        &mut PropertyCallbackInfo::<Array>::GetReturnValue::<
            { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kReturnValueIndex },
        >(info),
        result.v8_As_const_432_fa655::<Array>(),
    );
}

/// Make sure that the interceptor code in the runtime properly handles
/// merging property name lists for double-array-backed arrays.
pub unsafe fn TestIndexedInterceptorUnboxedDoubleWithIndexedAccessor() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &IndexedPropertyHandlerConfiguration::new(
            Some(UnboxedDoubleIndexedPropertyGetter),
            Some(UnboxedDoubleIndexedPropertySetter_plain),
            None,
            None,
            Some(UnboxedDoubleIndexedPropertyEnumerator),
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    // When obj is created, force it to be Stored in a FastDoubleArray.
    let create_unboxed_double_script = v8_compile(c"obj[125000] = 1; for(i = 0; i < 80000; i+=2) { obj[i] = i; } key_count = 0; for (x in obj) {key_count++;};obj;".as_ptr());
    let mut result = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&raw const create_unboxed_double_script),
        LocalContext::local(context),
    ));
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Object::HasRealIndexedProperty(Local::<Object>::op_arrow(&MaybeLocal::<Object>::ToLocalChecked(&mut Value::ToObject(Local::<Value>::op_arrow(&raw const result), LocalContext::local(context)))), LocalContext::local(context), 2000)), V8_Fatal, c"result->ToObject(context.local()) .ToLocalChecked() ->HasRealIndexedProperty(context.local(), 2000) .FromJust()");
    let key_count_check = v8_compile(c"key_count;".as_ptr());
    result = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&raw const key_count_check),
        LocalContext::local(context),
    ));
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<Number>::op_arrow(&v8_num(40013.0)) as *const Value,
            LocalContext::local(context),
            result
        )),
        V8_Fatal,
        c"v8_num(40013)->Equals(context.local(), result).FromJust()"
    );
}

pub static register_IndexedInterceptorUnboxedDoubleWithIndexedAccessor: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_IndexedInterceptorUnboxedDoubleWithIndexedAccessor() {
    RegisterThreadedTest::ctor(
        register_IndexedInterceptorUnboxedDoubleWithIndexedAccessor.p(),
        Some(TestIndexedInterceptorUnboxedDoubleWithIndexedAccessor),
        c"IndexedInterceptorUnboxedDoubleWithIndexedAccessor".as_ptr(),
    );
}

pub static register_test_IndexedInterceptorUnboxedDoubleWithIndexedAccessor: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IndexedInterceptorUnboxedDoubleWithIndexedAccessor() {
    CcTest::ctor(
        register_test_IndexedInterceptorUnboxedDoubleWithIndexedAccessor.p(),
        Some(TestIndexedInterceptorUnboxedDoubleWithIndexedAccessor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"IndexedInterceptorUnboxedDoubleWithIndexedAccessor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_IndexedInterceptorUnboxedDoubleWithIndexedAccessor.p());
}

pub unsafe fn IdentityIndexedPropertyGetter(index: u32, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    ReturnValue::<Value>::Set_u32(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        index,
    );
    intercepted::kYes
}

pub unsafe fn TestIndexedInterceptorWithGetOwnPropertyDescriptor() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &IndexedPropertyHandlerConfiguration::new(
            Some(IdentityIndexedPropertyGetter),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    // Check fast object case.
    let fast_case_code: *const i8 = c"Object.getOwnPropertyDescriptor(obj, 0).value.toString()".as_ptr();
    ExpectString(fast_case_code, c"0".as_ptr());
    // Check slow case.
    let slow_case_code: *const i8 =
        c"obj.x = 1; delete obj.x;Object.getOwnPropertyDescriptor(obj, 1).value.toString()".as_ptr();
    ExpectString(slow_case_code, c"1".as_ptr());
}

pub static register_IndexedInterceptorWithGetOwnPropertyDescriptor: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_IndexedInterceptorWithGetOwnPropertyDescriptor() {
    RegisterThreadedTest::ctor(
        register_IndexedInterceptorWithGetOwnPropertyDescriptor.p(),
        Some(TestIndexedInterceptorWithGetOwnPropertyDescriptor),
        c"IndexedInterceptorWithGetOwnPropertyDescriptor".as_ptr(),
    );
}

pub static register_test_IndexedInterceptorWithGetOwnPropertyDescriptor: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IndexedInterceptorWithGetOwnPropertyDescriptor() {
    CcTest::ctor(
        register_test_IndexedInterceptorWithGetOwnPropertyDescriptor.p(),
        Some(TestIndexedInterceptorWithGetOwnPropertyDescriptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"IndexedInterceptorWithGetOwnPropertyDescriptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_IndexedInterceptorWithGetOwnPropertyDescriptor.p());
}

pub unsafe fn TestIndexedInterceptorWithNoSetter() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &IndexedPropertyHandlerConfiguration::new(
            Some(IdentityIndexedPropertyGetter),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    let code: *const i8 = c"try {  obj[0] = 239;  for (var i = 0; i < 100; i++) {    var v = obj[0];    if (v != 0) throw 'Wrong value ' + v + ' at iteration ' + i;  }  'PASSED'} catch(e) {  e}".as_ptr();
    ExpectString(code, c"PASSED".as_ptr());
}

pub static register_IndexedInterceptorWithNoSetter: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_IndexedInterceptorWithNoSetter() {
    RegisterThreadedTest::ctor(
        register_IndexedInterceptorWithNoSetter.p(),
        Some(TestIndexedInterceptorWithNoSetter),
        c"IndexedInterceptorWithNoSetter".as_ptr(),
    );
}

pub static register_test_IndexedInterceptorWithNoSetter: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IndexedInterceptorWithNoSetter() {
    CcTest::ctor(
        register_test_IndexedInterceptorWithNoSetter.p(),
        Some(TestIndexedInterceptorWithNoSetter),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"IndexedInterceptorWithNoSetter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_IndexedInterceptorWithNoSetter.p());
}

pub unsafe fn AccessAlwaysBlocked(
    accessing_context: Local<Context>,
    accessed_object: Local<Object>,
    data: Local<Value>,
) -> bool {
    false
}

pub unsafe fn AccessAlwaysBlocked_plain(p0: usize, p1: usize, p2: usize) -> bool {
    AccessAlwaysBlocked(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe fn TestIndexedInterceptorWithAccessorCheck() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &IndexedPropertyHandlerConfiguration::new(
            Some(IdentityIndexedPropertyGetter),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    ObjectTemplate::SetAccessCheckCallback(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        Some(AccessAlwaysBlocked_plain),
        Local::<Value>::new(),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    let obj = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        LocalContext::local(context),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(obj),
    ));
    let code: *const i8 = c"var result = 'PASSED';for (var i = 0; i < 100; i++) {  try {    var v = obj[0];    result = 'Wrong value ' + v + ' at iteration ' + i;    break;  } catch (e) {    /* pass */  }}result".as_ptr();
    ExpectString(code, c"PASSED".as_ptr());
}

pub static register_IndexedInterceptorWithAccessorCheck: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_IndexedInterceptorWithAccessorCheck() {
    RegisterThreadedTest::ctor(
        register_IndexedInterceptorWithAccessorCheck.p(),
        Some(TestIndexedInterceptorWithAccessorCheck),
        c"IndexedInterceptorWithAccessorCheck".as_ptr(),
    );
}

pub static register_test_IndexedInterceptorWithAccessorCheck: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IndexedInterceptorWithAccessorCheck() {
    CcTest::ctor(
        register_test_IndexedInterceptorWithAccessorCheck.p(),
        Some(TestIndexedInterceptorWithAccessorCheck),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"IndexedInterceptorWithAccessorCheck".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_IndexedInterceptorWithAccessorCheck.p());
}

pub unsafe fn TestIndexedInterceptorWithDifferentIndices() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &IndexedPropertyHandlerConfiguration::new(
            Some(IdentityIndexedPropertyGetter),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    let obj = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        LocalContext::local(context),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(obj),
    ));
    let code: *const i8 = c"try {  for (var i = 0; i < 100; i++) {    var v = obj[i];    if (v != i) throw 'Wrong value ' + v + ' at iteration ' + i;  }  'PASSED'} catch(e) {  e}".as_ptr();
    ExpectString(code, c"PASSED".as_ptr());
}

pub static register_IndexedInterceptorWithDifferentIndices: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_IndexedInterceptorWithDifferentIndices() {
    RegisterThreadedTest::ctor(
        register_IndexedInterceptorWithDifferentIndices.p(),
        Some(TestIndexedInterceptorWithDifferentIndices),
        c"IndexedInterceptorWithDifferentIndices".as_ptr(),
    );
}

pub static register_test_IndexedInterceptorWithDifferentIndices: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IndexedInterceptorWithDifferentIndices() {
    CcTest::ctor(
        register_test_IndexedInterceptorWithDifferentIndices.p(),
        Some(TestIndexedInterceptorWithDifferentIndices),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"IndexedInterceptorWithDifferentIndices".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_IndexedInterceptorWithDifferentIndices.p());
}

pub unsafe fn TestIndexedInterceptorWithNegativeIndices() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &IndexedPropertyHandlerConfiguration::new(
            Some(IdentityIndexedPropertyGetter),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    let obj = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        LocalContext::local(context),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(obj),
    ));
    let code: *const i8 = c"try {  for (var i = 0; i < 100; i++) {    var expected = i;    var key = i;    if (i == 25) {       key = -1;       expected = undefined;    }    if (i == 50) {       /* probe minimal Smi number on 32-bit platforms */       key = -(1 << 30);       expected = undefined;    }    if (i == 75) {       /* probe minimal Smi number on 64-bit platforms */       key = 1 << 31;       expected = undefined;    }    var v = obj[key];    if (v != expected) throw 'Wrong value ' + v + ' at iteration ' + i;  }  'PASSED'} catch(e) {  e}".as_ptr();
    ExpectString(code, c"PASSED".as_ptr());
}

pub static register_IndexedInterceptorWithNegativeIndices: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_IndexedInterceptorWithNegativeIndices() {
    RegisterThreadedTest::ctor(
        register_IndexedInterceptorWithNegativeIndices.p(),
        Some(TestIndexedInterceptorWithNegativeIndices),
        c"IndexedInterceptorWithNegativeIndices".as_ptr(),
    );
}

pub static register_test_IndexedInterceptorWithNegativeIndices: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IndexedInterceptorWithNegativeIndices() {
    CcTest::ctor(
        register_test_IndexedInterceptorWithNegativeIndices.p(),
        Some(TestIndexedInterceptorWithNegativeIndices),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"IndexedInterceptorWithNegativeIndices".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_IndexedInterceptorWithNegativeIndices.p());
}

pub unsafe fn TestIndexedInterceptorWithNotSmiLookup() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &IndexedPropertyHandlerConfiguration::new(
            Some(IdentityIndexedPropertyGetter),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    let obj = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        LocalContext::local(context),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(obj),
    ));
    let code: *const i8 = c"try {  for (var i = 0; i < 100; i++) {    var expected = i;    var key = i;    if (i == 50) {       key = 'foobar';       expected = undefined;    }    var v = obj[key];    if (v != expected) throw 'Wrong value ' + v + ' at iteration ' + i;  }  'PASSED'} catch(e) {  e}".as_ptr();
    ExpectString(code, c"PASSED".as_ptr());
}

pub static register_IndexedInterceptorWithNotSmiLookup: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_IndexedInterceptorWithNotSmiLookup() {
    RegisterThreadedTest::ctor(
        register_IndexedInterceptorWithNotSmiLookup.p(),
        Some(TestIndexedInterceptorWithNotSmiLookup),
        c"IndexedInterceptorWithNotSmiLookup".as_ptr(),
    );
}

pub static register_test_IndexedInterceptorWithNotSmiLookup: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IndexedInterceptorWithNotSmiLookup() {
    CcTest::ctor(
        register_test_IndexedInterceptorWithNotSmiLookup.p(),
        Some(TestIndexedInterceptorWithNotSmiLookup),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"IndexedInterceptorWithNotSmiLookup".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_IndexedInterceptorWithNotSmiLookup.p());
}

pub unsafe fn TestIndexedInterceptorGoingMegamorphic() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &IndexedPropertyHandlerConfiguration::new(
            Some(IdentityIndexedPropertyGetter),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    let obj = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        LocalContext::local(context),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(obj),
    ));
    let code: *const i8 = c"var original = obj;try {  for (var i = 0; i < 100; i++) {    var expected = i;    if (i == 50) {       obj = {50: 'foobar'};       expected = 'foobar';    }    var v = obj[i];    if (v != expected) throw 'Wrong value ' + v + ' at iteration ' + i;    if (i == 50) obj = original;  }  'PASSED'} catch(e) {  e}".as_ptr();
    ExpectString(code, c"PASSED".as_ptr());
}

pub static register_IndexedInterceptorGoingMegamorphic: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_IndexedInterceptorGoingMegamorphic() {
    RegisterThreadedTest::ctor(
        register_IndexedInterceptorGoingMegamorphic.p(),
        Some(TestIndexedInterceptorGoingMegamorphic),
        c"IndexedInterceptorGoingMegamorphic".as_ptr(),
    );
}

pub static register_test_IndexedInterceptorGoingMegamorphic: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IndexedInterceptorGoingMegamorphic() {
    CcTest::ctor(
        register_test_IndexedInterceptorGoingMegamorphic.p(),
        Some(TestIndexedInterceptorGoingMegamorphic),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"IndexedInterceptorGoingMegamorphic".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_IndexedInterceptorGoingMegamorphic.p());
}

pub unsafe fn TestIndexedInterceptorReceiverTurningSmi() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &IndexedPropertyHandlerConfiguration::new(
            Some(IdentityIndexedPropertyGetter),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    let obj = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        LocalContext::local(context),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(obj),
    ));
    let code: *const i8 = c"var original = obj;try {  for (var i = 0; i < 100; i++) {    var expected = i;    if (i == 5) {       obj = 239;       expected = undefined;    }    var v = obj[i];    if (v != expected) throw 'Wrong value ' + v + ' at iteration ' + i;    if (i == 5) obj = original;  }  'PASSED'} catch(e) {  e}".as_ptr();
    ExpectString(code, c"PASSED".as_ptr());
}

pub static register_IndexedInterceptorReceiverTurningSmi: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_IndexedInterceptorReceiverTurningSmi() {
    RegisterThreadedTest::ctor(
        register_IndexedInterceptorReceiverTurningSmi.p(),
        Some(TestIndexedInterceptorReceiverTurningSmi),
        c"IndexedInterceptorReceiverTurningSmi".as_ptr(),
    );
}

pub static register_test_IndexedInterceptorReceiverTurningSmi: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IndexedInterceptorReceiverTurningSmi() {
    CcTest::ctor(
        register_test_IndexedInterceptorReceiverTurningSmi.p(),
        Some(TestIndexedInterceptorReceiverTurningSmi),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"IndexedInterceptorReceiverTurningSmi".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_IndexedInterceptorReceiverTurningSmi.p());
}

pub unsafe fn TestIndexedInterceptorOnProto() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &IndexedPropertyHandlerConfiguration::new(
            Some(IdentityIndexedPropertyGetter),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    let obj = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        LocalContext::local(context),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(obj),
    ));
    let code: *const i8 = c"var o = {__proto__: obj};try {  for (var i = 0; i < 100; i++) {    var v = o[i];    if (v != i) throw 'Wrong value ' + v + ' at iteration ' + i;  }  'PASSED'} catch(e) {  e}".as_ptr();
    ExpectString(code, c"PASSED".as_ptr());
}

pub static register_IndexedInterceptorOnProto: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_IndexedInterceptorOnProto() {
    RegisterThreadedTest::ctor(
        register_IndexedInterceptorOnProto.p(),
        Some(TestIndexedInterceptorOnProto),
        c"IndexedInterceptorOnProto".as_ptr(),
    );
}

pub static register_test_IndexedInterceptorOnProto: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IndexedInterceptorOnProto() {
    CcTest::ctor(
        register_test_IndexedInterceptorOnProto.p(),
        Some(TestIndexedInterceptorOnProto),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"IndexedInterceptorOnProto".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_IndexedInterceptorOnProto.p());
}

pub unsafe fn CheckIndexedInterceptorHasIC(
    getter: Option<unsafe fn(u32, *const PropertyCallbackInfo<Value>) -> Intercepted>,
    query: Option<unsafe fn(u32, *const PropertyCallbackInfo<Integer>) -> Intercepted>,
    source: *const i8,
    expected: i32,
) {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &IndexedPropertyHandlerConfiguration::new(
            getter,
            None,
            query,
            None,
            None,
            Local::<Data>::new_T_373::<String_>(v8_str(c"data".as_ptr())),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"o".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    let value = CompileRun(source);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        expected,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&raw const value),
            LocalContext::local(context),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"expected == value->Int32Value(context.local()).FromJust()");
}

pub static indexed_query_counter: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn IndexedQueryCallback(index: u32, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    *indexed_query_counter.p() = (*indexed_query_counter.p()).wrapping_add(1);
    intercepted::kNo
}

pub unsafe fn IndexHasICQueryAbsent(index: u32, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    // The request is not intercepted so don't call ApiTestFuzzer::Fuzz() here.
    let isolate = CcTest::isolate();
    let _cmp = base_CmpEQImpl_T_T_424_5d25d::<Isolate>(
        isolate,
        PropertyCallbackInfo::<Integer>::GetIsolate::<
            { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
        >(info),
    );
    rt::check!(_cmp, V8_Fatal, c"isolate == info.GetIsolate()");
    // TODO(ishell): the PropertyAttributes::ABSENT is not exposed in the Api,
    // so it can't be officially returned. We should fix the tests instead.
    ReturnValue::<Integer>::Set_i32(
        &mut PropertyCallbackInfo::<Integer>::GetReturnValue::<
            { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kReturnValueIndex },
        >(info),
        ABSENT as i32,
    );
    intercepted::kNo
}

pub unsafe fn TestIndexedInterceptorHasIC() {
    *indexed_query_counter.p() = 0;
    CheckIndexedInterceptorHasIC(
        None,
        Some(IndexedQueryCallback),
        c"var result = 0;for (var i = 0; i < 1000; i++) {  i in o;}".as_ptr(),
        0,
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1000, *indexed_query_counter.p());
    rt::check!(_cmp, V8_Fatal, c"1000 == indexed_query_counter");
}

pub static register_IndexedInterceptorHasIC: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_IndexedInterceptorHasIC() {
    RegisterThreadedTest::ctor(
        register_IndexedInterceptorHasIC.p(),
        Some(TestIndexedInterceptorHasIC),
        c"IndexedInterceptorHasIC".as_ptr(),
    );
}

pub static register_test_IndexedInterceptorHasIC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IndexedInterceptorHasIC() {
    CcTest::ctor(
        register_test_IndexedInterceptorHasIC.p(),
        Some(TestIndexedInterceptorHasIC),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"IndexedInterceptorHasIC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_IndexedInterceptorHasIC.p());
}

pub unsafe fn TestIndexedInterceptorHasICQueryAbsent() {
    // HasICQuery<uint32_t, v8::internal::ABSENT>,
    CheckIndexedInterceptorHasIC(
        None,
        Some(IndexHasICQueryAbsent),
        c"var result = 0;for (var i = 0; i < 1000; i++) {  if (i in o) ++result;}".as_ptr(),
        0,
    );
}

pub static register_IndexedInterceptorHasICQueryAbsent: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_IndexedInterceptorHasICQueryAbsent() {
    RegisterThreadedTest::ctor(
        register_IndexedInterceptorHasICQueryAbsent.p(),
        Some(TestIndexedInterceptorHasICQueryAbsent),
        c"IndexedInterceptorHasICQueryAbsent".as_ptr(),
    );
}

pub static register_test_IndexedInterceptorHasICQueryAbsent: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IndexedInterceptorHasICQueryAbsent() {
    CcTest::ctor(
        register_test_IndexedInterceptorHasICQueryAbsent.p(),
        Some(TestIndexedInterceptorHasICQueryAbsent),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"IndexedInterceptorHasICQueryAbsent".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_IndexedInterceptorHasICQueryAbsent.p());
}

pub unsafe fn TestIndexedInterceptorHasICQueryNone() {
    CheckIndexedInterceptorHasIC(
        None,
        Some(HasICQuery_u32_0),
        c"var result = 0;for (var i = 0; i < 1000; i++) {  if (i in o) ++result;}".as_ptr(),
        1000,
    );
}

pub static register_IndexedInterceptorHasICQueryNone: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_IndexedInterceptorHasICQueryNone() {
    RegisterThreadedTest::ctor(
        register_IndexedInterceptorHasICQueryNone.p(),
        Some(TestIndexedInterceptorHasICQueryNone),
        c"IndexedInterceptorHasICQueryNone".as_ptr(),
    );
}

pub static register_test_IndexedInterceptorHasICQueryNone: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IndexedInterceptorHasICQueryNone() {
    CcTest::ctor(
        register_test_IndexedInterceptorHasICQueryNone.p(),
        Some(TestIndexedInterceptorHasICQueryNone),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"IndexedInterceptorHasICQueryNone".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_IndexedInterceptorHasICQueryNone.p());
}

pub unsafe fn TestIndexedInterceptorHasICGetter() {
    CheckIndexedInterceptorHasIC(
        Some(IdentityIndexedPropertyGetter),
        None,
        c"var result = 0;for (var i = 0; i < 1000; i++) {  if (i in o) ++result;}".as_ptr(),
        1000,
    );
}

pub static register_IndexedInterceptorHasICGetter: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_IndexedInterceptorHasICGetter() {
    RegisterThreadedTest::ctor(
        register_IndexedInterceptorHasICGetter.p(),
        Some(TestIndexedInterceptorHasICGetter),
        c"IndexedInterceptorHasICGetter".as_ptr(),
    );
}

pub static register_test_IndexedInterceptorHasICGetter: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IndexedInterceptorHasICGetter() {
    CcTest::ctor(
        register_test_IndexedInterceptorHasICGetter.p(),
        Some(TestIndexedInterceptorHasICGetter),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"IndexedInterceptorHasICGetter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_IndexedInterceptorHasICGetter.p());
}

pub unsafe fn TestIndexedInterceptorHasICQueryGetter() {
    CheckIndexedInterceptorHasIC(
        Some(IdentityIndexedPropertyGetter),
        Some(HasICQuery_u32_64),
        c"var result = 0;for (var i = 0; i < 1000; i++) {  if (i in o) ++result;}".as_ptr(),
        0,
    );
}

pub static register_IndexedInterceptorHasICQueryGetter: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_IndexedInterceptorHasICQueryGetter() {
    RegisterThreadedTest::ctor(
        register_IndexedInterceptorHasICQueryGetter.p(),
        Some(TestIndexedInterceptorHasICQueryGetter),
        c"IndexedInterceptorHasICQueryGetter".as_ptr(),
    );
}

pub static register_test_IndexedInterceptorHasICQueryGetter: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IndexedInterceptorHasICQueryGetter() {
    CcTest::ctor(
        register_test_IndexedInterceptorHasICQueryGetter.p(),
        Some(TestIndexedInterceptorHasICQueryGetter),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"IndexedInterceptorHasICQueryGetter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_IndexedInterceptorHasICQueryGetter.p());
}

pub unsafe fn TestIndexedInterceptorHasICQueryToggle() {
    CheckIndexedInterceptorHasIC(
        Some(IdentityIndexedPropertyGetter),
        Some(HasICQueryToggle_u32),
        c"var result = 0;for (var i = 0; i < 1000; i++) {  if (i in o) ++result;}".as_ptr(),
        500,
    );
}

pub static register_IndexedInterceptorHasICQueryToggle: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_IndexedInterceptorHasICQueryToggle() {
    RegisterThreadedTest::ctor(
        register_IndexedInterceptorHasICQueryToggle.p(),
        Some(TestIndexedInterceptorHasICQueryToggle),
        c"IndexedInterceptorHasICQueryToggle".as_ptr(),
    );
}

pub static register_test_IndexedInterceptorHasICQueryToggle: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IndexedInterceptorHasICQueryToggle() {
    CcTest::ctor(
        register_test_IndexedInterceptorHasICQueryToggle.p(),
        Some(TestIndexedInterceptorHasICQueryToggle),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"IndexedInterceptorHasICQueryToggle".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_IndexedInterceptorHasICQueryToggle.p());
}

pub unsafe fn NoBlockGetterX(name: Local<Name>, p2: *const PropertyCallbackInfo<Value>) -> Intercepted {
    intercepted::kNo
}

pub unsafe fn NoBlockGetterX_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    NoBlockGetterX(rt::same_bytes(p0), p1)
}

pub unsafe fn NoBlockGetterI(index: u32, p2: *const PropertyCallbackInfo<Value>) -> Intercepted { intercepted::kNo }

pub unsafe fn PDeleter(name: Local<Name>, info: *const PropertyCallbackInfo<Boolean>) -> Intercepted {
    if !Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
        Local::<Name>::op_arrow(&raw const name) as *const Value,
        Isolate::GetCurrentContext(PropertyCallbackInfo::<Boolean>::GetIsolate::<
            { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
        >(info)),
        Local::<Value>::new_T_373::<String_>(v8_str(c"foo".as_ptr())),
    )) {
        return intercepted::kNo;
    }
    // Intercepted, but property deletion failed.
    ReturnValue::<Boolean>::Set_bool(
        &mut PropertyCallbackInfo::<Boolean>::GetReturnValue::<
            { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kReturnValueIndex },
        >(info),
        false,
    );
    intercepted::kYes
}

pub unsafe fn PDeleter_plain(p0: usize, p1: *const PropertyCallbackInfo<Boolean>) -> Intercepted {
    PDeleter(rt::same_bytes(p0), p1)
}

pub unsafe fn IDeleter(index: u32, info: *const PropertyCallbackInfo<Boolean>) -> Intercepted {
    if index != 2 {
        return intercepted::kNo;
    }
    // Intercepted, but property deletion failed.
    ReturnValue::<Boolean>::Set_bool(
        &mut PropertyCallbackInfo::<Boolean>::GetReturnValue::<
            { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kReturnValueIndex },
        >(info),
        false,
    );
    intercepted::kYes
}

pub unsafe fn TestDeleter() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const obj),
        &NamedPropertyHandlerConfiguration::new(
            Some(NoBlockGetterX_plain),
            None,
            None,
            Some(PDeleter_plain),
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
        Local::<ObjectTemplate>::op_arrow(&raw const obj),
        &IndexedPropertyHandlerConfiguration::new(
            Some(NoBlockGetterI),
            None,
            None,
            Some(IDeleter),
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"k".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const obj),
            LocalContext::local(context),
        ))),
    ));
    CompileRun(c"k.foo = 'foo';k.bar = 'bar';k[2] = 2;k[4] = 4;".as_ptr());
    rt::check!(
        Value::IsFalse(Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
            Local::<Script>::op_arrow(&v8_compile(c"delete k.foo".as_ptr())),
            LocalContext::local(context)
        )))),
        V8_Fatal,
        c"v8_compile(\"delete k.foo\") ->Run(context.local()) .ToLocalChecked() ->IsFalse()"
    );
    rt::check!(
        Value::IsTrue(Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
            Local::<Script>::op_arrow(&v8_compile(c"delete k.bar".as_ptr())),
            LocalContext::local(context)
        )))),
        V8_Fatal,
        c"v8_compile(\"delete k.bar\") ->Run(context.local()) .ToLocalChecked() ->IsTrue()"
    );
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(Local::<Script>::op_arrow(&v8_compile(c"k.foo".as_ptr())), LocalContext::local(context)))), LocalContext::local(context), Local::<Value>::new_T_373::<String_>(v8_str(c"foo".as_ptr())))), V8_Fatal, c"v8_compile(\"k.foo\") ->Run(context.local()) .ToLocalChecked() ->Equals(context.local(), v8_str(\"foo\")) .FromJust()");
    rt::check!(
        Value::IsUndefined(Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
            Local::<Script>::op_arrow(&v8_compile(c"k.bar".as_ptr())),
            LocalContext::local(context)
        )))),
        V8_Fatal,
        c"v8_compile(\"k.bar\") ->Run(context.local()) .ToLocalChecked() ->IsUndefined()"
    );
    rt::check!(
        Value::IsFalse(Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
            Local::<Script>::op_arrow(&v8_compile(c"delete k[2]".as_ptr())),
            LocalContext::local(context)
        )))),
        V8_Fatal,
        c"v8_compile(\"delete k[2]\") ->Run(context.local()) .ToLocalChecked() ->IsFalse()"
    );
    rt::check!(
        Value::IsTrue(Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
            Local::<Script>::op_arrow(&v8_compile(c"delete k[4]".as_ptr())),
            LocalContext::local(context)
        )))),
        V8_Fatal,
        c"v8_compile(\"delete k[4]\") ->Run(context.local()) .ToLocalChecked() ->IsTrue()"
    );
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(Local::<Script>::op_arrow(&v8_compile(c"k[2]".as_ptr())), LocalContext::local(context)))), LocalContext::local(context), Local::<Value>::new_T_373::<Number>(v8_num(2.0)))), V8_Fatal, c"v8_compile(\"k[2]\") ->Run(context.local()) .ToLocalChecked() ->Equals(context.local(), v8_num(2)) .FromJust()");
    rt::check!(
        Value::IsUndefined(Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
            Local::<Script>::op_arrow(&v8_compile(c"k[4]".as_ptr())),
            LocalContext::local(context)
        )))),
        V8_Fatal,
        c"v8_compile(\"k[4]\")->Run(context.local()).ToLocalChecked()->IsUndefined()"
    );
}

pub static register_Deleter: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_Deleter() {
    RegisterThreadedTest::ctor(register_Deleter.p(), Some(TestDeleter), c"Deleter".as_ptr());
}

pub static register_test_Deleter: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_Deleter() {
    CcTest::ctor(
        register_test_Deleter.p(),
        Some(TestDeleter),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"Deleter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_Deleter.p());
}

pub unsafe fn GetK(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    let context = Isolate::GetCurrentContext(PropertyCallbackInfo::<Value>::GetIsolate::<
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
    >(info));
    if Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
        Local::<Name>::op_arrow(&raw const name) as *const Value,
        context,
        Local::<Value>::new_T_373::<String_>(v8_str(c"foo".as_ptr())),
    )) || Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
        Local::<Name>::op_arrow(&raw const name) as *const Value,
        context,
        Local::<Value>::new_T_373::<String_>(v8_str(c"bar".as_ptr())),
    )) || Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
        Local::<Name>::op_arrow(&raw const name) as *const Value,
        context,
        Local::<Value>::new_T_373::<String_>(v8_str(c"baz".as_ptr())),
    )) {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::Fuzz();
        ReturnValue::<Value>::SetUndefined(&mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info));
        return intercepted::kYes;
    }
    intercepted::kNo
}

pub unsafe fn GetK_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    GetK(rt::same_bytes(p0), p1)
}

pub unsafe fn IndexedGetK(index: u32, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    if index == 0 || index == 1 {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::Fuzz();
        ReturnValue::<Value>::SetUndefined(&mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info));
        return intercepted::kYes;
    }
    intercepted::kNo
}

pub unsafe fn NamedEnum(info: *const PropertyCallbackInfo<Array>) {
    ApiTestFuzzer::Fuzz();
    let result = Array::New(
        PropertyCallbackInfo::<Array>::GetIsolate::<
            { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
        >(info),
        3,
    );
    let context = Isolate::GetCurrentContext(PropertyCallbackInfo::<Array>::GetIsolate::<
        { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
    >(info));
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Array>::op_arrow(&raw const result) as *mut Object,
            context,
            Local::<Value>::new_T_373::<Integer>(Integer::New(
                PropertyCallbackInfo::<Array>::GetIsolate::<
                    { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
                >(info),
                0
            )),
            Local::<Value>::new_T_373::<String_>(v8_str(c"foo".as_ptr()))
        )),
        V8_Fatal,
        c"result ->Set(context, v8::Integer::New(info.GetIsolate(), 0), v8_str(\"foo\")) .FromJust()"
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Array>::op_arrow(&raw const result) as *mut Object,
            context,
            Local::<Value>::new_T_373::<Integer>(Integer::New(
                PropertyCallbackInfo::<Array>::GetIsolate::<
                    { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
                >(info),
                1
            )),
            Local::<Value>::new_T_373::<String_>(v8_str(c"bar".as_ptr()))
        )),
        V8_Fatal,
        c"result ->Set(context, v8::Integer::New(info.GetIsolate(), 1), v8_str(\"bar\")) .FromJust()"
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Array>::op_arrow(&raw const result) as *mut Object,
            context,
            Local::<Value>::new_T_373::<Integer>(Integer::New(
                PropertyCallbackInfo::<Array>::GetIsolate::<
                    { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
                >(info),
                2
            )),
            Local::<Value>::new_T_373::<String_>(v8_str(c"baz".as_ptr()))
        )),
        V8_Fatal,
        c"result ->Set(context, v8::Integer::New(info.GetIsolate(), 2), v8_str(\"baz\")) .FromJust()"
    );
    ReturnValue::<Array>::Set_T::<Array>(
        &mut PropertyCallbackInfo::<Array>::GetReturnValue::<
            { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kReturnValueIndex },
        >(info),
        result,
    );
}

pub unsafe fn IndexedEnum(info: *const PropertyCallbackInfo<Array>) {
    ApiTestFuzzer::Fuzz();
    let result = Array::New(
        PropertyCallbackInfo::<Array>::GetIsolate::<
            { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
        >(info),
        2,
    );
    let context = Isolate::GetCurrentContext(PropertyCallbackInfo::<Array>::GetIsolate::<
        { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
    >(info));
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Array>::op_arrow(&raw const result) as *mut Object,
            context,
            Local::<Value>::new_T_373::<Integer>(Integer::New(
                PropertyCallbackInfo::<Array>::GetIsolate::<
                    { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
                >(info),
                0
            )),
            Local::<Value>::new_T_373::<String_>(v8_str(c"0".as_ptr()))
        )),
        V8_Fatal,
        c"result->Set(context, v8::Integer::New(info.GetIsolate(), 0), v8_str(\"0\")) .FromJust()"
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Array>::op_arrow(&raw const result) as *mut Object,
            context,
            Local::<Value>::new_T_373::<Integer>(Integer::New(
                PropertyCallbackInfo::<Array>::GetIsolate::<
                    { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
                >(info),
                1
            )),
            Local::<Value>::new_T_373::<String_>(v8_str(c"1".as_ptr()))
        )),
        V8_Fatal,
        c"result->Set(context, v8::Integer::New(info.GetIsolate(), 1), v8_str(\"1\")) .FromJust()"
    );
    ReturnValue::<Array>::Set_T::<Array>(
        &mut PropertyCallbackInfo::<Array>::GetReturnValue::<
            { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kReturnValueIndex },
        >(info),
        result,
    );
}

pub unsafe fn TestEnumerators() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const obj),
        &NamedPropertyHandlerConfiguration::new(
            Some(GetK_plain),
            None,
            None,
            None,
            Some(NamedEnum),
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
        Local::<ObjectTemplate>::op_arrow(&raw const obj),
        &IndexedPropertyHandlerConfiguration::new(
            Some(IndexedGetK),
            None,
            None,
            None,
            Some(IndexedEnum),
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"k".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const obj),
            LocalContext::local(context),
        ))),
    ));
    let result = CompileRun(c"k[10] = 0;k.a = 0;k[5] = 0;k.b = 0;k[4294967294] = 0;k.c = 0;k[4294967295] = 0;k.d = 0;k[140000] = 0;k.e = 0;k[30000000000] = 0;k.f = 0;var result = [];for (var prop in k) {  result.push(prop);}result".as_ptr()).v8_As_const_432_fa655::<Array>();
    // Check that we get all the property names returned including the
    // ones from the enumerators in the right order: indexed properties
    // in numerical order, indexed interceptor properties, named
    // properties in insertion order, named interceptor properties.
    // This order is not mandated by the spec, so this test is just
    // documenting our behavior.
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(17, Array::Length(Local::<Array>::op_arrow(&raw const result)));
    rt::check!(_cmp, V8_Fatal, c"17u == result->Length()");
    // Indexed properties.
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(Local::<String_>::op_arrow(&v8_str(c"5".as_ptr())) as *const Value, LocalContext::local(context), MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(Local::<Array>::op_arrow(&raw const result) as *mut Object, LocalContext::local(context), Local::<Value>::new_T_373::<Integer>(Integer::New(isolate, 0)))))), V8_Fatal, c"v8_str(\"5\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 0)) .ToLocalChecked()) .FromJust()");
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(Local::<String_>::op_arrow(&v8_str(c"10".as_ptr())) as *const Value, LocalContext::local(context), MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(Local::<Array>::op_arrow(&raw const result) as *mut Object, LocalContext::local(context), Local::<Value>::new_T_373::<Integer>(Integer::New(isolate, 1)))))), V8_Fatal, c"v8_str(\"10\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 1)) .ToLocalChecked()) .FromJust()");
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(Local::<String_>::op_arrow(&v8_str(c"140000".as_ptr())) as *const Value, LocalContext::local(context), MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(Local::<Array>::op_arrow(&raw const result) as *mut Object, LocalContext::local(context), Local::<Value>::new_T_373::<Integer>(Integer::New(isolate, 2)))))), V8_Fatal, c"v8_str(\"140000\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 2)) .ToLocalChecked()) .FromJust()");
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(Local::<String_>::op_arrow(&v8_str(c"4294967294".as_ptr())) as *const Value, LocalContext::local(context), MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(Local::<Array>::op_arrow(&raw const result) as *mut Object, LocalContext::local(context), Local::<Value>::new_T_373::<Integer>(Integer::New(isolate, 3)))))), V8_Fatal, c"v8_str(\"4294967294\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 3)) .ToLocalChecked()) .FromJust()");
    // Indexed Interceptor properties
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(Local::<String_>::op_arrow(&v8_str(c"0".as_ptr())) as *const Value, LocalContext::local(context), MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(Local::<Array>::op_arrow(&raw const result) as *mut Object, LocalContext::local(context), Local::<Value>::new_T_373::<Integer>(Integer::New(isolate, 4)))))), V8_Fatal, c"v8_str(\"0\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 4)) .ToLocalChecked()) .FromJust()");
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(Local::<String_>::op_arrow(&v8_str(c"1".as_ptr())) as *const Value, LocalContext::local(context), MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(Local::<Array>::op_arrow(&raw const result) as *mut Object, LocalContext::local(context), Local::<Value>::new_T_373::<Integer>(Integer::New(isolate, 5)))))), V8_Fatal, c"v8_str(\"1\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 5)) .ToLocalChecked()) .FromJust()");
    // Named properties in insertion order.
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(Local::<String_>::op_arrow(&v8_str(c"a".as_ptr())) as *const Value, LocalContext::local(context), MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(Local::<Array>::op_arrow(&raw const result) as *mut Object, LocalContext::local(context), Local::<Value>::new_T_373::<Integer>(Integer::New(isolate, 6)))))), V8_Fatal, c"v8_str(\"a\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 6)) .ToLocalChecked()) .FromJust()");
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(Local::<String_>::op_arrow(&v8_str(c"b".as_ptr())) as *const Value, LocalContext::local(context), MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(Local::<Array>::op_arrow(&raw const result) as *mut Object, LocalContext::local(context), Local::<Value>::new_T_373::<Integer>(Integer::New(isolate, 7)))))), V8_Fatal, c"v8_str(\"b\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 7)) .ToLocalChecked()) .FromJust()");
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(Local::<String_>::op_arrow(&v8_str(c"c".as_ptr())) as *const Value, LocalContext::local(context), MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(Local::<Array>::op_arrow(&raw const result) as *mut Object, LocalContext::local(context), Local::<Value>::new_T_373::<Integer>(Integer::New(isolate, 8)))))), V8_Fatal, c"v8_str(\"c\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 8)) .ToLocalChecked()) .FromJust()");
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(Local::<String_>::op_arrow(&v8_str(c"4294967295".as_ptr())) as *const Value, LocalContext::local(context), MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(Local::<Array>::op_arrow(&raw const result) as *mut Object, LocalContext::local(context), Local::<Value>::new_T_373::<Integer>(Integer::New(isolate, 9)))))), V8_Fatal, c"v8_str(\"4294967295\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 9)) .ToLocalChecked()) .FromJust()");
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(Local::<String_>::op_arrow(&v8_str(c"d".as_ptr())) as *const Value, LocalContext::local(context), MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(Local::<Array>::op_arrow(&raw const result) as *mut Object, LocalContext::local(context), Local::<Value>::new_T_373::<Integer>(Integer::New(isolate, 10)))))), V8_Fatal, c"v8_str(\"d\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 10)) .ToLocalChecked()) .FromJust()");
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(Local::<String_>::op_arrow(&v8_str(c"e".as_ptr())) as *const Value, LocalContext::local(context), MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(Local::<Array>::op_arrow(&raw const result) as *mut Object, LocalContext::local(context), Local::<Value>::new_T_373::<Integer>(Integer::New(isolate, 11)))))), V8_Fatal, c"v8_str(\"e\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 11)) .ToLocalChecked()) .FromJust()");
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(Local::<String_>::op_arrow(&v8_str(c"30000000000".as_ptr())) as *const Value, LocalContext::local(context), MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(Local::<Array>::op_arrow(&raw const result) as *mut Object, LocalContext::local(context), Local::<Value>::new_T_373::<Integer>(Integer::New(isolate, 12)))))), V8_Fatal, c"v8_str(\"30000000000\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 12)) .ToLocalChecked()) .FromJust()");
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(Local::<String_>::op_arrow(&v8_str(c"f".as_ptr())) as *const Value, LocalContext::local(context), MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(Local::<Array>::op_arrow(&raw const result) as *mut Object, LocalContext::local(context), Local::<Value>::new_T_373::<Integer>(Integer::New(isolate, 13)))))), V8_Fatal, c"v8_str(\"f\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 13)) .ToLocalChecked()) .FromJust()");
    // Named interceptor properties.
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(Local::<String_>::op_arrow(&v8_str(c"foo".as_ptr())) as *const Value, LocalContext::local(context), MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(Local::<Array>::op_arrow(&raw const result) as *mut Object, LocalContext::local(context), Local::<Value>::new_T_373::<Integer>(Integer::New(isolate, 14)))))), V8_Fatal, c"v8_str(\"foo\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 14)) .ToLocalChecked()) .FromJust()");
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(Local::<String_>::op_arrow(&v8_str(c"bar".as_ptr())) as *const Value, LocalContext::local(context), MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(Local::<Array>::op_arrow(&raw const result) as *mut Object, LocalContext::local(context), Local::<Value>::new_T_373::<Integer>(Integer::New(isolate, 15)))))), V8_Fatal, c"v8_str(\"bar\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 15)) .ToLocalChecked()) .FromJust()");
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(Local::<String_>::op_arrow(&v8_str(c"baz".as_ptr())) as *const Value, LocalContext::local(context), MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(Local::<Array>::op_arrow(&raw const result) as *mut Object, LocalContext::local(context), Local::<Value>::new_T_373::<Integer>(Integer::New(isolate, 16)))))), V8_Fatal, c"v8_str(\"baz\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 16)) .ToLocalChecked()) .FromJust()");
}

pub static register_Enumerators: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_Enumerators() {
    RegisterThreadedTest::ctor(register_Enumerators.p(), Some(TestEnumerators), c"Enumerators".as_ptr());
}

pub static register_test_Enumerators: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_Enumerators() {
    CcTest::ctor(
        register_test_Enumerators.p(),
        Some(TestEnumerators),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"Enumerators".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_Enumerators.p());
}

pub static call_ic_function_global: rt::Global<Global<Value>> = rt::Global::zeroed();

pub unsafe fn start_call_ic_function_global() {
    rt::at_exit!(call_ic_function_global.p());
}

pub static call_ic_function2_global: rt::Global<Global<Value>> = rt::Global::zeroed();

pub unsafe fn start_call_ic_function2_global() {
    rt::at_exit!(call_ic_function2_global.p());
}

pub static call_ic_function3_global: rt::Global<Global<Value>> = rt::Global::zeroed();

pub unsafe fn start_call_ic_function3_global() {
    rt::at_exit!(call_ic_function3_global.p());
}

pub unsafe fn InterceptorCallICGetter(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    ApiTestFuzzer::Fuzz();
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<String_>::op_arrow(&v8_str(c"x".as_ptr())) as *const Value,
            Isolate::GetCurrentContext(PropertyCallbackInfo::<Value>::GetIsolate::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            >(info)),
            Local::<Value>::new_T_373::<Name>(name)
        )),
        V8_Fatal,
        c"v8_str(\"x\") ->Equals(info.GetIsolate()->GetCurrentContext(), name) .FromJust()"
    );
    ReturnValue::<Value>::Set_Value(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        call_ic_function_global.p(),
    );
    intercepted::kYes
}

pub unsafe fn InterceptorCallICGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    InterceptorCallICGetter(rt::same_bytes(p0), p1)
}

/// This test should hit the call IC for the interceptor case.
pub unsafe fn TestInterceptorCallIC() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(InterceptorCallICGetter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"o".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    let call_ic_function = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&v8_compile(c"function f(x) { return x + 1; }; f".as_ptr())),
        LocalContext::local(context),
    ));
    PersistentBase::<Value>::v8_Reset_Isolate_ptr_T_465_379b9(
        call_ic_function_global.p() as *mut PersistentBase<Value>,
        isolate,
        &raw const call_ic_function,
    );
    let value = CompileRun(c"var result = 0;for (var i = 0; i < 1000; i++) {  result = o.x(41);}".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        42,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&raw const value),
            LocalContext::local(context),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"42 == value->Int32Value(context.local()).FromJust()");
    PersistentBase::<Value>::Reset(call_ic_function_global.p() as *mut PersistentBase<Value>);
}

pub static register_InterceptorCallIC: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorCallIC() {
    RegisterThreadedTest::ctor(
        register_InterceptorCallIC.p(),
        Some(TestInterceptorCallIC),
        c"InterceptorCallIC".as_ptr(),
    );
}

pub static register_test_InterceptorCallIC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorCallIC() {
    CcTest::ctor(
        register_test_InterceptorCallIC.p(),
        Some(TestInterceptorCallIC),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorCallIC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorCallIC.p());
}

/// This test checks that if interceptor doesn't provide
/// a value, we can fetch regular value.
pub unsafe fn TestInterceptorCallICSeesOthers() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(NoBlockGetterX_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"o".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    let value = CompileRun(
        c"o.x = function f(x) { return x + 1; };var result = 0;for (var i = 0; i < 7; i++) {  result = o.x(41);}"
            .as_ptr(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        42,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&raw const value),
            LocalContext::local(context),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"42 == value->Int32Value(context.local()).FromJust()");
}

pub static register_InterceptorCallICSeesOthers: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorCallICSeesOthers() {
    RegisterThreadedTest::ctor(
        register_InterceptorCallICSeesOthers.p(),
        Some(TestInterceptorCallICSeesOthers),
        c"InterceptorCallICSeesOthers".as_ptr(),
    );
}

pub static register_test_InterceptorCallICSeesOthers: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorCallICSeesOthers() {
    CcTest::ctor(
        register_test_InterceptorCallICSeesOthers.p(),
        Some(TestInterceptorCallICSeesOthers),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorCallICSeesOthers".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorCallICSeesOthers.p());
}

pub static call_ic_function4_global: rt::Global<Global<Value>> = rt::Global::zeroed();

pub unsafe fn start_call_ic_function4_global() {
    rt::at_exit!(call_ic_function4_global.p());
}

pub unsafe fn InterceptorCallICGetter4(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    ApiTestFuzzer::Fuzz();
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<String_>::op_arrow(&v8_str(c"x".as_ptr())) as *const Value,
            Isolate::GetCurrentContext(PropertyCallbackInfo::<Value>::GetIsolate::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            >(info)),
            Local::<Value>::new_T_373::<Name>(name)
        )),
        V8_Fatal,
        c"v8_str(\"x\") ->Equals(info.GetIsolate()->GetCurrentContext(), name) .FromJust()"
    );
    ReturnValue::<Value>::Set_Value(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        call_ic_function4_global.p(),
    );
    intercepted::kYes
}

pub unsafe fn InterceptorCallICGetter4_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    InterceptorCallICGetter4(rt::same_bytes(p0), p1)
}

/// This test checks that if interceptor provides a function,
/// even if we cached shadowed variant, interceptor's function
/// is invoked
pub unsafe fn TestInterceptorCallICCacheableNotNeeded() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(InterceptorCallICGetter4_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"o".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    let call_ic_function4 = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&v8_compile(c"function f(x) { return x - 1; }; f".as_ptr())),
        LocalContext::local(context),
    ));
    PersistentBase::<Value>::v8_Reset_Isolate_ptr_T_465_379b9(
        call_ic_function4_global.p() as *mut PersistentBase<Value>,
        isolate,
        &raw const call_ic_function4,
    );
    let value = CompileRun(c"Object.getPrototypeOf(o).x = function(x) { return x + 1; };var result = 0;for (var i = 0; i < 1000; i++) {  result = o.x(42);}".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        41,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&raw const value),
            LocalContext::local(context),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"41 == value->Int32Value(context.local()).FromJust()");
    PersistentBase::<Value>::Reset(call_ic_function4_global.p() as *mut PersistentBase<Value>);
}

pub static register_InterceptorCallICCacheableNotNeeded: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorCallICCacheableNotNeeded() {
    RegisterThreadedTest::ctor(
        register_InterceptorCallICCacheableNotNeeded.p(),
        Some(TestInterceptorCallICCacheableNotNeeded),
        c"InterceptorCallICCacheableNotNeeded".as_ptr(),
    );
}

pub static register_test_InterceptorCallICCacheableNotNeeded: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorCallICCacheableNotNeeded() {
    CcTest::ctor(
        register_test_InterceptorCallICCacheableNotNeeded.p(),
        Some(TestInterceptorCallICCacheableNotNeeded),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorCallICCacheableNotNeeded".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorCallICCacheableNotNeeded.p());
}

/// Test the case when we stored cacheable lookup into
/// a stub, but it got invalidated later on
pub unsafe fn TestInterceptorCallICInvalidatedCacheable() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(NoBlockGetterX_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"o".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    // Invoke it many times to compile a stub
    let value = CompileRun(c"proto1 = new Object();proto2 = new Object();o.__proto__ = proto1;proto1.__proto__ = proto2;proto2.y = function(x) { return x + 1; };for (var i = 0; i < 7; i++) {  o.y(42);}proto1.y = function(x) { return x - 1; };var result = 0;for (var i = 0; i < 7; i++) {  result += o.y(42);}".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        41 * 7,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&raw const value),
            LocalContext::local(context),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"41 * 7 == value->Int32Value(context.local()).FromJust()");
}

pub static register_InterceptorCallICInvalidatedCacheable: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorCallICInvalidatedCacheable() {
    RegisterThreadedTest::ctor(
        register_InterceptorCallICInvalidatedCacheable.p(),
        Some(TestInterceptorCallICInvalidatedCacheable),
        c"InterceptorCallICInvalidatedCacheable".as_ptr(),
    );
}

pub static register_test_InterceptorCallICInvalidatedCacheable: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorCallICInvalidatedCacheable() {
    CcTest::ctor(
        register_test_InterceptorCallICInvalidatedCacheable.p(),
        Some(TestInterceptorCallICInvalidatedCacheable),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorCallICInvalidatedCacheable".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorCallICInvalidatedCacheable.p());
}

/// This test checks that if interceptor doesn't provide a function,
/// cached constant function is used
pub unsafe fn TestInterceptorCallICConstantFunctionUsed() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(NoBlockGetterX_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"o".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    let value = CompileRun(c"function inc(x) { return x + 1; };inc(1);o.x = inc;var result = 0;for (var i = 0; i < 1000; i++) {  result = o.x(42);}".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        43,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&raw const value),
            LocalContext::local(context),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"43 == value->Int32Value(context.local()).FromJust()");
}

pub static register_InterceptorCallICConstantFunctionUsed: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorCallICConstantFunctionUsed() {
    RegisterThreadedTest::ctor(
        register_InterceptorCallICConstantFunctionUsed.p(),
        Some(TestInterceptorCallICConstantFunctionUsed),
        c"InterceptorCallICConstantFunctionUsed".as_ptr(),
    );
}

pub static register_test_InterceptorCallICConstantFunctionUsed: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorCallICConstantFunctionUsed() {
    CcTest::ctor(
        register_test_InterceptorCallICConstantFunctionUsed.p(),
        Some(TestInterceptorCallICConstantFunctionUsed),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorCallICConstantFunctionUsed".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorCallICConstantFunctionUsed.p());
}

pub static call_ic_function5_global: rt::Global<Global<Value>> = rt::Global::zeroed();

pub unsafe fn start_call_ic_function5_global() {
    rt::at_exit!(call_ic_function5_global.p());
}

pub unsafe fn InterceptorCallICGetter5(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    ApiTestFuzzer::Fuzz();
    let isolate = PropertyCallbackInfo::<Value>::GetIsolate::<
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    if Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
        Local::<String_>::op_arrow(&v8_str(c"x".as_ptr())) as *const Value,
        Isolate::GetCurrentContext(isolate),
        Local::<Value>::new_T_373::<Name>(name),
    )) {
        ReturnValue::<Value>::Set_Value(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            call_ic_function5_global.p(),
        );
        return intercepted::kYes;
    }
    intercepted::kNo
}

pub unsafe fn InterceptorCallICGetter5_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    InterceptorCallICGetter5(rt::same_bytes(p0), p1)
}

/// This test checks that if interceptor provides a function,
/// even if we cached constant function, interceptor's function
/// is invoked
pub unsafe fn TestInterceptorCallICConstantFunctionNotNeeded() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(InterceptorCallICGetter5_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"o".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    let call_ic_function5 = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&v8_compile(c"function f(x) { return x - 1; }; f".as_ptr())),
        LocalContext::local(context),
    ));
    PersistentBase::<Value>::v8_Reset_Isolate_ptr_T_465_379b9(
        call_ic_function5_global.p() as *mut PersistentBase<Value>,
        isolate,
        &raw const call_ic_function5,
    );
    let value = CompileRun(c"function inc(x) { return x + 1; };inc(1);o.x = inc;var result = 0;for (var i = 0; i < 1000; i++) {  result = o.x(42);}".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        41,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&raw const value),
            LocalContext::local(context),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"41 == value->Int32Value(context.local()).FromJust()");
    PersistentBase::<Value>::Reset(call_ic_function5_global.p() as *mut PersistentBase<Value>);
}

pub static register_InterceptorCallICConstantFunctionNotNeeded: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorCallICConstantFunctionNotNeeded() {
    RegisterThreadedTest::ctor(
        register_InterceptorCallICConstantFunctionNotNeeded.p(),
        Some(TestInterceptorCallICConstantFunctionNotNeeded),
        c"InterceptorCallICConstantFunctionNotNeeded".as_ptr(),
    );
}

pub static register_test_InterceptorCallICConstantFunctionNotNeeded: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorCallICConstantFunctionNotNeeded() {
    CcTest::ctor(
        register_test_InterceptorCallICConstantFunctionNotNeeded.p(),
        Some(TestInterceptorCallICConstantFunctionNotNeeded),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorCallICConstantFunctionNotNeeded".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorCallICConstantFunctionNotNeeded.p());
}

pub static call_ic_function6_global: rt::Global<Global<Value>> = rt::Global::zeroed();

pub unsafe fn start_call_ic_function6_global() {
    rt::at_exit!(call_ic_function6_global.p());
}

pub unsafe fn InterceptorCallICGetter6(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    ApiTestFuzzer::Fuzz();
    let isolate = PropertyCallbackInfo::<Value>::GetIsolate::<
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    if Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
        Local::<String_>::op_arrow(&v8_str(c"x".as_ptr())) as *const Value,
        Isolate::GetCurrentContext(isolate),
        Local::<Value>::new_T_373::<Name>(name),
    )) {
        ReturnValue::<Value>::Set_Value(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            call_ic_function6_global.p(),
        );
        return intercepted::kYes;
    }
    intercepted::kNo
}

pub unsafe fn InterceptorCallICGetter6_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    InterceptorCallICGetter6(rt::same_bytes(p0), p1)
}

/// Same test as above, except the code is wrapped in a function
/// to test the optimized compiler.
pub unsafe fn TestInterceptorCallICConstantFunctionNotNeededWrapped() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(InterceptorCallICGetter6_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"o".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    let call_ic_function6 = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&v8_compile(c"function f(x) { return x - 1; }; f".as_ptr())),
        LocalContext::local(context),
    ));
    PersistentBase::<Value>::v8_Reset_Isolate_ptr_T_465_379b9(
        call_ic_function6_global.p() as *mut PersistentBase<Value>,
        isolate,
        &raw const call_ic_function6,
    );
    let value = CompileRun(c"function inc(x) { return x + 1; };inc(1);o.x = inc;function test() {  var result = 0;  for (var i = 0; i < 1000; i++) {    result = o.x(42);  }  return result;};%PrepareFunctionForOptimization(test);test();test();test();%OptimizeFunctionOnNextCall(test);test()".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        41,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&raw const value),
            LocalContext::local(context),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"41 == value->Int32Value(context.local()).FromJust()");
    PersistentBase::<Value>::Reset(call_ic_function6_global.p() as *mut PersistentBase<Value>);
}

pub static register_InterceptorCallICConstantFunctionNotNeededWrapped: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_InterceptorCallICConstantFunctionNotNeededWrapped() {
    RegisterThreadedTest::ctor(
        register_InterceptorCallICConstantFunctionNotNeededWrapped.p(),
        Some(TestInterceptorCallICConstantFunctionNotNeededWrapped),
        c"InterceptorCallICConstantFunctionNotNeededWrapped".as_ptr(),
    );
}

pub static register_test_InterceptorCallICConstantFunctionNotNeededWrapped: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorCallICConstantFunctionNotNeededWrapped() {
    CcTest::ctor(
        register_test_InterceptorCallICConstantFunctionNotNeededWrapped.p(),
        Some(TestInterceptorCallICConstantFunctionNotNeededWrapped),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorCallICConstantFunctionNotNeededWrapped".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorCallICConstantFunctionNotNeededWrapped.p());
}

/// Test the case when we stored constant function into
/// a stub, but it got invalidated later on
pub unsafe fn TestInterceptorCallICInvalidatedConstantFunction() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(NoBlockGetterX_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"o".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    // Invoke it many times to compile a stub
    let value = CompileRun(c"function inc(x) { return x + 1; };inc(1);proto1 = new Object();proto2 = new Object();o.__proto__ = proto1;proto1.__proto__ = proto2;proto2.y = inc;for (var i = 0; i < 7; i++) {  o.y(42);}proto1.y = function(x) { return x - 1; };var result = 0;for (var i = 0; i < 7; i++) {  result += o.y(42);}".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        41 * 7,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&raw const value),
            LocalContext::local(context),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"41 * 7 == value->Int32Value(context.local()).FromJust()");
}

pub static register_InterceptorCallICInvalidatedConstantFunction: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_InterceptorCallICInvalidatedConstantFunction() {
    RegisterThreadedTest::ctor(
        register_InterceptorCallICInvalidatedConstantFunction.p(),
        Some(TestInterceptorCallICInvalidatedConstantFunction),
        c"InterceptorCallICInvalidatedConstantFunction".as_ptr(),
    );
}

pub static register_test_InterceptorCallICInvalidatedConstantFunction: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorCallICInvalidatedConstantFunction() {
    CcTest::ctor(
        register_test_InterceptorCallICInvalidatedConstantFunction.p(),
        Some(TestInterceptorCallICInvalidatedConstantFunction),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorCallICInvalidatedConstantFunction".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorCallICInvalidatedConstantFunction.p());
}

/// Test the case when we stored constant function into
/// a stub, but it got invalidated later on due to override on
/// global object which is between interceptor and constant function' holders.
pub unsafe fn TestInterceptorCallICInvalidatedConstantFunctionViaGlobal() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(NoBlockGetterX_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"o".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    // Invoke it many times to compile a stub
    let value = CompileRun(c"function inc(x) { return x + 1; };inc(1);o.__proto__ = this;this.__proto__.y = inc;for (var i = 0; i < 7; i++) {  if (o.y(42) != 43) throw 'oops: ' + o.y(42);}this.y = function(x) { return x - 1; };var result = 0;for (var i = 0; i < 7; i++) {  result += o.y(42);}".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        41 * 7,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&raw const value),
            LocalContext::local(context),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"41 * 7 == value->Int32Value(context.local()).FromJust()");
}

pub static register_InterceptorCallICInvalidatedConstantFunctionViaGlobal: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_InterceptorCallICInvalidatedConstantFunctionViaGlobal() {
    RegisterThreadedTest::ctor(
        register_InterceptorCallICInvalidatedConstantFunctionViaGlobal.p(),
        Some(TestInterceptorCallICInvalidatedConstantFunctionViaGlobal),
        c"InterceptorCallICInvalidatedConstantFunctionViaGlobal".as_ptr(),
    );
}

pub static register_test_InterceptorCallICInvalidatedConstantFunctionViaGlobal: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorCallICInvalidatedConstantFunctionViaGlobal() {
    CcTest::ctor(
        register_test_InterceptorCallICInvalidatedConstantFunctionViaGlobal.p(),
        Some(TestInterceptorCallICInvalidatedConstantFunctionViaGlobal),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorCallICInvalidatedConstantFunctionViaGlobal".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorCallICInvalidatedConstantFunctionViaGlobal.p());
}

/// Test the case when actual function to call sits on global object.
pub unsafe fn TestInterceptorCallICCachedFromGlobal() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ_o = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const templ_o),
        &NamedPropertyHandlerConfiguration::new(
            Some(NoBlockGetterX_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"o".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ_o),
            LocalContext::local(context),
        ))),
    ));
    // Now it should be ICed and keep a reference to parseFloat.
    let value = CompileRun(c"try {  o.__proto__ = this;  for (var i = 0; i < 10; i++) {    var v = o.parseFloat('239');    if (v != 239) throw v;  }  var result = 0;  for (var i = 0; i < 10; i++) {    result += o.parseFloat('239');  }  result} catch(e) {  e};".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        239 * 10,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&raw const value),
            LocalContext::local(context),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"239 * 10 == value->Int32Value(context.local()).FromJust()");
}

pub static register_InterceptorCallICCachedFromGlobal: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorCallICCachedFromGlobal() {
    RegisterThreadedTest::ctor(
        register_InterceptorCallICCachedFromGlobal.p(),
        Some(TestInterceptorCallICCachedFromGlobal),
        c"InterceptorCallICCachedFromGlobal".as_ptr(),
    );
}

pub static register_test_InterceptorCallICCachedFromGlobal: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorCallICCachedFromGlobal() {
    CcTest::ctor(
        register_test_InterceptorCallICCachedFromGlobal.p(),
        Some(TestInterceptorCallICCachedFromGlobal),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorCallICCachedFromGlobal".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorCallICCachedFromGlobal.p());
}

pub static keyed_call_ic_function_global: rt::Global<Global<Value>> = rt::Global::zeroed();

pub unsafe fn start_keyed_call_ic_function_global() {
    rt::at_exit!(keyed_call_ic_function_global.p());
}

pub unsafe fn InterceptorKeyedCallICGetter(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    ApiTestFuzzer::Fuzz();
    if Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
        Local::<String_>::op_arrow(&v8_str(c"x".as_ptr())) as *const Value,
        Isolate::GetCurrentContext(PropertyCallbackInfo::<Value>::GetIsolate::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info)),
        Local::<Value>::new_T_373::<Name>(name),
    )) {
        ReturnValue::<Value>::Set_Value(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            keyed_call_ic_function_global.p(),
        );
        return intercepted::kYes;
    }
    intercepted::kNo
}

pub unsafe fn InterceptorKeyedCallICGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    InterceptorKeyedCallICGetter(rt::same_bytes(p0), p1)
}

/// Test the case when we stored cacheable lookup into
/// a stub, but the function name changed (to another cacheable function).
pub unsafe fn TestInterceptorKeyedCallICKeyChange1() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(NoBlockGetterX_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"o".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    CompileRun(c"proto = new Object();proto.y = function(x) { return x + 1; };proto.z = function(x) { return x - 1; };o.__proto__ = proto;var result = 0;var method = 'y';for (var i = 0; i < 10; i++) {  if (i == 5) { method = 'z'; };  result += o[method](41);}".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        42 * 5 + 40 * 5,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
                LocalContext::local(context),
                Local::<Value>::new_T_373::<String_>(v8_str(c"result".as_ptr())),
            ))),
            LocalContext::local(context),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"42 * 5 + 40 * 5 == context->Global() ->Get(context.local(), v8_str(\"result\")) .ToLocalChecked() ->Int32Value(context.local()) .FromJust()");
}

pub static register_InterceptorKeyedCallICKeyChange1: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorKeyedCallICKeyChange1() {
    RegisterThreadedTest::ctor(
        register_InterceptorKeyedCallICKeyChange1.p(),
        Some(TestInterceptorKeyedCallICKeyChange1),
        c"InterceptorKeyedCallICKeyChange1".as_ptr(),
    );
}

pub static register_test_InterceptorKeyedCallICKeyChange1: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorKeyedCallICKeyChange1() {
    CcTest::ctor(
        register_test_InterceptorKeyedCallICKeyChange1.p(),
        Some(TestInterceptorKeyedCallICKeyChange1),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorKeyedCallICKeyChange1".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorKeyedCallICKeyChange1.p());
}

/// Test the case when we stored cacheable lookup into
/// a stub, but the function name changed (and the new function is present
/// both before and after the interceptor in the prototype chain).
pub unsafe fn TestInterceptorKeyedCallICKeyChange2() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(InterceptorKeyedCallICGetter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"proto1".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    let keyed_call_ic_function = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&v8_compile(c"function f(x) { return x - 1; }; f".as_ptr())),
        LocalContext::local(context),
    ));
    PersistentBase::<Value>::v8_Reset_Isolate_ptr_T_465_379b9(
        keyed_call_ic_function_global.p() as *mut PersistentBase<Value>,
        isolate,
        &raw const keyed_call_ic_function,
    );
    CompileRun(c"o = new Object();proto2 = new Object();o.y = function(x) { return x + 1; };proto2.y = function(x) { return x + 2; };o.__proto__ = proto1;proto1.__proto__ = proto2;var result = 0;var method = 'x';for (var i = 0; i < 10; i++) {  if (i == 5) { method = 'y'; };  result += o[method](41);}".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        42 * 5 + 40 * 5,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
                LocalContext::local(context),
                Local::<Value>::new_T_373::<String_>(v8_str(c"result".as_ptr())),
            ))),
            LocalContext::local(context),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"42 * 5 + 40 * 5 == context->Global() ->Get(context.local(), v8_str(\"result\")) .ToLocalChecked() ->Int32Value(context.local()) .FromJust()");
    PersistentBase::<Value>::Reset(keyed_call_ic_function_global.p() as *mut PersistentBase<Value>);
}

pub static register_InterceptorKeyedCallICKeyChange2: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorKeyedCallICKeyChange2() {
    RegisterThreadedTest::ctor(
        register_InterceptorKeyedCallICKeyChange2.p(),
        Some(TestInterceptorKeyedCallICKeyChange2),
        c"InterceptorKeyedCallICKeyChange2".as_ptr(),
    );
}

pub static register_test_InterceptorKeyedCallICKeyChange2: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorKeyedCallICKeyChange2() {
    CcTest::ctor(
        register_test_InterceptorKeyedCallICKeyChange2.p(),
        Some(TestInterceptorKeyedCallICKeyChange2),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorKeyedCallICKeyChange2".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorKeyedCallICKeyChange2.p());
}

/// Same as InterceptorKeyedCallICKeyChange1 only the cacheable function sit
/// on the global object.
pub unsafe fn TestInterceptorKeyedCallICKeyChangeOnGlobal() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(NoBlockGetterX_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"o".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    CompileRun(c"function inc(x) { return x + 1; };inc(1);function dec(x) { return x - 1; };dec(1);o.__proto__ = this;this.__proto__.x = inc;this.__proto__.y = dec;var result = 0;var method = 'x';for (var i = 0; i < 10; i++) {  if (i == 5) { method = 'y'; };  result += o[method](41);}".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        42 * 5 + 40 * 5,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
                LocalContext::local(context),
                Local::<Value>::new_T_373::<String_>(v8_str(c"result".as_ptr())),
            ))),
            LocalContext::local(context),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"42 * 5 + 40 * 5 == context->Global() ->Get(context.local(), v8_str(\"result\")) .ToLocalChecked() ->Int32Value(context.local()) .FromJust()");
}

pub static register_InterceptorKeyedCallICKeyChangeOnGlobal: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorKeyedCallICKeyChangeOnGlobal() {
    RegisterThreadedTest::ctor(
        register_InterceptorKeyedCallICKeyChangeOnGlobal.p(),
        Some(TestInterceptorKeyedCallICKeyChangeOnGlobal),
        c"InterceptorKeyedCallICKeyChangeOnGlobal".as_ptr(),
    );
}

pub static register_test_InterceptorKeyedCallICKeyChangeOnGlobal: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorKeyedCallICKeyChangeOnGlobal() {
    CcTest::ctor(
        register_test_InterceptorKeyedCallICKeyChangeOnGlobal.p(),
        Some(TestInterceptorKeyedCallICKeyChangeOnGlobal),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorKeyedCallICKeyChangeOnGlobal".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorKeyedCallICKeyChangeOnGlobal.p());
}

/// Test the case when actual function to call sits on global object.
pub unsafe fn TestInterceptorKeyedCallICFromGlobal() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ_o = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const templ_o),
        &NamedPropertyHandlerConfiguration::new(
            Some(NoBlockGetterX_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"o".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ_o),
            LocalContext::local(context),
        ))),
    ));
    CompileRun(c"function len(x) { return x.length; };o.__proto__ = this;var m = 'parseFloat';var result = 0;for (var i = 0; i < 10; i++) {  if (i == 5) {    m = 'len';    saved_result = result;  };  result = o[m]('239');}".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        3,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
                LocalContext::local(context),
                Local::<Value>::new_T_373::<String_>(v8_str(c"result".as_ptr())),
            ))),
            LocalContext::local(context),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"3 == context->Global() ->Get(context.local(), v8_str(\"result\")) .ToLocalChecked() ->Int32Value(context.local()) .FromJust()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        239,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
                LocalContext::local(context),
                Local::<Value>::new_T_373::<String_>(v8_str(c"saved_result".as_ptr())),
            ))),
            LocalContext::local(context),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"239 == context->Global() ->Get(context.local(), v8_str(\"saved_result\")) .ToLocalChecked() ->Int32Value(context.local()) .FromJust()");
}

pub static register_InterceptorKeyedCallICFromGlobal: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorKeyedCallICFromGlobal() {
    RegisterThreadedTest::ctor(
        register_InterceptorKeyedCallICFromGlobal.p(),
        Some(TestInterceptorKeyedCallICFromGlobal),
        c"InterceptorKeyedCallICFromGlobal".as_ptr(),
    );
}

pub static register_test_InterceptorKeyedCallICFromGlobal: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorKeyedCallICFromGlobal() {
    CcTest::ctor(
        register_test_InterceptorKeyedCallICFromGlobal.p(),
        Some(TestInterceptorKeyedCallICFromGlobal),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorKeyedCallICFromGlobal".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorKeyedCallICFromGlobal.p());
}

/// Test the map transition before the interceptor.
pub unsafe fn TestInterceptorKeyedCallICMapChangeBefore() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ_o = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const templ_o),
        &NamedPropertyHandlerConfiguration::new(
            Some(NoBlockGetterX_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"proto".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ_o),
            LocalContext::local(context),
        ))),
    ));
    CompileRun(c"var o = new Object();o.__proto__ = proto;o.method = function(x) { return x + 1; };var m = 'method';var result = 0;for (var i = 0; i < 10; i++) {  if (i == 5) { o.method = function(x) { return x - 1; }; };  result += o[m](41);}".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        42 * 5 + 40 * 5,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
                LocalContext::local(context),
                Local::<Value>::new_T_373::<String_>(v8_str(c"result".as_ptr())),
            ))),
            LocalContext::local(context),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"42 * 5 + 40 * 5 == context->Global() ->Get(context.local(), v8_str(\"result\")) .ToLocalChecked() ->Int32Value(context.local()) .FromJust()");
}

pub static register_InterceptorKeyedCallICMapChangeBefore: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorKeyedCallICMapChangeBefore() {
    RegisterThreadedTest::ctor(
        register_InterceptorKeyedCallICMapChangeBefore.p(),
        Some(TestInterceptorKeyedCallICMapChangeBefore),
        c"InterceptorKeyedCallICMapChangeBefore".as_ptr(),
    );
}

pub static register_test_InterceptorKeyedCallICMapChangeBefore: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorKeyedCallICMapChangeBefore() {
    CcTest::ctor(
        register_test_InterceptorKeyedCallICMapChangeBefore.p(),
        Some(TestInterceptorKeyedCallICMapChangeBefore),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorKeyedCallICMapChangeBefore".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorKeyedCallICMapChangeBefore.p());
}

/// Test the map transition after the interceptor.
pub unsafe fn TestInterceptorKeyedCallICMapChangeAfter() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ_o = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const templ_o),
        &NamedPropertyHandlerConfiguration::new(
            Some(NoBlockGetterX_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"o".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ_o),
            LocalContext::local(context),
        ))),
    ));
    CompileRun(c"var proto = new Object();o.__proto__ = proto;proto.method = function(x) { return x + 1; };var m = 'method';var result = 0;for (var i = 0; i < 10; i++) {  if (i == 5) { proto.method = function(x) { return x - 1; }; };  result += o[m](41);}".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        42 * 5 + 40 * 5,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
                LocalContext::local(context),
                Local::<Value>::new_T_373::<String_>(v8_str(c"result".as_ptr())),
            ))),
            LocalContext::local(context),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"42 * 5 + 40 * 5 == context->Global() ->Get(context.local(), v8_str(\"result\")) .ToLocalChecked() ->Int32Value(context.local()) .FromJust()");
}

pub static register_InterceptorKeyedCallICMapChangeAfter: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorKeyedCallICMapChangeAfter() {
    RegisterThreadedTest::ctor(
        register_InterceptorKeyedCallICMapChangeAfter.p(),
        Some(TestInterceptorKeyedCallICMapChangeAfter),
        c"InterceptorKeyedCallICMapChangeAfter".as_ptr(),
    );
}

pub static register_test_InterceptorKeyedCallICMapChangeAfter: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorKeyedCallICMapChangeAfter() {
    CcTest::ctor(
        register_test_InterceptorKeyedCallICMapChangeAfter.p(),
        Some(TestInterceptorKeyedCallICMapChangeAfter),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorKeyedCallICMapChangeAfter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorKeyedCallICMapChangeAfter.p());
}

pub static interceptor_call_count: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn InterceptorICRefErrorGetter(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    if !*is_bootstrapping.p()
        && Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<String_>::op_arrow(&v8_str(c"x".as_ptr())) as *const Value,
            Isolate::GetCurrentContext(PropertyCallbackInfo::<Value>::GetIsolate::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            >(info)),
            Local::<Value>::new_T_373::<Name>(name),
        ))
        && {
            let v_2 = *interceptor_call_count.p();
            *interceptor_call_count.p() = v_2.wrapping_add(1);
            v_2
        } < 20
    {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::Fuzz();
        ReturnValue::<Value>::Set_Value(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            call_ic_function2_global.p(),
        );
        return intercepted::kYes;
    }
    intercepted::kNo
}

pub unsafe fn InterceptorICRefErrorGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    InterceptorICRefErrorGetter(rt::same_bytes(p0), p1)
}

/// This test should hit load and call ICs for the interceptor case.
/// Once in a while, the interceptor will reply that a property was not
/// found in which case we should get a reference error.
pub unsafe fn TestInterceptorICReferenceErrors() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(InterceptorICRefErrorGetter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    *is_bootstrapping.p() = true;
    rt::local!(context, LocalContext);
    LocalContext::ctor(context, std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new());
    let _context = rt::guard(context);
    *is_bootstrapping.p() = false;
    let call_ic_function2 = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&v8_compile(c"function h(x) { return x; }; h".as_ptr())),
        LocalContext::local(context),
    ));
    PersistentBase::<Value>::v8_Reset_Isolate_ptr_T_465_379b9(
        call_ic_function2_global.p() as *mut PersistentBase<Value>,
        isolate,
        &raw const call_ic_function2,
    );
    let mut value = CompileRun(c"function f() {  for (var i = 0; i < 1000; i++) {    try { x; } catch(e) { return true; }  }  return false;};f();".as_ptr());
    rt::check!(
        Value::BooleanValue(Local::<Value>::op_arrow(&raw const value), isolate),
        V8_Fatal,
        c"value->BooleanValue(isolate)"
    );
    *interceptor_call_count.p() = 0;
    value = CompileRun(c"function g() {  for (var i = 0; i < 1000; i++) {    try { x(42); } catch(e) { return true; }  }  return false;};g();".as_ptr());
    rt::check!(
        Value::BooleanValue(Local::<Value>::op_arrow(&raw const value), isolate),
        V8_Fatal,
        c"value->BooleanValue(isolate)"
    );
    PersistentBase::<Value>::Reset(call_ic_function2_global.p() as *mut PersistentBase<Value>);
}

pub static register_InterceptorICReferenceErrors: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorICReferenceErrors() {
    RegisterThreadedTest::ctor(
        register_InterceptorICReferenceErrors.p(),
        Some(TestInterceptorICReferenceErrors),
        c"InterceptorICReferenceErrors".as_ptr(),
    );
}

pub static register_test_InterceptorICReferenceErrors: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorICReferenceErrors() {
    CcTest::ctor(
        register_test_InterceptorICReferenceErrors.p(),
        Some(TestInterceptorICReferenceErrors),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorICReferenceErrors".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorICReferenceErrors.p());
}

pub static interceptor_ic_exception_get_count: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn InterceptorICExceptionGetter(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    if *is_bootstrapping.p() {
        return intercepted::kNo;
    }
    if Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
        Local::<String_>::op_arrow(&v8_str(c"x".as_ptr())) as *const Value,
        Isolate::GetCurrentContext(PropertyCallbackInfo::<Value>::GetIsolate::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info)),
        Local::<Value>::new_T_373::<Name>(name),
    )) && {
        *interceptor_ic_exception_get_count.p() = (*interceptor_ic_exception_get_count.p()).wrapping_add(1);
        *interceptor_ic_exception_get_count.p()
    } < 20
    {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::Fuzz();
        ReturnValue::<Value>::Set_Value(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            call_ic_function3_global.p(),
        );
    }
    if *interceptor_ic_exception_get_count.p() == 20 {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::Fuzz();
        Isolate::ThrowException(
            PropertyCallbackInfo::<Value>::GetIsolate::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            Local::<Value>::new_T_373::<Number>(v8_num(42.0)),
        );
        return intercepted::kYes;
    }
    intercepted::kNo
}

pub unsafe fn InterceptorICExceptionGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    InterceptorICExceptionGetter(rt::same_bytes(p0), p1)
}

/// Test interceptor load/call IC where the interceptor throws an
/// exception once in a while.
pub unsafe fn TestInterceptorICGetterExceptions() {
    *interceptor_ic_exception_get_count.p() = 0;
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(InterceptorICExceptionGetter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    *is_bootstrapping.p() = true;
    rt::local!(context, LocalContext);
    LocalContext::ctor(context, std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new());
    let _context = rt::guard(context);
    *is_bootstrapping.p() = false;
    let call_ic_function3 = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&v8_compile(c"function h(x) { return x; }; h".as_ptr())),
        LocalContext::local(context),
    ));
    PersistentBase::<Value>::v8_Reset_Isolate_ptr_T_465_379b9(
        call_ic_function3_global.p() as *mut PersistentBase<Value>,
        isolate,
        &raw const call_ic_function3,
    );
    let mut value = CompileRun(c"function f() {  for (var i = 0; i < 100; i++) {    try { x; } catch(e) { return true; }  }  return false;};f();".as_ptr());
    rt::check!(
        Value::BooleanValue(Local::<Value>::op_arrow(&raw const value), isolate),
        V8_Fatal,
        c"value->BooleanValue(isolate)"
    );
    *interceptor_ic_exception_get_count.p() = 0;
    value = CompileRun(c"function f() {  for (var i = 0; i < 100; i++) {    try { x(42); } catch(e) { return true; }  }  return false;};f();".as_ptr());
    rt::check!(
        Value::BooleanValue(Local::<Value>::op_arrow(&raw const value), isolate),
        V8_Fatal,
        c"value->BooleanValue(isolate)"
    );
    PersistentBase::<Value>::Reset(call_ic_function3_global.p() as *mut PersistentBase<Value>);
}

pub static register_InterceptorICGetterExceptions: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorICGetterExceptions() {
    RegisterThreadedTest::ctor(
        register_InterceptorICGetterExceptions.p(),
        Some(TestInterceptorICGetterExceptions),
        c"InterceptorICGetterExceptions".as_ptr(),
    );
}

pub static register_test_InterceptorICGetterExceptions: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorICGetterExceptions() {
    CcTest::ctor(
        register_test_InterceptorICGetterExceptions.p(),
        Some(TestInterceptorICGetterExceptions),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorICGetterExceptions".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorICGetterExceptions.p());
}

pub static interceptor_ic_exception_set_count: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn InterceptorICExceptionSetter(
    key: Local<Name>,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    *interceptor_ic_exception_set_count.p() = (*interceptor_ic_exception_set_count.p()).wrapping_add(1);
    if *interceptor_ic_exception_set_count.p() > 20 {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::Fuzz();
        Isolate::ThrowException(
            PropertyCallbackInfo::<Boolean>::GetIsolate::<
                { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
            >(info),
            Local::<Value>::new_T_373::<Number>(v8_num(42.0)),
        );
        return intercepted::kYes;
    }
    intercepted::kNo
}

pub unsafe fn InterceptorICExceptionSetter_plain(
    p0: usize,
    p1: usize,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    InterceptorICExceptionSetter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

/// Test interceptor store IC where the interceptor throws an exception
/// once in a while.
pub unsafe fn TestInterceptorICSetterExceptions() {
    *interceptor_ic_exception_set_count.p() = 0;
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            None,
            Some(InterceptorICExceptionSetter_plain),
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(context, std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new());
    let _context = rt::guard(context);
    let value = CompileRun(c"function f() {  for (var i = 0; i < 100; i++) {    try { x = 42; } catch(e) { return true; }  }  return false;};f();".as_ptr());
    rt::check!(
        Value::BooleanValue(Local::<Value>::op_arrow(&raw const value), isolate),
        V8_Fatal,
        c"value->BooleanValue(isolate)"
    );
}

pub static register_InterceptorICSetterExceptions: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_InterceptorICSetterExceptions() {
    RegisterThreadedTest::ctor(
        register_InterceptorICSetterExceptions.p(),
        Some(TestInterceptorICSetterExceptions),
        c"InterceptorICSetterExceptions".as_ptr(),
    );
}

pub static register_test_InterceptorICSetterExceptions: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InterceptorICSetterExceptions() {
    CcTest::ctor(
        register_test_InterceptorICSetterExceptions.p(),
        Some(TestInterceptorICSetterExceptions),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorICSetterExceptions".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InterceptorICSetterExceptions.p());
}

/// Test that we ignore null interceptors.
pub unsafe fn TestNullNamedInterceptor() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            None,
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
        CcTest::isolate(),
        c"x".as_ptr(),
        Local::<Data>::new_T_373::<Number>(v8_num(42.0)),
        None_,
    );
    let obj = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        LocalContext::local(context),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(obj),
    ));
    let value = CompileRun(c"obj.x".as_ptr());
    rt::check!(Value::IsInt32(Local::<Value>::op_arrow(&raw const value)), V8_Fatal, c"value->IsInt32()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        42,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&raw const value),
            LocalContext::local(context),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"42 == value->Int32Value(context.local()).FromJust()");
}

pub static register_NullNamedInterceptor: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_NullNamedInterceptor() {
    RegisterThreadedTest::ctor(
        register_NullNamedInterceptor.p(),
        Some(TestNullNamedInterceptor),
        c"NullNamedInterceptor".as_ptr(),
    );
}

pub static register_test_NullNamedInterceptor: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NullNamedInterceptor() {
    CcTest::ctor(
        register_test_NullNamedInterceptor.p(),
        Some(TestNullNamedInterceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"NullNamedInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_NullNamedInterceptor.p());
}

/// Test that we ignore null interceptors.
pub unsafe fn TestNullIndexedInterceptor() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        &IndexedPropertyHandlerConfiguration::new(
            None,
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
        CcTest::isolate(),
        c"42".as_ptr(),
        Local::<Data>::new_T_373::<Number>(v8_num(42.0)),
        None_,
    );
    let obj = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        LocalContext::local(context),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(obj),
    ));
    let value = CompileRun(c"obj[42]".as_ptr());
    rt::check!(Value::IsInt32(Local::<Value>::op_arrow(&raw const value)), V8_Fatal, c"value->IsInt32()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        42,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&raw const value),
            LocalContext::local(context),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"42 == value->Int32Value(context.local()).FromJust()");
}

pub static register_NullIndexedInterceptor: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_NullIndexedInterceptor() {
    RegisterThreadedTest::ctor(
        register_NullIndexedInterceptor.p(),
        Some(TestNullIndexedInterceptor),
        c"NullIndexedInterceptor".as_ptr(),
    );
}

pub static register_test_NullIndexedInterceptor: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NullIndexedInterceptor() {
    CcTest::ctor(
        register_test_NullIndexedInterceptor.p(),
        Some(TestNullIndexedInterceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"NullIndexedInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_NullIndexedInterceptor.p());
}

pub unsafe fn TestNamedPropertyHandlerGetterAttributes() {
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
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::new(
            Some(InterceptorLoadXICGetter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
            Local::<Function>::op_arrow(&MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    ExpectTrue(c"obj.x === 42".as_ptr());
    ExpectTrue(c"!obj.propertyIsEnumerable('x')".as_ptr());
}

pub static register_NamedPropertyHandlerGetterAttributes: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_NamedPropertyHandlerGetterAttributes() {
    RegisterThreadedTest::ctor(
        register_NamedPropertyHandlerGetterAttributes.p(),
        Some(TestNamedPropertyHandlerGetterAttributes),
        c"NamedPropertyHandlerGetterAttributes".as_ptr(),
    );
}

pub static register_test_NamedPropertyHandlerGetterAttributes: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NamedPropertyHandlerGetterAttributes() {
    CcTest::ctor(
        register_test_NamedPropertyHandlerGetterAttributes.p(),
        Some(TestNamedPropertyHandlerGetterAttributes),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"NamedPropertyHandlerGetterAttributes".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_NamedPropertyHandlerGetterAttributes.p());
}

pub unsafe fn TestRegress256330() {
    if !(*v8_flags.p()).turbofan.to_bool() {
        return;
    }
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(context)));
    let templ = FunctionTemplate::New(
        LocalContext::isolate(context),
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
    AddInterceptor(templ, Some(InterceptorGetter_plain), Some(InterceptorSetter_plain));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"Bug".as_ptr())),
        Local::<Value>::new_T_373::<Function>(MaybeLocal::<Function>::ToLocalChecked(
            &mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
                LocalContext::local(context),
            ),
        )),
    ));
    CompileRun(c"\"use strict\"; var o = new Bug;function f(o) { o.x = 10; };%PrepareFunctionForOptimization(f);f(o); f(o); f(o);%OptimizeFunctionOnNextCall(f);f(o);".as_ptr());
    let status = v8_run_int32value(v8_compile(c"%GetOptimizationStatus(f)".as_ptr()));
    let mask = optimization_status::kIsFunction | optimization_status::kOptimized;
    let _cmp = base_CmpEQImpl_T_T_424_52daf(mask, status & mask);
    rt::check!(_cmp, V8_Fatal, c"mask == status & mask");
}

pub static register_Regress256330: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_Regress256330() {
    RegisterThreadedTest::ctor(register_Regress256330.p(), Some(TestRegress256330), c"Regress256330".as_ptr());
}

pub static register_test_Regress256330: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_Regress256330() {
    CcTest::ctor(
        register_test_Regress256330.p(),
        Some(TestRegress256330),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"Regress256330".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_Regress256330.p());
}

pub unsafe fn TestOptimizedInterceptorSetter() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let templ = FunctionTemplate::New(
        CcTest::isolate(),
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
    AddInterceptor(templ, Some(InterceptorGetter_plain), Some(InterceptorSetter_plain));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"Obj".as_ptr())),
        Local::<Value>::new_T_373::<Function>(MaybeLocal::<Function>::ToLocalChecked(
            &mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
                LocalContext::local(env),
            ),
        )),
    ));
    // Initialize fields to avoid transitions later.
    CompileRun(c"var obj = new Obj;obj.age = 0;obj.accessor_age = 42;function setter(i) { this.accessor_age = i; };function getter() { return this.accessor_age; };function setAge(i) { obj.age = i; };Object.defineProperty(obj, 'age', { get:getter, set:setter });%PrepareFunctionForOptimization(setAge);setAge(1);setAge(2);setAge(3);%OptimizeFunctionOnNextCall(setAge);setAge(4);".as_ptr());
    // All stores went through the interceptor.
    ExpectInt32(c"obj.interceptor_age".as_ptr(), 4);
    ExpectInt32(c"obj.accessor_age".as_ptr(), 42);
}

pub static register_OptimizedInterceptorSetter: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_OptimizedInterceptorSetter() {
    RegisterThreadedTest::ctor(
        register_OptimizedInterceptorSetter.p(),
        Some(TestOptimizedInterceptorSetter),
        c"OptimizedInterceptorSetter".as_ptr(),
    );
}

pub static register_test_OptimizedInterceptorSetter: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_OptimizedInterceptorSetter() {
    CcTest::ctor(
        register_test_OptimizedInterceptorSetter.p(),
        Some(TestOptimizedInterceptorSetter),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"OptimizedInterceptorSetter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_OptimizedInterceptorSetter.p());
}

pub unsafe fn TestOptimizedInterceptorGetter() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let templ = FunctionTemplate::New(
        CcTest::isolate(),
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
    AddInterceptor(templ, Some(InterceptorGetter_plain), Some(InterceptorSetter_plain));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"Obj".as_ptr())),
        Local::<Value>::new_T_373::<Function>(MaybeLocal::<Function>::ToLocalChecked(
            &mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
                LocalContext::local(env),
            ),
        )),
    ));
    // Initialize fields to avoid transitions later.
    CompileRun(c"var obj = new Obj;obj.age = 1;obj.accessor_age = 42;function getter() { return this.accessor_age; };function getAge() { return obj.interceptor_age; };Object.defineProperty(obj, 'interceptor_age', { get:getter });%PrepareFunctionForOptimization(getAge);getAge();getAge();getAge();%OptimizeFunctionOnNextCall(getAge);".as_ptr());
    // Access through interceptor.
    ExpectInt32(c"getAge()".as_ptr(), 1);
}

pub static register_OptimizedInterceptorGetter: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_OptimizedInterceptorGetter() {
    RegisterThreadedTest::ctor(
        register_OptimizedInterceptorGetter.p(),
        Some(TestOptimizedInterceptorGetter),
        c"OptimizedInterceptorGetter".as_ptr(),
    );
}

pub static register_test_OptimizedInterceptorGetter: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_OptimizedInterceptorGetter() {
    CcTest::ctor(
        register_test_OptimizedInterceptorGetter.p(),
        Some(TestOptimizedInterceptorGetter),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"OptimizedInterceptorGetter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_OptimizedInterceptorGetter.p());
}

pub unsafe fn TestOptimizedInterceptorFieldRead() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let templ = FunctionTemplate::New(
        CcTest::isolate(),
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
    AddInterceptor(templ, Some(InterceptorGetter_plain), Some(InterceptorSetter_plain));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"Obj".as_ptr())),
        Local::<Value>::new_T_373::<Function>(MaybeLocal::<Function>::ToLocalChecked(
            &mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
                LocalContext::local(env),
            ),
        )),
    ));
    CompileRun(c"var obj = new Obj;obj.__proto__.interceptor_age = 42;obj.age = 100;function getAge() { return obj.interceptor_age; };%PrepareFunctionForOptimization(getAge);".as_ptr());
    ExpectInt32(c"getAge();".as_ptr(), 100);
    ExpectInt32(c"getAge();".as_ptr(), 100);
    ExpectInt32(c"getAge();".as_ptr(), 100);
    CompileRun(c"%OptimizeFunctionOnNextCall(getAge);".as_ptr());
    // Access through interceptor.
    ExpectInt32(c"getAge();".as_ptr(), 100);
}

pub static register_OptimizedInterceptorFieldRead: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_OptimizedInterceptorFieldRead() {
    RegisterThreadedTest::ctor(
        register_OptimizedInterceptorFieldRead.p(),
        Some(TestOptimizedInterceptorFieldRead),
        c"OptimizedInterceptorFieldRead".as_ptr(),
    );
}

pub static register_test_OptimizedInterceptorFieldRead: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_OptimizedInterceptorFieldRead() {
    CcTest::ctor(
        register_test_OptimizedInterceptorFieldRead.p(),
        Some(TestOptimizedInterceptorFieldRead),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"OptimizedInterceptorFieldRead".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_OptimizedInterceptorFieldRead.p());
}

pub unsafe fn TestOptimizedInterceptorFieldWrite() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let templ = FunctionTemplate::New(
        CcTest::isolate(),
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
    AddInterceptor(templ, Some(InterceptorGetter_plain), Some(InterceptorSetter_plain));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"Obj".as_ptr())),
        Local::<Value>::new_T_373::<Function>(MaybeLocal::<Function>::ToLocalChecked(
            &mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
                LocalContext::local(env),
            ),
        )),
    ));
    CompileRun(c"var obj = new Obj;obj.age = 100000;function setAge(i) { obj.age = i };%PrepareFunctionForOptimization(setAge);setAge(100);setAge(101);setAge(102);%OptimizeFunctionOnNextCall(setAge);setAge(103);".as_ptr());
    ExpectInt32(c"obj.age".as_ptr(), 100000);
    ExpectInt32(c"obj.interceptor_age".as_ptr(), 103);
}

pub static register_OptimizedInterceptorFieldWrite: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_OptimizedInterceptorFieldWrite() {
    RegisterThreadedTest::ctor(
        register_OptimizedInterceptorFieldWrite.p(),
        Some(TestOptimizedInterceptorFieldWrite),
        c"OptimizedInterceptorFieldWrite".as_ptr(),
    );
}

pub static register_test_OptimizedInterceptorFieldWrite: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_OptimizedInterceptorFieldWrite() {
    CcTest::ctor(
        register_test_OptimizedInterceptorFieldWrite.p(),
        Some(TestOptimizedInterceptorFieldWrite),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"OptimizedInterceptorFieldWrite".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_OptimizedInterceptorFieldWrite.p());
}

pub unsafe fn TestRegress149912() {
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(context)));
    let templ = FunctionTemplate::New(
        LocalContext::isolate(context),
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
    AddInterceptor(templ, Some(EmptyInterceptorGetter_plain), Some(EmptyInterceptorSetter_plain));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"Bug".as_ptr())),
        Local::<Value>::new_T_373::<Function>(MaybeLocal::<Function>::ToLocalChecked(
            &mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
                LocalContext::local(context),
            ),
        )),
    ));
    CompileRun(c"Number.prototype.__proto__ = new Bug; var x = 0; x.foo();".as_ptr());
}

pub static register_Regress149912: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_Regress149912() {
    RegisterThreadedTest::ctor(register_Regress149912.p(), Some(TestRegress149912), c"Regress149912".as_ptr());
}

pub static register_test_Regress149912: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_Regress149912() {
    CcTest::ctor(
        register_test_Regress149912.p(),
        Some(TestRegress149912),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"Regress149912".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_Regress149912.p());
}

pub unsafe fn TestRegress625155() {
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(context)));
    let templ = FunctionTemplate::New(
        LocalContext::isolate(context),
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
    AddInterceptor(templ, Some(EmptyInterceptorGetter_plain), Some(EmptyInterceptorSetter_plain));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"Bug".as_ptr())),
        Local::<Value>::new_T_373::<Function>(MaybeLocal::<Function>::ToLocalChecked(
            &mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
                LocalContext::local(context),
            ),
        )),
    ));
    CompileRun(
        c"Number.prototype.__proto__ = new Bug;var x;x = 0xDEAD;x.boom = 0;x = 's';x.boom = 0;x = 1.5;x.boom = 0;"
            .as_ptr(),
    );
}

pub static register_Regress625155: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_Regress625155() {
    RegisterThreadedTest::ctor(register_Regress625155.p(), Some(TestRegress625155), c"Regress625155".as_ptr());
}

pub static register_test_Regress625155: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_Regress625155() {
    CcTest::ctor(
        register_test_Regress625155.p(),
        Some(TestRegress625155),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"Regress625155".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_Regress625155.p());
}

pub unsafe fn TestRegress125988() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let intercept = FunctionTemplate::New(
        CcTest::isolate(),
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
    AddInterceptor(intercept, Some(EmptyInterceptorGetter_plain), Some(EmptyInterceptorSetter_plain));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"Intercept".as_ptr())),
        Local::<Value>::new_T_373::<Function>(MaybeLocal::<Function>::ToLocalChecked(
            &mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const intercept),
                LocalContext::local(env),
            ),
        )),
    ));
    CompileRun(c"var a = new Object();var b = new Intercept();var c = new Object();c.__proto__ = b;b.__proto__ = a;a.x = 23;for (var i = 0; i < 3; i++) c.x;".as_ptr());
    ExpectBoolean(c"c.hasOwnProperty('x')".as_ptr(), false);
    ExpectInt32(c"c.x".as_ptr(), 23);
    CompileRun(c"a.y = 42;for (var i = 0; i < 3; i++) c.x;".as_ptr());
    ExpectBoolean(c"c.hasOwnProperty('x')".as_ptr(), false);
    ExpectInt32(c"c.x".as_ptr(), 23);
    ExpectBoolean(c"c.hasOwnProperty('y')".as_ptr(), false);
    ExpectInt32(c"c.y".as_ptr(), 42);
}

pub static register_Regress125988: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_Regress125988() {
    RegisterThreadedTest::ctor(register_Regress125988.p(), Some(TestRegress125988), c"Regress125988".as_ptr());
}

pub static register_test_Regress125988: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_Regress125988() {
    CcTest::ctor(
        register_test_Regress125988.p(),
        Some(TestRegress125988),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"Regress125988".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_Regress125988.p());
}

pub unsafe fn IndexedPropertyEnumerator(info: *const PropertyCallbackInfo<Array>) {
    let result = Array::New(
        PropertyCallbackInfo::<Array>::GetIsolate::<
            { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
        >(info),
        1,
    );
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set(
        Local::<Array>::op_arrow(&raw const result) as *mut Object,
        Isolate::GetCurrentContext(PropertyCallbackInfo::<Array>::GetIsolate::<
            { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
        >(info)),
        0,
        Local::<Value>::new_T_373::<Integer>(Integer::New(
            PropertyCallbackInfo::<Array>::GetIsolate::<
                { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
            >(info),
            7,
        )),
    ));
    ReturnValue::<Array>::Set_T::<Array>(
        &mut PropertyCallbackInfo::<Array>::GetReturnValue::<
            { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kReturnValueIndex },
        >(info),
        result,
    );
}

pub unsafe fn NamedPropertyEnumerator(info: *const PropertyCallbackInfo<Array>) {
    let result = Array::New(
        PropertyCallbackInfo::<Array>::GetIsolate::<
            { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
        >(info),
        2,
    );
    let context = Isolate::GetCurrentContext(PropertyCallbackInfo::<Array>::GetIsolate::<
        { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
    >(info));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set(
        Local::<Array>::op_arrow(&raw const result) as *mut Object,
        context,
        0,
        Local::<Value>::new_T_373::<String_>(v8_str(c"x".as_ptr())),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set(
        Local::<Array>::op_arrow(&raw const result) as *mut Object,
        context,
        1,
        Local::<Value>::new_T_373::<Symbol>(Symbol::GetIterator(PropertyCallbackInfo::<Array>::GetIsolate::<
            { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
        >(info))),
    ));
    ReturnValue::<Array>::Set_T::<Array>(
        &mut PropertyCallbackInfo::<Array>::GetReturnValue::<
            { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kReturnValueIndex },
        >(info),
        result,
    );
}

pub unsafe fn TestGetOwnPropertyNamesWithInterceptor() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let obj_template = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const obj_template) as *mut Template,
        isolate,
        c"7".as_ptr(),
        Local::<Data>::new_T_373::<Integer>(Integer::New(isolate, 7)),
        None_,
    );
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const obj_template) as *mut Template,
        isolate,
        c"x".as_ptr(),
        Local::<Data>::new_T_373::<Integer>(Integer::New(isolate, 42)),
        None_,
    );
    ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
        Local::<ObjectTemplate>::op_arrow(&raw const obj_template),
        &IndexedPropertyHandlerConfiguration::new(
            None,
            None,
            None,
            None,
            Some(IndexedPropertyEnumerator),
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const obj_template),
        &NamedPropertyHandlerConfiguration::new(
            None,
            None,
            None,
            None,
            Some(NamedPropertyEnumerator),
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    let global = Context::Global(LocalContext::op_arrow(context));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&raw const global),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"object".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const obj_template),
            LocalContext::local(context),
        ))),
    ));
    let mut result = CompileRun(c"Object.getOwnPropertyNames(object)".as_ptr());
    rt::check!(Value::IsArray(Local::<Value>::op_arrow(&raw const result)), V8_Fatal, c"result->IsArray()");
    let mut result_array = result.v8_As_const_432_fa655::<Array>();
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(2, Array::Length(Local::<Array>::op_arrow(&raw const result_array)));
    rt::check!(_cmp, V8_Fatal, c"2u == result_array->Length()");
    rt::check!(
        Value::IsString(Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get(
            Local::<Array>::op_arrow(&raw const result_array) as *mut Object,
            LocalContext::local(context),
            0
        )))),
        V8_Fatal,
        c"result_array->Get(context.local(), 0).ToLocalChecked()->IsString()"
    );
    rt::check!(
        Value::IsString(Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get(
            Local::<Array>::op_arrow(&raw const result_array) as *mut Object,
            LocalContext::local(context),
            1
        )))),
        V8_Fatal,
        c"result_array->Get(context.local(), 1).ToLocalChecked()->IsString()"
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<String_>::op_arrow(&v8_str(c"7".as_ptr())) as *const Value,
            LocalContext::local(context),
            MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get(
                Local::<Array>::op_arrow(&raw const result_array) as *mut Object,
                LocalContext::local(context),
                0
            ))
        )),
        V8_Fatal,
        c"v8_str(\"7\") ->Equals(context.local(), result_array->Get(context.local(), 0).ToLocalChecked()) .FromJust()"
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<String_>::op_arrow(&v8_str(c"x".as_ptr())) as *const Value,
            LocalContext::local(context),
            MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get(
                Local::<Array>::op_arrow(&raw const result_array) as *mut Object,
                LocalContext::local(context),
                1
            ))
        )),
        V8_Fatal,
        c"v8_str(\"x\") ->Equals(context.local(), result_array->Get(context.local(), 1).ToLocalChecked()) .FromJust()"
    );
    result = CompileRun(c"var ret = []; for (var k in object) ret.push(k); ret".as_ptr());
    rt::check!(Value::IsArray(Local::<Value>::op_arrow(&raw const result)), V8_Fatal, c"result->IsArray()");
    result_array = result.v8_As_const_432_fa655::<Array>();
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(2, Array::Length(Local::<Array>::op_arrow(&raw const result_array)));
    rt::check!(_cmp, V8_Fatal, c"2u == result_array->Length()");
    rt::check!(
        Value::IsString(Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get(
            Local::<Array>::op_arrow(&raw const result_array) as *mut Object,
            LocalContext::local(context),
            0
        )))),
        V8_Fatal,
        c"result_array->Get(context.local(), 0).ToLocalChecked()->IsString()"
    );
    rt::check!(
        Value::IsString(Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get(
            Local::<Array>::op_arrow(&raw const result_array) as *mut Object,
            LocalContext::local(context),
            1
        )))),
        V8_Fatal,
        c"result_array->Get(context.local(), 1).ToLocalChecked()->IsString()"
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<String_>::op_arrow(&v8_str(c"7".as_ptr())) as *const Value,
            LocalContext::local(context),
            MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get(
                Local::<Array>::op_arrow(&raw const result_array) as *mut Object,
                LocalContext::local(context),
                0
            ))
        )),
        V8_Fatal,
        c"v8_str(\"7\") ->Equals(context.local(), result_array->Get(context.local(), 0).ToLocalChecked()) .FromJust()"
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<String_>::op_arrow(&v8_str(c"x".as_ptr())) as *const Value,
            LocalContext::local(context),
            MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get(
                Local::<Array>::op_arrow(&raw const result_array) as *mut Object,
                LocalContext::local(context),
                1
            ))
        )),
        V8_Fatal,
        c"v8_str(\"x\") ->Equals(context.local(), result_array->Get(context.local(), 1).ToLocalChecked()) .FromJust()"
    );
    result = CompileRun(c"Object.getOwnPropertySymbols(object)".as_ptr());
    rt::check!(Value::IsArray(Local::<Value>::op_arrow(&raw const result)), V8_Fatal, c"result->IsArray()");
    result_array = result.v8_As_const_432_fa655::<Array>();
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(1, Array::Length(Local::<Array>::op_arrow(&raw const result_array)));
    rt::check!(_cmp, V8_Fatal, c"1u == result_array->Length()");
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get(Local::<Array>::op_arrow(&raw const result_array) as *mut Object, LocalContext::local(context), 0))), LocalContext::local(context), Local::<Value>::new_T_373::<Symbol>(Symbol::GetIterator(isolate)))), V8_Fatal, c"result_array->Get(context.local(), 0) .ToLocalChecked() ->Equals(context.local(), v8::Symbol::GetIterator(isolate)) .FromJust()");
}

pub static register_GetOwnPropertyNamesWithInterceptor: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_GetOwnPropertyNamesWithInterceptor() {
    RegisterThreadedTest::ctor(
        register_GetOwnPropertyNamesWithInterceptor.p(),
        Some(TestGetOwnPropertyNamesWithInterceptor),
        c"GetOwnPropertyNamesWithInterceptor".as_ptr(),
    );
}

pub static register_test_GetOwnPropertyNamesWithInterceptor: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_GetOwnPropertyNamesWithInterceptor() {
    CcTest::ctor(
        register_test_GetOwnPropertyNamesWithInterceptor.p(),
        Some(TestGetOwnPropertyNamesWithInterceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"GetOwnPropertyNamesWithInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_GetOwnPropertyNamesWithInterceptor.p());
}

pub unsafe fn IndexedPropertyEnumeratorException(info: *const PropertyCallbackInfo<Array>) {
    Isolate::ThrowException(
        PropertyCallbackInfo::<Array>::GetIsolate::<
            { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
        >(info),
        Local::<Value>::new_T_373::<Number>(v8_num(42.0)),
    );
}

pub unsafe fn TestGetOwnPropertyNamesWithIndexedInterceptorExceptions_regress4026() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let obj_template = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const obj_template) as *mut Template,
        isolate,
        c"7".as_ptr(),
        Local::<Data>::new_T_373::<Integer>(Integer::New(isolate, 7)),
        None_,
    );
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const obj_template) as *mut Template,
        isolate,
        c"x".as_ptr(),
        Local::<Data>::new_T_373::<Integer>(Integer::New(isolate, 42)),
        None_,
    );
    // First just try a failing indexed interceptor.
    ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
        Local::<ObjectTemplate>::op_arrow(&raw const obj_template),
        &IndexedPropertyHandlerConfiguration::new(
            None,
            None,
            None,
            None,
            Some(IndexedPropertyEnumeratorException),
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    let global = Context::Global(LocalContext::op_arrow(context));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&raw const global),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"object".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const obj_template),
            LocalContext::local(context),
        ))),
    ));
    let mut result = CompileRun(
        c"var result  = []; try {   for (var k in object) result .push(k);} catch (e) {  result  = e}result ".as_ptr(),
    );
    rt::check!(!Value::IsArray(Local::<Value>::op_arrow(&raw const result)), V8_Fatal, c"!result->IsArray()");
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<Number>::op_arrow(&v8_num(42.0)) as *const Value,
            LocalContext::local(context),
            result
        )),
        V8_Fatal,
        c"v8_num(42)->Equals(context.local(), result).FromJust()"
    );
    result =
        CompileRun(c"var result = [];try {   result = Object.keys(object);} catch (e) {  result = e;}result".as_ptr());
    rt::check!(!Value::IsArray(Local::<Value>::op_arrow(&raw const result)), V8_Fatal, c"!result->IsArray()");
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<Number>::op_arrow(&v8_num(42.0)) as *const Value,
            LocalContext::local(context),
            result
        )),
        V8_Fatal,
        c"v8_num(42)->Equals(context.local(), result).FromJust()"
    );
}

pub static register_GetOwnPropertyNamesWithIndexedInterceptorExceptions_regress4026: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_GetOwnPropertyNamesWithIndexedInterceptorExceptions_regress4026() {
    RegisterThreadedTest::ctor(
        register_GetOwnPropertyNamesWithIndexedInterceptorExceptions_regress4026.p(),
        Some(TestGetOwnPropertyNamesWithIndexedInterceptorExceptions_regress4026),
        c"GetOwnPropertyNamesWithIndexedInterceptorExceptions_regress4026".as_ptr(),
    );
}

pub static register_test_GetOwnPropertyNamesWithIndexedInterceptorExceptions_regress4026: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_GetOwnPropertyNamesWithIndexedInterceptorExceptions_regress4026() {
    CcTest::ctor(
        register_test_GetOwnPropertyNamesWithIndexedInterceptorExceptions_regress4026.p(),
        Some(TestGetOwnPropertyNamesWithIndexedInterceptorExceptions_regress4026),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"GetOwnPropertyNamesWithIndexedInterceptorExceptions_regress4026".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_GetOwnPropertyNamesWithIndexedInterceptorExceptions_regress4026.p());
}

pub unsafe fn NamedPropertyEnumeratorException(info: *const PropertyCallbackInfo<Array>) {
    Isolate::ThrowException(
        PropertyCallbackInfo::<Array>::GetIsolate::<
            { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
        >(info),
        Local::<Value>::new_T_373::<Number>(v8_num(43.0)),
    );
}

pub unsafe fn TestGetOwnPropertyNamesWithNamedInterceptorExceptions_regress4026() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let obj_template = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const obj_template) as *mut Template,
        isolate,
        c"7".as_ptr(),
        Local::<Data>::new_T_373::<Integer>(Integer::New(isolate, 7)),
        None_,
    );
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const obj_template) as *mut Template,
        isolate,
        c"x".as_ptr(),
        Local::<Data>::new_T_373::<Integer>(Integer::New(isolate, 42)),
        None_,
    );
    // First just try a failing indexed interceptor.
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const obj_template),
        &NamedPropertyHandlerConfiguration::new(
            None,
            None,
            None,
            None,
            Some(NamedPropertyEnumeratorException),
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    let global = Context::Global(LocalContext::op_arrow(context));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&raw const global),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"object".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const obj_template),
            LocalContext::local(context),
        ))),
    ));
    let mut result = CompileRun(
        c"var result = []; try {   for (var k in object) result.push(k);} catch (e) {  result = e}result".as_ptr(),
    );
    rt::check!(!Value::IsArray(Local::<Value>::op_arrow(&raw const result)), V8_Fatal, c"!result->IsArray()");
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<Number>::op_arrow(&v8_num(43.0)) as *const Value,
            LocalContext::local(context),
            result
        )),
        V8_Fatal,
        c"v8_num(43)->Equals(context.local(), result).FromJust()"
    );
    result =
        CompileRun(c"var result = [];try {   result = Object.keys(object);} catch (e) {  result = e;}result".as_ptr());
    rt::check!(!Value::IsArray(Local::<Value>::op_arrow(&raw const result)), V8_Fatal, c"!result->IsArray()");
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<Number>::op_arrow(&v8_num(43.0)) as *const Value,
            LocalContext::local(context),
            result
        )),
        V8_Fatal,
        c"v8_num(43)->Equals(context.local(), result).FromJust()"
    );
}

pub static register_GetOwnPropertyNamesWithNamedInterceptorExceptions_regress4026: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_GetOwnPropertyNamesWithNamedInterceptorExceptions_regress4026() {
    RegisterThreadedTest::ctor(
        register_GetOwnPropertyNamesWithNamedInterceptorExceptions_regress4026.p(),
        Some(TestGetOwnPropertyNamesWithNamedInterceptorExceptions_regress4026),
        c"GetOwnPropertyNamesWithNamedInterceptorExceptions_regress4026".as_ptr(),
    );
}

pub static register_test_GetOwnPropertyNamesWithNamedInterceptorExceptions_regress4026: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_GetOwnPropertyNamesWithNamedInterceptorExceptions_regress4026() {
    CcTest::ctor(
        register_test_GetOwnPropertyNamesWithNamedInterceptorExceptions_regress4026.p(),
        Some(TestGetOwnPropertyNamesWithNamedInterceptorExceptions_regress4026),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"GetOwnPropertyNamesWithNamedInterceptorExceptions_regress4026".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_GetOwnPropertyNamesWithNamedInterceptorExceptions_regress4026.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreprocessExceptionTestConfig {
    pub bits: u8,
}

impl PreprocessExceptionTestConfig {
    #[inline(always)]
    pub unsafe fn query_should_throw(&self) -> bool { rt::bits_get(&raw const self.bits, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_query_should_throw(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 0, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn getter_should_throw(&self) -> bool { rt::bits_get(&raw const self.bits, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_getter_should_throw(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits, 1, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn descriptor_should_throw(&self) -> bool { rt::bits_get(&raw const self.bits, 2, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_descriptor_should_throw(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits, 2, 1, value as u8)
    }
}

impl PreprocessExceptionTestConfig {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits: 0 } }
}

pub unsafe fn GetPETConfig<T: Copy, const N: u32, const M: u32>(
    info: *const PropertyCallbackInfo<T>,
) -> *mut PreprocessExceptionTestConfig {
    GetData::<T, PreprocessExceptionTestConfig, N, M>(info)
}

pub unsafe fn ToString(kind: ExceptionContext) -> *const i8 {
    match kind {
        exception_context::kUnknown => return c"Unknown".as_ptr(),
        exception_context::kConstructor => return c"Constructor".as_ptr(),
        exception_context::kOperation => return c"Operation".as_ptr(),
        exception_context::kAttributeGet => return c"AttributeGet".as_ptr(),
        exception_context::kAttributeSet => return c"AttributeSet".as_ptr(),
        exception_context::kIndexedQuery => return c"IndexedQuery".as_ptr(),
        exception_context::kIndexedGetter => return c"IndexedGetter".as_ptr(),
        exception_context::kIndexedDescriptor => return c"IndexedDescriptor".as_ptr(),
        exception_context::kIndexedSetter => return c"IndexedSetter".as_ptr(),
        exception_context::kIndexedDefiner => return c"IndexedDefiner".as_ptr(),
        exception_context::kIndexedDeleter => return c"IndexedDeleter".as_ptr(),
        exception_context::kNamedQuery => return c"NamedQuery".as_ptr(),
        exception_context::kNamedGetter => return c"NamedGetter".as_ptr(),
        exception_context::kNamedDescriptor => return c"NamedDescriptor".as_ptr(),
        exception_context::kNamedSetter => return c"NamedSetter".as_ptr(),
        exception_context::kNamedDefiner => return c"NamedDefiner".as_ptr(),
        exception_context::kNamedDeleter => return c"NamedDeleter".as_ptr(),
        exception_context::kNamedEnumerator => return c"NamedEnumerator".as_ptr(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn PreprocessExceptionTestCallback(info: ExceptionPropagationMessage) {
    let isolate = ExceptionPropagationMessage::GetIsolate(&raw const info);
    let exception = ExceptionPropagationMessage::GetException(&raw const info);
    let context = Isolate::GetCurrentContext(isolate);
    let message_key = v8_str(c"message".as_ptr());
    let message_value = MaybeLocal::<String_>::ToLocalChecked(&mut Value::ToString(
        Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&raw const exception),
            context,
            Local::<Value>::new_T_373::<String_>(message_key),
        ))),
        context,
    ));
    rt::local!(interface_name, String__Utf8Value);
    String__Utf8Value::ctor(
        interface_name,
        isolate,
        Local::<Value>::new_T_373::<String_>(ExceptionPropagationMessage::GetInterfaceName(&raw const info)),
    );
    let _interface_name = rt::guard(interface_name);
    rt::local!(property_name, String__Utf8Value);
    String__Utf8Value::ctor(
        property_name,
        isolate,
        Local::<Value>::new_T_373::<String_>(ExceptionPropagationMessage::GetPropertyName(&raw const info)),
    );
    let _property_name = rt::guard(property_name);
    rt::local!(message, String__Utf8Value);
    String__Utf8Value::ctor(message, isolate, Local::<Value>::new_T_373::<String_>(message_value));
    let _message = rt::guard(message);
    rt::local!(buf, __Cr_array_b7f31<i8, 256>);
    SNPrintF(
        <__Cr_span_af3c9<i8>>::__Cr_new_T_456_04e8d::<256>(buf),
        c"%s:%s:%s: %s".as_ptr(),
        rt::va!(
            String__Utf8Value::op_deref(interface_name),
            String__Utf8Value::op_deref(property_name),
            ToString(ExceptionPropagationMessage::GetExceptionContext(&raw const info)),
            String__Utf8Value::op_deref(message)
        ),
    );
    __ignore_type::op_assign::<Maybe<bool>>(
        ignore_.p(),
        &Object::CreateDataProperty_Local_Name(
            Local::<Object>::op_arrow(&raw const exception),
            context,
            Local::<Name>::new_T_373::<String_>(message_key),
            Local::<Value>::new_T_373::<String_>(v8_str(__Cr_array_b7f31::<i8, 256>::data(buf))),
        ),
    );
}

pub unsafe fn CheckMessage(try_catch: *mut TryCatch, expected_message: *const i8) {
    rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
    let message_key = v8_str(c"message".as_ptr());
    let isolate = Isolate::GetCurrent();
    let context = Isolate::GetCurrentContext(isolate);
    let result = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local::<Object>::op_arrow(&TryCatch::Exception(try_catch).v8_As_const_432_fa655::<Object>()),
        context,
        Local::<Value>::new_T_373::<String_>(message_key),
    ));
    rt::check!(Value::IsString(Local::<Value>::op_arrow(&raw const result)), V8_Fatal, c"result->IsString()");
    rt::local!(message, String__Utf8Value);
    String__Utf8Value::ctor(
        message,
        isolate,
        Local::<Value>::new_T_373::<String_>(result.v8_As_const_432_fa655::<String_>()),
    );
    let _message = rt::guard(message);
    // Compare as std::string in order to see a readable message on failure.
    let _cmp: bool = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), String__Utf8Value::op_deref(message), rt::zeroed!(allocator<i8>));
        CmpEQImpl_string_ref_string_ref(t_1.live(), {
            <basic_string<i8>>::ctor_0(t_2.p(), expected_message, rt::zeroed!(allocator<i8>));
            t_2.live()
        })
    };
    rt::check!(_cmp, V8_Fatal, c"std::string(*message) == std::string(expected_message)");
    TryCatch::Reset(try_catch);
}

// Named interceptor callbacks.

pub unsafe fn PETNamedQuery(name: Local<Name>, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    if (*GetPETConfig::<
        Integer,
        { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kCallbackInfoIndex },
        { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
    >(info))
    .query_should_throw()
    {
        Isolate::ThrowError_i8_array_ref::<20, 20>(
            PropertyCallbackInfo::<Integer>::GetIsolate::<
                { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
            >(info),
            c"Named query failed.".as_ptr() as *const [i8; 20],
        );
    } else {
        ReturnValue::<Integer>::Set_i32(
            &mut PropertyCallbackInfo::<Integer>::GetReturnValue::<
                { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kReturnValueIndex },
            >(info),
            None_ as i32,
        );
    }
    intercepted::kYes
}

pub unsafe fn PETNamedQuery_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    PETNamedQuery(rt::same_bytes(p0), p1)
}

pub unsafe fn PETNamedGetter(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    if (*GetPETConfig::<
        Value,
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kCallbackInfoIndex },
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
    >(info))
    .getter_should_throw()
    {
        Isolate::ThrowError_i8_array_ref::<21, 21>(
            PropertyCallbackInfo::<Value>::GetIsolate::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            c"Named getter failed.".as_ptr() as *const [i8; 21],
        );
    } else {
        ReturnValue::<Value>::Set_i32(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            153,
        );
    }
    intercepted::kYes
}

pub unsafe fn PETNamedGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    PETNamedGetter(rt::same_bytes(p0), p1)
}

pub unsafe fn PETNamedSetter(
    name: Local<Name>,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    Isolate::ThrowError_i8_array_ref::<21, 21>(
        PropertyCallbackInfo::<Boolean>::GetIsolate::<
            { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
        >(info),
        c"Named setter failed.".as_ptr() as *const [i8; 21],
    );
    intercepted::kYes
}

pub unsafe fn PETNamedSetter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> Intercepted {
    PETNamedSetter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

pub unsafe fn PETNamedDeleter(name: Local<Name>, info: *const PropertyCallbackInfo<Boolean>) -> Intercepted {
    Isolate::ThrowError_i8_array_ref::<22, 22>(
        PropertyCallbackInfo::<Boolean>::GetIsolate::<
            { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
        >(info),
        c"Named deleter failed.".as_ptr() as *const [i8; 22],
    );
    intercepted::kYes
}

pub unsafe fn PETNamedDeleter_plain(p0: usize, p1: *const PropertyCallbackInfo<Boolean>) -> Intercepted {
    PETNamedDeleter(rt::same_bytes(p0), p1)
}

pub unsafe fn PETNamedDefiner(
    name: Local<Name>,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    Isolate::ThrowError_i8_array_ref::<22, 22>(
        PropertyCallbackInfo::<Boolean>::GetIsolate::<
            { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
        >(info),
        c"Named definer failed.".as_ptr() as *const [i8; 22],
    );
    intercepted::kYes
}

pub unsafe fn PETNamedDefiner_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    PETNamedDefiner(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn PETNamedDescriptor_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    PETNamedDescriptor(rt::same_bytes(p0), p1)
}

pub unsafe fn PETNamedDescriptor(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    if (*GetPETConfig::<
        Value,
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kCallbackInfoIndex },
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
    >(info))
    .descriptor_should_throw()
    {
        Isolate::ThrowError_i8_array_ref::<25, 25>(
            PropertyCallbackInfo::<Value>::GetIsolate::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            c"Named descriptor failed.".as_ptr() as *const [i8; 25],
        );
    } else {
        let isolate = PropertyCallbackInfo::<Value>::GetIsolate::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let descriptor = Object::New(isolate);
        let ctx = Isolate::GetCurrentContext(isolate);
        let true_value = Boolean::New(isolate, true);
        __ignore_type::op_assign::<Maybe<bool>>(
            ignore_.p(),
            &Object::Set_Local_Context_Local_Value_Local_Value(
                Local::<Object>::op_arrow(&raw const descriptor),
                ctx,
                Local::<Value>::new_T_373::<String_>(v8_str(c"value".as_ptr())),
                Local::<Value>::new_T_373::<Name>(property),
            ),
        );
        __ignore_type::op_assign::<Maybe<bool>>(
            ignore_.p(),
            &Object::Set_Local_Context_Local_Value_Local_Value(
                Local::<Object>::op_arrow(&raw const descriptor),
                ctx,
                Local::<Value>::new_T_373::<String_>(v8_str(c"writable".as_ptr())),
                Local::<Value>::new_T_373::<Boolean>(true_value),
            ),
        );
        __ignore_type::op_assign::<Maybe<bool>>(
            ignore_.p(),
            &Object::Set_Local_Context_Local_Value_Local_Value(
                Local::<Object>::op_arrow(&raw const descriptor),
                ctx,
                Local::<Value>::new_T_373::<String_>(v8_str(c"enumerable".as_ptr())),
                Local::<Value>::new_T_373::<Boolean>(true_value),
            ),
        );
        __ignore_type::op_assign::<Maybe<bool>>(
            ignore_.p(),
            &Object::Set_Local_Context_Local_Value_Local_Value(
                Local::<Object>::op_arrow(&raw const descriptor),
                ctx,
                Local::<Value>::new_T_373::<String_>(v8_str(c"configurable".as_ptr())),
                Local::<Value>::new_T_373::<Boolean>(true_value),
            ),
        );
        ReturnValue::<Value>::Set_T::<Object>(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            descriptor,
        );
    }
    intercepted::kYes
}

// Indexed interceptor callbacks.

pub unsafe fn PETIndexedQuery(index: u32, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    if (*GetPETConfig::<
        Integer,
        { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kCallbackInfoIndex },
        { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
    >(info))
    .query_should_throw()
    {
        Isolate::ThrowError_i8_array_ref::<22, 22>(
            PropertyCallbackInfo::<Integer>::GetIsolate::<
                { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
            >(info),
            c"Indexed query failed.".as_ptr() as *const [i8; 22],
        );
    } else {
        ReturnValue::<Integer>::Set_i32(
            &mut PropertyCallbackInfo::<Integer>::GetReturnValue::<
                { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kReturnValueIndex },
            >(info),
            None_ as i32,
        );
    }
    intercepted::kYes
}

pub unsafe fn PETIndexedGetter(index: u32, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    if (*GetPETConfig::<
        Value,
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kCallbackInfoIndex },
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
    >(info))
    .getter_should_throw()
    {
        Isolate::ThrowError_i8_array_ref::<23, 23>(
            PropertyCallbackInfo::<Value>::GetIsolate::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            c"Indexed getter failed.".as_ptr() as *const [i8; 23],
        );
    } else {
        ReturnValue::<Value>::Set_i32(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            153,
        );
    }
    intercepted::kYes
}

pub unsafe fn PETIndexedSetter(
    index: u32,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    Isolate::ThrowError_i8_array_ref::<23, 23>(
        PropertyCallbackInfo::<Boolean>::GetIsolate::<
            { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
        >(info),
        c"Indexed setter failed.".as_ptr() as *const [i8; 23],
    );
    intercepted::kYes
}

pub unsafe fn PETIndexedSetter_plain(p0: u32, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> Intercepted {
    PETIndexedSetter(p0, rt::same_bytes(p1), p2)
}

pub unsafe fn PETIndexedDeleter(index: u32, info: *const PropertyCallbackInfo<Boolean>) -> Intercepted {
    Isolate::ThrowError_i8_array_ref::<24, 24>(
        PropertyCallbackInfo::<Boolean>::GetIsolate::<
            { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
        >(info),
        c"Indexed deleter failed.".as_ptr() as *const [i8; 24],
    );
    intercepted::kYes
}

pub unsafe fn PETIndexedDefiner(
    index: u32,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    Isolate::ThrowError_i8_array_ref::<24, 24>(
        PropertyCallbackInfo::<Boolean>::GetIsolate::<
            { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
        >(info),
        c"Indexed definer failed.".as_ptr() as *const [i8; 24],
    );
    intercepted::kYes
}

pub unsafe fn PETIndexedDescriptor(index: u32, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    if (*GetPETConfig::<
        Value,
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kCallbackInfoIndex },
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
    >(info))
    .descriptor_should_throw()
    {
        Isolate::ThrowError_i8_array_ref::<27, 27>(
            PropertyCallbackInfo::<Value>::GetIsolate::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            c"Indexed descriptor failed.".as_ptr() as *const [i8; 27],
        );
    } else {
        let isolate = PropertyCallbackInfo::<Value>::GetIsolate::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let descriptor = Object::New(isolate);
        let ctx = Isolate::GetCurrentContext(isolate);
        let true_value = Boolean::New(isolate, true);
        __ignore_type::op_assign::<Maybe<bool>>(
            ignore_.p(),
            &Object::Set_Local_Context_Local_Value_Local_Value(
                Local::<Object>::op_arrow(&raw const descriptor),
                ctx,
                Local::<Value>::new_T_373::<String_>(v8_str(c"value".as_ptr())),
                Local::<Value>::new_T_373::<Integer>(v8_uint(index)),
            ),
        );
        __ignore_type::op_assign::<Maybe<bool>>(
            ignore_.p(),
            &Object::Set_Local_Context_Local_Value_Local_Value(
                Local::<Object>::op_arrow(&raw const descriptor),
                ctx,
                Local::<Value>::new_T_373::<String_>(v8_str(c"writable".as_ptr())),
                Local::<Value>::new_T_373::<Boolean>(true_value),
            ),
        );
        __ignore_type::op_assign::<Maybe<bool>>(
            ignore_.p(),
            &Object::Set_Local_Context_Local_Value_Local_Value(
                Local::<Object>::op_arrow(&raw const descriptor),
                ctx,
                Local::<Value>::new_T_373::<String_>(v8_str(c"enumerable".as_ptr())),
                Local::<Value>::new_T_373::<Boolean>(true_value),
            ),
        );
        __ignore_type::op_assign::<Maybe<bool>>(
            ignore_.p(),
            &Object::Set_Local_Context_Local_Value_Local_Value(
                Local::<Object>::op_arrow(&raw const descriptor),
                ctx,
                Local::<Value>::new_T_373::<String_>(v8_str(c"configurable".as_ptr())),
                Local::<Value>::new_T_373::<Boolean>(true_value),
            ),
        );
        ReturnValue::<Value>::Set_T::<Object>(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            descriptor,
        );
    }
    intercepted::kYes
}

pub unsafe fn TestPreprocessExceptionFromInterceptors(
    isolate: *mut Isolate,
    config: *mut PreprocessExceptionTestConfig,
    ctx: Local<Context>,
    obj: Local<Object>,
    is_descriptor_callback_available: bool,
) {
    rt::local!(try_catch, TryCatch);
    TryCatch::ctor(try_catch, isolate);
    let _try_catch = rt::guard(try_catch);
    (*config).set_query_should_throw(true);
    (*config).set_getter_should_throw(true);
    (*config).set_descriptor_should_throw(true);
    //
    // Check query callbacks.
    //
    let mut expected: *const i8 = c"MyClass:foo:NamedQuery: Named query failed.".as_ptr();
    __ignore_type::op_assign::<Maybe<u32>>(
        ignore_.p(),
        &Object::GetPropertyAttributes(
            Local::<Object>::op_arrow(&raw const obj),
            ctx,
            Local::<Value>::new_T_373::<String_>(v8_str(c"foo".as_ptr())),
        ),
    );
    CheckMessage(try_catch, expected);
    __ignore_type::op_assign::<Maybe<bool>>(
        ignore_.p(),
        &Object::HasOwnProperty_Local_Name(
            Local::<Object>::op_arrow(&raw const obj),
            ctx,
            Local::<Name>::new_T_373::<String_>(v8_str(c"foo".as_ptr())),
        ),
    );
    CheckMessage(try_catch, expected);
    __ignore_type::op_assign::<Local<Value>>(ignore_.p(), &CompileRun(c"Object.hasOwn(obj, 'foo');".as_ptr()));
    CheckMessage(try_catch, expected);
    expected = c"MyClass:1:IndexedQuery: Indexed query failed.".as_ptr();
    __ignore_type::op_assign::<Maybe<u32>>(
        ignore_.p(),
        &Object::GetPropertyAttributes(
            Local::<Object>::op_arrow(&raw const obj),
            ctx,
            Local::<Value>::new_T_373::<Integer>(v8_uint(1)),
        ),
    );
    CheckMessage(try_catch, expected);
    __ignore_type::op_assign::<Maybe<bool>>(
        ignore_.p(),
        &Object::HasOwnProperty_Local_Name(
            Local::<Object>::op_arrow(&raw const obj),
            ctx,
            Local::<Name>::new_T_373::<String_>(v8_str(c"1".as_ptr())),
        ),
    );
    CheckMessage(try_catch, expected);
    __ignore_type::op_assign::<Local<Value>>(ignore_.p(), &CompileRun(c"Object.hasOwn(obj, 1);".as_ptr()));
    CheckMessage(try_catch, expected);
    expected = c"MyClass:4294967294:IndexedQuery: Indexed query failed.".as_ptr();
    __ignore_type::op_assign::<Maybe<u32>>(
        ignore_.p(),
        &Object::GetPropertyAttributes(
            Local::<Object>::op_arrow(&raw const obj),
            ctx,
            Local::<Value>::new_T_373::<Integer>(v8_uint(0xfffffffe)),
        ),
    );
    CheckMessage(try_catch, expected);
    __ignore_type::op_assign::<Maybe<bool>>(
        ignore_.p(),
        &Object::HasOwnProperty_Local_Name(
            Local::<Object>::op_arrow(&raw const obj),
            ctx,
            Local::<Name>::new_T_373::<String_>(v8_str(c"4294967294".as_ptr())),
        ),
    );
    CheckMessage(try_catch, expected);
    __ignore_type::op_assign::<Local<Value>>(ignore_.p(), &CompileRun(c"Object.hasOwn(obj, 0xfffffffe);".as_ptr()));
    CheckMessage(try_catch, expected);
    expected = c"MyClass:4294967295:NamedQuery: Named query failed.".as_ptr();
    __ignore_type::op_assign::<Maybe<u32>>(
        ignore_.p(),
        &Object::GetPropertyAttributes(
            Local::<Object>::op_arrow(&raw const obj),
            ctx,
            Local::<Value>::new_T_373::<Integer>(v8_uint(0xffffffff)),
        ),
    );
    CheckMessage(try_catch, expected);
    __ignore_type::op_assign::<Maybe<bool>>(
        ignore_.p(),
        &Object::HasOwnProperty_Local_Name(
            Local::<Object>::op_arrow(&raw const obj),
            ctx,
            Local::<Name>::new_T_373::<String_>(v8_str(c"4294967295".as_ptr())),
        ),
    );
    CheckMessage(try_catch, expected);
    __ignore_type::op_assign::<Local<Value>>(ignore_.p(), &CompileRun(c"Object.hasOwn(obj, 0xffffffff);".as_ptr()));
    CheckMessage(try_catch, expected);
    //
    // Check getter callbacks.
    //
    expected = c"MyClass:foo:NamedGetter: Named getter failed.".as_ptr();
    __ignore_type::op_assign::<MaybeLocal<Value>>(
        ignore_.p(),
        &Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&raw const obj),
            ctx,
            Local::<Value>::new_T_373::<String_>(v8_str(c"foo".as_ptr())),
        ),
    );
    CheckMessage(try_catch, expected);
    __ignore_type::op_assign::<Local<Value>>(ignore_.p(), &CompileRun(c"obj.foo".as_ptr()));
    CheckMessage(try_catch, expected);
    __ignore_type::op_assign::<Local<Value>>(ignore_.p(), &CompileRun(c"obj['foo']".as_ptr()));
    CheckMessage(try_catch, expected);
    expected = c"MyClass:1:IndexedGetter: Indexed getter failed.".as_ptr();
    __ignore_type::op_assign::<MaybeLocal<Value>>(
        ignore_.p(),
        &Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&raw const obj),
            ctx,
            Local::<Value>::new_T_373::<Integer>(v8_uint(1)),
        ),
    );
    CheckMessage(try_catch, expected);
    __ignore_type::op_assign::<Local<Value>>(ignore_.p(), &CompileRun(c"obj[1]".as_ptr()));
    CheckMessage(try_catch, expected);
    expected = c"MyClass:4294967294:IndexedGetter: Indexed getter failed.".as_ptr();
    __ignore_type::op_assign::<MaybeLocal<Value>>(
        ignore_.p(),
        &Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&raw const obj),
            ctx,
            Local::<Value>::new_T_373::<Integer>(v8_uint(0xfffffffe)),
        ),
    );
    CheckMessage(try_catch, expected);
    __ignore_type::op_assign::<Local<Value>>(ignore_.p(), &CompileRun(c"obj[0xfffffffe]".as_ptr()));
    CheckMessage(try_catch, expected);
    expected = c"MyClass:4294967295:NamedGetter: Named getter failed.".as_ptr();
    __ignore_type::op_assign::<MaybeLocal<Value>>(
        ignore_.p(),
        &Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&raw const obj),
            ctx,
            Local::<Value>::new_T_373::<Integer>(v8_uint(0xffffffff)),
        ),
    );
    CheckMessage(try_catch, expected);
    __ignore_type::op_assign::<Local<Value>>(ignore_.p(), &CompileRun(c"obj[0xffffffff]".as_ptr()));
    CheckMessage(try_catch, expected);
    __ignore_type::op_assign::<Local<Value>>(ignore_.p(), &CompileRun(c"obj[4294967295]".as_ptr()));
    CheckMessage(try_catch, expected);
    //
    // Check setter callbacks.
    //
    let value = Local::<Value>::new_T_373::<String_>(v8_str(c"value".as_ptr()));
    expected = c"MyClass:foo:NamedSetter: Named setter failed.".as_ptr();
    __ignore_type::op_assign::<Maybe<bool>>(
        ignore_.p(),
        &Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&raw const obj),
            ctx,
            Local::<Value>::new_T_373::<String_>(v8_str(c"foo".as_ptr())),
            value,
        ),
    );
    CheckMessage(try_catch, expected);
    __ignore_type::op_assign::<Local<Value>>(ignore_.p(), &CompileRun(c"obj.foo = 42;".as_ptr()));
    CheckMessage(try_catch, expected);
    __ignore_type::op_assign::<Local<Value>>(ignore_.p(), &CompileRun(c"obj['foo'] = 42;".as_ptr()));
    CheckMessage(try_catch, expected);
    expected = c"MyClass:1:IndexedSetter: Indexed setter failed.".as_ptr();
    __ignore_type::op_assign::<Maybe<bool>>(
        ignore_.p(),
        &Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&raw const obj),
            ctx,
            Local::<Value>::new_T_373::<Integer>(v8_uint(1)),
            value,
        ),
    );
    CheckMessage(try_catch, expected);
    __ignore_type::op_assign::<Local<Value>>(ignore_.p(), &CompileRun(c"obj[1] = 42;".as_ptr()));
    CheckMessage(try_catch, expected);
    expected = c"MyClass:4294967294:IndexedSetter: Indexed setter failed.".as_ptr();
    __ignore_type::op_assign::<Maybe<bool>>(
        ignore_.p(),
        &Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&raw const obj),
            ctx,
            Local::<Value>::new_T_373::<Integer>(v8_uint(0xfffffffe)),
            value,
        ),
    );
    CheckMessage(try_catch, expected);
    __ignore_type::op_assign::<Local<Value>>(ignore_.p(), &CompileRun(c"obj[0xfffffffe] = 42;".as_ptr()));
    CheckMessage(try_catch, expected);
    expected = c"MyClass:4294967295:NamedSetter: Named setter failed.".as_ptr();
    __ignore_type::op_assign::<Maybe<bool>>(
        ignore_.p(),
        &Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&raw const obj),
            ctx,
            Local::<Value>::new_T_373::<Integer>(v8_uint(0xffffffff)),
            value,
        ),
    );
    CheckMessage(try_catch, expected);
    __ignore_type::op_assign::<Local<Value>>(ignore_.p(), &CompileRun(c"obj[0xffffffff] = 42;".as_ptr()));
    CheckMessage(try_catch, expected);
    //
    // Check deleter callbacks.
    //
    expected = c"MyClass:foo:NamedDeleter: Named deleter failed.".as_ptr();
    __ignore_type::op_assign::<Maybe<bool>>(
        ignore_.p(),
        &Object::Delete_Local_Value(
            Local::<Object>::op_arrow(&raw const obj),
            ctx,
            Local::<Value>::new_T_373::<String_>(v8_str(c"foo".as_ptr())),
        ),
    );
    CheckMessage(try_catch, expected);
    __ignore_type::op_assign::<Local<Value>>(ignore_.p(), &CompileRun(c"delete obj.foo;".as_ptr()));
    CheckMessage(try_catch, expected);
    __ignore_type::op_assign::<Local<Value>>(ignore_.p(), &CompileRun(c"delete obj['foo'];".as_ptr()));
    CheckMessage(try_catch, expected);
    expected = c"MyClass:1:IndexedDeleter: Indexed deleter failed.".as_ptr();
    __ignore_type::op_assign::<Maybe<bool>>(
        ignore_.p(),
        &Object::Delete_Local_Value(
            Local::<Object>::op_arrow(&raw const obj),
            ctx,
            Local::<Value>::new_T_373::<String_>(v8_str(c"1".as_ptr())),
        ),
    );
    CheckMessage(try_catch, expected);
    __ignore_type::op_assign::<Local<Value>>(ignore_.p(), &CompileRun(c"delete obj[1];".as_ptr()));
    CheckMessage(try_catch, expected);
    expected = c"MyClass:4294967294:IndexedDeleter: Indexed deleter failed.".as_ptr();
    __ignore_type::op_assign::<Maybe<bool>>(
        ignore_.p(),
        &Object::Delete_Local_Value(
            Local::<Object>::op_arrow(&raw const obj),
            ctx,
            Local::<Value>::new_T_373::<String_>(v8_str(c"4294967294".as_ptr())),
        ),
    );
    CheckMessage(try_catch, expected);
    __ignore_type::op_assign::<Local<Value>>(ignore_.p(), &CompileRun(c"delete obj[0xfffffffe];".as_ptr()));
    CheckMessage(try_catch, expected);
    expected = c"MyClass:4294967295:NamedDeleter: Named deleter failed.".as_ptr();
    __ignore_type::op_assign::<Maybe<bool>>(
        ignore_.p(),
        &Object::Delete_Local_Value(
            Local::<Object>::op_arrow(&raw const obj),
            ctx,
            Local::<Value>::new_T_373::<String_>(v8_str(c"4294967295".as_ptr())),
        ),
    );
    CheckMessage(try_catch, expected);
    __ignore_type::op_assign::<Local<Value>>(ignore_.p(), &CompileRun(c"delete obj[0xffffffff];".as_ptr()));
    CheckMessage(try_catch, expected);
    //
    // Check descriptor callbacks.
    //
    expected = if is_descriptor_callback_available {
        c"MyClass:foo:NamedDescriptor: Named descriptor failed.".as_ptr()
    } else {
        c"MyClass:foo:NamedQuery: Named query failed.".as_ptr()
    };
    __ignore_type::op_assign::<MaybeLocal<Value>>(
        ignore_.p(),
        &Object::GetOwnPropertyDescriptor(
            Local::<Object>::op_arrow(&raw const obj),
            ctx,
            Local::<Name>::new_T_373::<String_>(v8_str(c"foo".as_ptr())),
        ),
    );
    CheckMessage(try_catch, expected);
    __ignore_type::op_assign::<Local<Value>>(
        ignore_.p(),
        &CompileRun(c"Object.getOwnPropertyDescriptor(obj, 'foo');".as_ptr()),
    );
    CheckMessage(try_catch, expected);
    expected = if is_descriptor_callback_available {
        c"MyClass:1:IndexedDescriptor: Indexed descriptor failed.".as_ptr()
    } else {
        c"MyClass:1:IndexedQuery: Indexed query failed.".as_ptr()
    };
    __ignore_type::op_assign::<MaybeLocal<Value>>(
        ignore_.p(),
        &Object::GetOwnPropertyDescriptor(
            Local::<Object>::op_arrow(&raw const obj),
            ctx,
            Local::<Name>::new_T_373::<String_>(v8_str(c"1".as_ptr())),
        ),
    );
    CheckMessage(try_catch, expected);
    __ignore_type::op_assign::<Local<Value>>(
        ignore_.p(),
        &CompileRun(c"Object.getOwnPropertyDescriptor(obj, 1);".as_ptr()),
    );
    CheckMessage(try_catch, expected);
    expected = if is_descriptor_callback_available {
        c"MyClass:4294967294:IndexedDescriptor: Indexed descriptor failed.".as_ptr()
    } else {
        c"MyClass:4294967294:IndexedQuery: Indexed query failed.".as_ptr()
    };
    __ignore_type::op_assign::<MaybeLocal<Value>>(
        ignore_.p(),
        &Object::GetOwnPropertyDescriptor(
            Local::<Object>::op_arrow(&raw const obj),
            ctx,
            Local::<Name>::new_T_373::<String_>(v8_str(c"4294967294".as_ptr())),
        ),
    );
    CheckMessage(try_catch, expected);
    __ignore_type::op_assign::<Local<Value>>(
        ignore_.p(),
        &CompileRun(c"Object.getOwnPropertyDescriptor(obj, 0xfffffffe);".as_ptr()),
    );
    CheckMessage(try_catch, expected);
    expected = if is_descriptor_callback_available {
        c"MyClass:4294967295:NamedDescriptor: Named descriptor failed.".as_ptr()
    } else {
        c"MyClass:4294967295:NamedQuery: Named query failed.".as_ptr()
    };
    __ignore_type::op_assign::<MaybeLocal<Value>>(
        ignore_.p(),
        &Object::GetOwnPropertyDescriptor(
            Local::<Object>::op_arrow(&raw const obj),
            ctx,
            Local::<Name>::new_T_373::<String_>(v8_str(c"4294967295".as_ptr())),
        ),
    );
    CheckMessage(try_catch, expected);
    __ignore_type::op_assign::<Local<Value>>(
        ignore_.p(),
        &CompileRun(c"Object.getOwnPropertyDescriptor(obj, 0xffffffff);".as_ptr()),
    );
    CheckMessage(try_catch, expected);
    //
    // Check definer callbacks.
    //
    (*config).set_query_should_throw(false);
    (*config).set_getter_should_throw(false);
    (*config).set_descriptor_should_throw(false);
    {
        let value = Local::<Value>::new_T_373::<String_>(v8_str(c"value".as_ptr()));
        rt::local!(descriptor, PropertyDescriptor);
        PropertyDescriptor::ctor_Local_Value(descriptor, value);
        let _descriptor = rt::guard(descriptor);
        expected = c"MyClass:foo:NamedDefiner: Named definer failed.".as_ptr();
        __ignore_type::op_assign::<Maybe<bool>>(
            ignore_.p(),
            &Object::DefineOwnProperty(
                Local::<Object>::op_arrow(&raw const obj),
                ctx,
                Local::<Name>::new_T_373::<String_>(v8_str(c"foo".as_ptr())),
                value,
                None_,
            ),
        );
        CheckMessage(try_catch, expected);
        __ignore_type::op_assign::<Maybe<bool>>(
            ignore_.p(),
            &Object::DefineProperty(
                Local::<Object>::op_arrow(&raw const obj),
                ctx,
                Local::<Name>::new_T_373::<String_>(v8_str(c"foo".as_ptr())),
                descriptor,
            ),
        );
        CheckMessage(try_catch, expected);
        __ignore_type::op_assign::<Local<Value>>(
            ignore_.p(),
            &CompileRun(c"Object.defineProperty(obj, 'foo', {});".as_ptr()),
        );
        CheckMessage(try_catch, expected);
        expected = c"MyClass:1:IndexedDefiner: Indexed definer failed.".as_ptr();
        __ignore_type::op_assign::<Maybe<bool>>(
            ignore_.p(),
            &Object::DefineOwnProperty(
                Local::<Object>::op_arrow(&raw const obj),
                ctx,
                Local::<Name>::new_T_373::<String_>(v8_str(c"1".as_ptr())),
                value,
                None_,
            ),
        );
        CheckMessage(try_catch, expected);
        __ignore_type::op_assign::<Maybe<bool>>(
            ignore_.p(),
            &Object::DefineProperty(
                Local::<Object>::op_arrow(&raw const obj),
                ctx,
                Local::<Name>::new_T_373::<String_>(v8_str(c"1".as_ptr())),
                descriptor,
            ),
        );
        CheckMessage(try_catch, expected);
        __ignore_type::op_assign::<Local<Value>>(
            ignore_.p(),
            &CompileRun(c"Object.defineProperty(obj, 1, {});".as_ptr()),
        );
        CheckMessage(try_catch, expected);
        expected = c"MyClass:4294967294:IndexedDefiner: Indexed definer failed.".as_ptr();
        __ignore_type::op_assign::<Maybe<bool>>(
            ignore_.p(),
            &Object::DefineOwnProperty(
                Local::<Object>::op_arrow(&raw const obj),
                ctx,
                Local::<Name>::new_T_373::<String_>(v8_str(c"4294967294".as_ptr())),
                value,
                None_,
            ),
        );
        CheckMessage(try_catch, expected);
        __ignore_type::op_assign::<Maybe<bool>>(
            ignore_.p(),
            &Object::DefineProperty(
                Local::<Object>::op_arrow(&raw const obj),
                ctx,
                Local::<Name>::new_T_373::<String_>(v8_str(c"4294967294".as_ptr())),
                descriptor,
            ),
        );
        CheckMessage(try_catch, expected);
        __ignore_type::op_assign::<Local<Value>>(
            ignore_.p(),
            &CompileRun(c"Object.defineProperty(obj, 0xfffffffe, {});".as_ptr()),
        );
        CheckMessage(try_catch, expected);
        expected = c"MyClass:4294967295:NamedDefiner: Named definer failed.".as_ptr();
        __ignore_type::op_assign::<Maybe<bool>>(
            ignore_.p(),
            &Object::DefineOwnProperty(
                Local::<Object>::op_arrow(&raw const obj),
                ctx,
                Local::<Name>::new_T_373::<String_>(v8_str(c"4294967295".as_ptr())),
                value,
                None_,
            ),
        );
        CheckMessage(try_catch, expected);
        __ignore_type::op_assign::<Maybe<bool>>(
            ignore_.p(),
            &Object::DefineProperty(
                Local::<Object>::op_arrow(&raw const obj),
                ctx,
                Local::<Name>::new_T_373::<String_>(v8_str(c"4294967295".as_ptr())),
                descriptor,
            ),
        );
        CheckMessage(try_catch, expected);
        __ignore_type::op_assign::<Local<Value>>(
            ignore_.p(),
            &CompileRun(c"Object.defineProperty(obj, 0xffffffff, {});".as_ptr()),
        );
        CheckMessage(try_catch, expected);
    }
}

/// Can't use THREADED_TEST because this test requires setting an exception
/// preprocessing callback which might be observable in other tests.
pub unsafe fn TestPreprocessExceptionFromInterceptorsWithoutDescriptorCallback() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).experimental_report_exceptions_from_callbacks, true);
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ctor = FunctionTemplate::New(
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
    FunctionTemplate::SetClassName(Local::<FunctionTemplate>::op_arrow(&raw const ctor), v8_str(c"MyClass".as_ptr()));
    let obj_template = FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const ctor));
    Isolate::SetExceptionPropagationCallback(isolate, Some(PreprocessExceptionTestCallback));
    let mut config = PreprocessExceptionTestConfig::new();
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const obj_template),
        &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
            Some(PETNamedGetter_plain),
            Some(PETNamedSetter_plain),
            Some(PETNamedQuery_plain),
            Some(PETNamedDeleter_plain),
            /* enumerator */ None,
            Some(PETNamedDefiner_plain),
            /* descriptor */ None,
            Local::<Data>::new_T_373::<External>(MakeData(isolate, &raw mut config as *mut rt::c_void)),
            property_handler_flags::kNone,
        ),
    );
    ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
        Local::<ObjectTemplate>::op_arrow(&raw const obj_template),
        &IndexedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
            Some(PETIndexedGetter),
            Some(PETIndexedSetter_plain),
            Some(PETIndexedQuery),
            Some(PETIndexedDeleter),
            /* enumerator */ None,
            Some(PETIndexedDefiner),
            /* descriptor */ None,
            Local::<Data>::new_T_373::<External>(MakeData(isolate, &raw mut config as *mut rt::c_void)),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let ctx = LocalContext::local(env);
    let obj = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
        Local::<ObjectTemplate>::op_arrow(&raw const obj_template),
        ctx,
    ));
    let global = Context::Global(Local::<Context>::op_arrow(&raw const ctx));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&raw const global),
        ctx,
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(obj),
    ));
    let is_descriptor_callback_available = false;
    TestPreprocessExceptionFromInterceptors(isolate, &raw mut config, ctx, obj, is_descriptor_callback_available);
}

pub static register_test_PreprocessExceptionFromInterceptorsWithoutDescriptorCallback: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_PreprocessExceptionFromInterceptorsWithoutDescriptorCallback() {
    CcTest::ctor(
        register_test_PreprocessExceptionFromInterceptorsWithoutDescriptorCallback.p(),
        Some(TestPreprocessExceptionFromInterceptorsWithoutDescriptorCallback),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"PreprocessExceptionFromInterceptorsWithoutDescriptorCallback".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_PreprocessExceptionFromInterceptorsWithoutDescriptorCallback.p());
}

/// Can't use THREADED_TEST because this test requires setting an exception
/// preprocessing callback which might be observable in other tests.
pub unsafe fn TestPreprocessExceptionFromInterceptorsWithDescriptorCallback() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).experimental_report_exceptions_from_callbacks, true);
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ctor = FunctionTemplate::New(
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
    FunctionTemplate::SetClassName(Local::<FunctionTemplate>::op_arrow(&raw const ctor), v8_str(c"MyClass".as_ptr()));
    let obj_template = FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const ctor));
    Isolate::SetExceptionPropagationCallback(isolate, Some(PreprocessExceptionTestCallback));
    let mut config = PreprocessExceptionTestConfig::new();
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const obj_template),
        &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
            Some(PETNamedGetter_plain),
            Some(PETNamedSetter_plain),
            Some(PETNamedQuery_plain),
            Some(PETNamedDeleter_plain),
            /* enumerator */ None,
            Some(PETNamedDefiner_plain),
            Some(PETNamedDescriptor_plain),
            Local::<Data>::new_T_373::<External>(MakeData(isolate, &raw mut config as *mut rt::c_void)),
            property_handler_flags::kNone,
        ),
    );
    ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
        Local::<ObjectTemplate>::op_arrow(&raw const obj_template),
        &IndexedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
            Some(PETIndexedGetter),
            Some(PETIndexedSetter_plain),
            Some(PETIndexedQuery),
            Some(PETIndexedDeleter),
            /* enumerator */ None,
            Some(PETIndexedDefiner),
            Some(PETIndexedDescriptor),
            Local::<Data>::new_T_373::<External>(MakeData(isolate, &raw mut config as *mut rt::c_void)),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let ctx = LocalContext::local(env);
    let obj = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
        Local::<ObjectTemplate>::op_arrow(&raw const obj_template),
        ctx,
    ));
    let global = Context::Global(Local::<Context>::op_arrow(&raw const ctx));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&raw const global),
        ctx,
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(obj),
    ));
    let is_descriptor_callback_available = true;
    TestPreprocessExceptionFromInterceptors(isolate, &raw mut config, ctx, obj, is_descriptor_callback_available);
}

pub static register_test_PreprocessExceptionFromInterceptorsWithDescriptorCallback: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_PreprocessExceptionFromInterceptorsWithDescriptorCallback() {
    CcTest::ctor(
        register_test_PreprocessExceptionFromInterceptorsWithDescriptorCallback.p(),
        Some(TestPreprocessExceptionFromInterceptorsWithDescriptorCallback),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"PreprocessExceptionFromInterceptorsWithDescriptorCallback".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_PreprocessExceptionFromInterceptorsWithDescriptorCallback.p());
}

pub unsafe fn InvokeArgAndMaybeThrowCallback(info: *const FunctionCallbackInfo<Value>) {
    let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    if FunctionCallbackInfo::<Value>::Length(info) > 0
        && Value::IsFunction(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0)))
    {
        let context = Isolate::GetCurrentContext(isolate);
        __ignore_type::op_assign::<MaybeLocal<Value>>(
            ignore_.p(),
            &Function::Call(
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
            ),
        );
    }
    if FunctionCallbackInfo::<Value>::Length(info) > 1
        && Value::IsTrue(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 1)))
    {
        Isolate::ThrowError_i8_array_ref::<23, 23>(isolate, c"Direct callback error.".as_ptr() as *const [i8; 23]);
    }
}

pub unsafe fn UnwindInnerStackThenThrowGetter(
    name: Local<Name>,
    info: *const PropertyCallbackInfo<Value>,
) -> Intercepted {
    let isolate = PropertyCallbackInfo::<Value>::GetIsolate::<
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    let ctx = Isolate::GetCurrentContext(isolate);
    MaybeLocal::<Value>::ToLocalChecked(&mut CompileRun_Local_Context_i8_ptr(
        ctx,
        c"try { globalThis.stress_throw(); } catch {}".as_ptr(),
    ));
    Isolate::ThrowError_i8_array_ref::<21, 21>(isolate, c"After nested unwind.".as_ptr() as *const [i8; 21]);
    intercepted::kYes
}

pub unsafe fn UnwindInnerStackThenThrowGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    UnwindInnerStackThenThrowGetter(rt::same_bytes(p0), p1)
}

pub unsafe fn SecondaryStackFastApiCallback_plain(p0: usize, p1: i32, p2: *mut FastApiCallbackOptions) {
    SecondaryStackFastApiCallback(rt::same_bytes(p0), p1, *p2)
}

pub unsafe fn SecondaryStackFastApiCallback(receiver: Local<Object>, mode: i32, options: FastApiCallbackOptions) {
    let isolate = options.isolate;
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    if mode == 1 || mode == 3 {
        let ctx = Isolate::GetCurrentContext(isolate);
        let holder_name: *const i8 =
            if mode == 1 { c"interceptor_obj".as_ptr() } else { c"unwind_interceptor_obj".as_ptr() };
        let obj = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const ctx))),
            ctx,
            Local::<Value>::new_T_373::<String_>(v8_str(holder_name)),
        ))
        .v8_As_const_432_fa655::<Object>();
        __ignore_type::op_assign::<MaybeLocal<Value>>(
            ignore_.p(),
            &Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&raw const obj),
                ctx,
                Local::<Value>::new_T_373::<String_>(v8_str(c"prop".as_ptr())),
            ),
        );
    } else if mode == 2 {
        Isolate::ThrowError_i8_array_ref::<16, 16>(isolate, c"Fast API error.".as_ptr() as *const [i8; 16]);
    }
}

pub unsafe fn SecondaryStackSlowApiCallback(info: *const FunctionCallbackInfo<Value>) {
    let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ctx = Isolate::GetCurrentContext(isolate);
    let mode = Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
        Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0)),
        ctx,
    ));
    rt::check!(mode == 1 || mode == 3, V8_Fatal, c"mode == 1 || mode == 3");
    let holder_name: *const i8 =
        if mode == 1 { c"interceptor_obj".as_ptr() } else { c"unwind_interceptor_obj".as_ptr() };
    let obj = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const ctx))),
        ctx,
        Local::<Value>::new_T_373::<String_>(v8_str(holder_name)),
    ))
    .v8_As_const_432_fa655::<Object>();
    __ignore_type::op_assign::<MaybeLocal<Value>>(
        ignore_.p(),
        &Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&raw const obj),
            ctx,
            Local::<Value>::new_T_373::<String_>(v8_str(c"prop".as_ptr())),
        ),
    );
}

pub unsafe fn RunPreprocessExceptionOnWasmSecondaryStackTest(
    isolate: *mut Isolate,
    reserved_pages: *mut rt::c_void,
    reserve_size: usize,
) {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    Isolate::SetExceptionPropagationCallback(isolate, Some(PreprocessExceptionTestCallback));
    let ctor = FunctionTemplate::New(
        isolate,
        Some(InvokeArgAndMaybeThrowCallback),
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
    FunctionTemplate::SetClassName(Local::<FunctionTemplate>::op_arrow(&raw const ctor), v8_str(c"MyClass".as_ptr()));
    let mut pet_config = PreprocessExceptionTestConfig::new();
    pet_config.set_getter_should_throw(true);
    let interceptor_ctor = FunctionTemplate::New(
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
    FunctionTemplate::SetClassName(
        Local::<FunctionTemplate>::op_arrow(&raw const interceptor_ctor),
        v8_str(c"InterceptorHolder".as_ptr()),
    );
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const interceptor_ctor,
        ))),
        &NamedPropertyHandlerConfiguration::new(
            Some(PETNamedGetter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new_T_373::<External>(MakeData(isolate, &raw mut pet_config as *mut rt::c_void)),
            property_handler_flags::kNone,
        ),
    );
    let unwind_interceptor_ctor = FunctionTemplate::New(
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
    FunctionTemplate::SetClassName(
        Local::<FunctionTemplate>::op_arrow(&raw const unwind_interceptor_ctor),
        v8_str(c"UnwindHolder".as_ptr()),
    );
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const unwind_interceptor_ctor,
        ))),
        &NamedPropertyHandlerConfiguration::new(
            Some(UnwindInnerStackThenThrowGetter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    let c_func = CFunction::v8_Make_fn_fn_Int64Representation_405_161ef(
        Some(SecondaryStackFastApiCallback_plain),
        c_function_info_int64_representation::kNumber,
    );
    let fast_api_tpl = FunctionTemplate::New(
        isolate,
        Some(SecondaryStackSlowApiCallback),
        Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
        Local::<Signature>::new(),
        1,
        constructor_behavior::kThrow,
        side_effect_type::kHasSideEffect,
        &raw const c_func,
        0,
        0,
        0,
    );
    let ctx = Context::New(
        isolate,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::new(),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, ctx);
    let _context_scope = rt::guard(context_scope);
    let global = Context::Global(Local::<Context>::op_arrow(&raw const ctx));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&raw const global),
        ctx,
        Local::<Value>::new_T_373::<String_>(v8_str(c"MyClass".as_ptr())),
        Local::<Value>::new_T_373::<Function>(MaybeLocal::<Function>::ToLocalChecked(
            &mut FunctionTemplate::GetFunction(Local::<FunctionTemplate>::op_arrow(&raw const ctor), ctx),
        )),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&raw const global),
        ctx,
        Local::<Value>::new_T_373::<String_>(v8_str(c"interceptor_obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const interceptor_ctor),
            )),
            ctx,
        ))),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&raw const global),
        ctx,
        Local::<Value>::new_T_373::<String_>(v8_str(c"unwind_interceptor_obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const unwind_interceptor_ctor),
            )),
            ctx,
        ))),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&raw const global),
        ctx,
        Local::<Value>::new_T_373::<String_>(v8_str(c"fast_api".as_ptr())),
        Local::<Value>::new_T_373::<Function>(MaybeLocal::<Function>::ToLocalChecked(
            &mut FunctionTemplate::GetFunction(Local::<FunctionTemplate>::op_arrow(&raw const fast_api_tpl), ctx),
        )),
    ));
    // 0: (externref) -> ()
    // 1: (externref, i32) -> i32
    // 2: (i32) -> ()
    // 3: (externref, externref) -> i32
    // 4: (i32) -> externref
    // probe(exn, s): charCodeAt(s, 0) + (try_table { throw exn },
    // charCodeAt(s, 0))
    // call_fast(mode): try_table (catch tag 0) { fast_api(mode) }
    MaybeLocal::<Value>::ToLocalChecked(&mut CompileRun_Local_Context_i8_ptr(ctx, c"const vec = (...b) => [b.length, ...b];const str = s => vec(...Array.from(s, c => c.charCodeAt(0)));const bytes = new Uint8Array([  0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00,  1, ...vec(5,    0x60, 1, 0x6f, 0,    0x60, 2, 0x6f, 0x7f, 1, 0x7f,    0x60, 1, 0x7f, 0,    0x60, 2, 0x6f, 0x6f, 1, 0x7f,    0x60, 1, 0x7f, 1, 0x6f),  2, ...vec(3,    ...str('m'), ...str('tag'), 4, 0, 0,    ...str('wasm:js-string'), ...str('charCodeAt'), 0, 1,    ...str('m'), ...str('fast_api'), 0, 2),  3, ...vec(2, 3, 4),  7, ...vec(2,    ...str('probe'), 0, 2,    ...str('call_fast'), 0, 3),  10, ...vec(2,    ...vec(0,      0x20, 1, 0x41, 0, 0x10, 0,      0x02, 0x40, 0x1f, 0x40, 1, 0x02, 0,        0x20, 0, 0x08, 0,      0x0b, 0x0b,      0x20, 1, 0x41, 0, 0x10, 0,      0x6a, 0x0b),    ...vec(0,      0x02, 0x6f, 0x1f, 0x40, 1, 0x00, 0, 0,        0x20, 0, 0x10, 1,      0x0b, 0xd0, 0x6f, 0x0b, 0x0b))]);const mod = new WebAssembly.Module(bytes, {builtins: ['js-string']});const inst = new WebAssembly.Instance(mod, {  m: {tag: WebAssembly.JSTag, fast_api: globalThis.fast_api}});globalThis.probe_raw = inst.exports.probe;globalThis.promising_probe = WebAssembly.promising(inst.exports.probe);globalThis.promising_call_fast =    WebAssembly.promising(inst.exports.call_fast);".as_ptr()));
    if !(*v8_flags.p()).liftoff_only.to_bool() && !(*v8_flags.p()).disable_optimizing_compilers.to_bool() {
        MaybeLocal::<Value>::ToLocalChecked(&mut CompileRun_Local_Context_i8_ptr(
            ctx,
            c"%WasmTierUpFunction(globalThis.probe_raw);".as_ptr(),
        ));
    }
    if !reserved_pages.is_null() {
        let this_1 = GetPlatformPageAllocator();
        rt::check!(
            ((**(this_1 as *const *const PageAllocator_vtable)).FreePages)(this_1, reserved_pages, reserve_size),
            V8_Fatal,
            c"i::GetPlatformPageAllocator()->FreePages(reserved_pages, reserve_size)"
        );
    }
    // 1. Wasm `throw` caught locally on a JSPI secondary stack inside an API
    // callback must NOT trigger ExceptionPropagationCallback (nor run JS getters
    // that transition `s` into a ThinString mid-function).
    MaybeLocal::<Value>::ToLocalChecked(&mut CompileRun_Local_Context_i8_ptr(ctx, c"globalThis.getter_ran = false;const key = {['A'.repeat(32)]: 1};const s = String.fromCharCode(...new Array(32).fill(65));%SimulateNewspaceFull();const exn = {  get message() {    ({})[s];    globalThis.getter_ran = true;    return 'wasm error';  }};globalThis.probe_result = -1;new MyClass(() => {  promising_probe(exn, s).then(v => {    globalThis.probe_result = v;  });}, false);".as_ptr()));
    Isolate::PerformMicrotaskCheckpoint(isolate);
    rt::check!(
        Value::BooleanValue(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut CompileRun_Local_Context_i8_ptr(
                ctx,
                c"!globalThis.getter_ran".as_ptr()
            ))),
            isolate
        ),
        V8_Fatal,
        c"CompileRun(ctx, \"!globalThis.getter_ran\") .ToLocalChecked() ->BooleanValue(isolate)"
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        130,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut CompileRun_Local_Context_i8_ptr(
                ctx,
                c"globalThis.probe_result".as_ptr(),
            ))),
            ctx,
        )),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"130 == CompileRun(ctx, \"globalThis.probe_result\") .ToLocalChecked() ->Int32Value(ctx) .FromJust()"
    );
    // 2. An exception thrown directly by the API callback on the central stack
    // after the JSPI call returns must still be preprocessed.
    {
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(try_catch, isolate);
        let _try_catch = rt::guard(try_catch);
        __ignore_type::op_assign::<MaybeLocal<Value>>(
            ignore_.p(),
            &CompileRun_Local_Context_i8_ptr(
                ctx,
                c"new MyClass(() => promising_probe({message: 'inner'}, 'B'.repeat(32)),            true);".as_ptr(),
            ),
        );
        CheckMessage(try_catch, c":MyClass:Constructor: Direct callback error.".as_ptr());
    }
    // 3. An API interceptor invoked from C++ while the topmost V8 frame is on a
    // JSPI secondary stack must still have its direct exception preprocessed.
    MaybeLocal::<Value>::ToLocalChecked(&mut CompileRun_Local_Context_i8_ptr(ctx, c"globalThis.caught_msg = '';new MyClass(() => {  promising_call_fast(1).then(e => {    globalThis.caught_msg = e.message;  });}, false);".as_ptr()));
    Isolate::PerformMicrotaskCheckpoint(isolate);
    {
        let msg = MaybeLocal::<Value>::ToLocalChecked(&mut CompileRun_Local_Context_i8_ptr(
            ctx,
            c"globalThis.caught_msg".as_ptr(),
        ));
        rt::local!(utf8, String__Utf8Value);
        String__Utf8Value::ctor(utf8, isolate, msg);
        let _utf8 = rt::guard(utf8);
        let _cmp: bool = {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_2.p(), String__Utf8Value::op_deref(utf8), rt::zeroed!(allocator<i8>));
            CmpEQImpl_string_ref_string_ref(t_2.live(), {
                <basic_string<i8>>::ctor_0(
                    t_3.p(),
                    c"InterceptorHolder:prop:NamedGetter: Named getter failed.".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_3.live()
            })
        };
        rt::check!(
            _cmp,
            V8_Fatal,
            c"std::string(*utf8) == std::string( \"InterceptorHolder:prop:NamedGetter: Named getter failed.\")"
        );
    }
    // 4. A direct ThrowError inside a Wasm Fast API call (WASM_TO_JS frame on the
    // JSPI secondary stack) must not crash or be misattributed to an outer API
    // callback.
    if (*v8_flags.p()).turbo_fast_api_calls.to_bool() {
        MaybeLocal::<Value>::ToLocalChecked(&mut CompileRun_Local_Context_i8_ptr(ctx, c"globalThis.caught_msg = '';new MyClass(() => {  promising_call_fast(2).then(e => {    globalThis.caught_msg = e.message;  });}, false);".as_ptr()));
        Isolate::PerformMicrotaskCheckpoint(isolate);
        let msg = MaybeLocal::<Value>::ToLocalChecked(&mut CompileRun_Local_Context_i8_ptr(
            ctx,
            c"globalThis.caught_msg".as_ptr(),
        ));
        rt::local!(utf8, String__Utf8Value);
        String__Utf8Value::ctor(utf8, isolate, msg);
        let _utf8_2 = rt::guard(utf8);
        let _cmp: bool = {
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_4.p(), String__Utf8Value::op_deref(utf8), rt::zeroed!(allocator<i8>));
            CmpEQImpl_string_ref_string_ref(t_4.live(), {
                <basic_string<i8>>::ctor_0(t_5.p(), c"Fast API error.".as_ptr(), rt::zeroed!(allocator<i8>));
                t_5.live()
            })
        };
        rt::check!(_cmp, V8_Fatal, c"std::string(*utf8) == std::string(\"Fast API error.\")");
    }
    // 5. Unwinding an inner secondary stack across a stack boundary via
    // UnwindAndFindHandler() inside an API callback must restore
    // thread_local_top()->central_stack_sp_ to the outer secondary stack's entry
    // SP, so a subsequent direct throw from that API callback is still
    // preprocessed.
    {
        rt::local!(stress_switch, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            stress_switch,
            &raw mut (*v8_flags.p()).stress_wasm_stack_switching,
            true,
        );
        let _stress_switch = rt::guard(stress_switch);
        MaybeLocal::<Value>::ToLocalChecked(&mut CompileRun_Local_Context_i8_ptr(ctx, c"const stress_bytes = new Uint8Array([  0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00,  1, ...vec(1, 0x60, 0, 0),  3, ...vec(1, 0),  7, ...vec(1, ...str('stress_throw'), 0, 0),  10, ...vec(1, ...vec(0, 0x00, 0x0b))]);globalThis.stress_throw =    new WebAssembly.Instance(new WebAssembly.Module(stress_bytes))        .exports.stress_throw;globalThis.caught_msg = '';new MyClass(() => {  promising_call_fast(3).then(e => {    globalThis.caught_msg = e.message;  });}, false);".as_ptr()));
        Isolate::PerformMicrotaskCheckpoint(isolate);
        let msg = MaybeLocal::<Value>::ToLocalChecked(&mut CompileRun_Local_Context_i8_ptr(
            ctx,
            c"globalThis.caught_msg".as_ptr(),
        ));
        rt::local!(utf8, String__Utf8Value);
        String__Utf8Value::ctor(utf8, isolate, msg);
        let _utf8_3 = rt::guard(utf8);
        let _cmp: bool = {
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_6.p(), String__Utf8Value::op_deref(utf8), rt::zeroed!(allocator<i8>));
            CmpEQImpl_string_ref_string_ref(t_6.live(), {
                <basic_string<i8>>::ctor_0(
                    t_7.p(),
                    c"UnwindHolder:prop:NamedGetter: After nested unwind.".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_7.live()
            })
        };
        rt::check!(
            _cmp,
            V8_Fatal,
            c"std::string(*utf8) == std::string(\"UnwindHolder:prop:NamedGetter: After nested unwind.\")"
        );
    }
    Isolate::SetExceptionPropagationCallback(isolate, None);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSecondaryStackExceptionThread {
    pub base: SandboxableThread,
    pub reserved_pages_: *mut rt::c_void,
    pub reserve_size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSecondaryStackExceptionThread_vtable {
    pub destroy: unsafe fn(*mut WasmSecondaryStackExceptionThread),
    pub delete: unsafe fn(*mut WasmSecondaryStackExceptionThread),
    pub Run: unsafe fn(*mut WasmSecondaryStackExceptionThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut WasmSecondaryStackExceptionThread),
    pub Dispatch: unsafe fn(*mut WasmSecondaryStackExceptionThread),
}

impl rt::Destroy for WasmSecondaryStackExceptionThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmSecondaryStackExceptionThread) { WasmSecondaryStackExceptionThread::dtor(this) }
}

pub static WasmSecondaryStackExceptionThread_VTABLE: rt::Const<
    (rt::VTable<WasmSecondaryStackExceptionThread_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSecondaryStackExceptionThread_vtable {
        destroy: WasmSecondaryStackExceptionThread::dtor,
        delete: |p0| unsafe {
            WasmSecondaryStackExceptionThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: WasmSecondaryStackExceptionThread::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { SandboxableThread::Dispatch(p0 as *mut SandboxableThread) },
    },
},));

impl WasmSecondaryStackExceptionThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SandboxableThread::dtor(this as *mut SandboxableThread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, reserved_pages: *mut rt::c_void, reserve_size: usize) {
        SandboxableThread::ctor(
            this as *mut SandboxableThread,
            &Thread_Options::new_i8_ptr_i32(c"WasmSecondaryStackExceptionThread".as_ptr(), 16 * 1024 * 1024),
        );
        (*this).base.base.vptr = &raw const WasmSecondaryStackExceptionThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).reserved_pages_ = reserved_pages;
        (*this).reserve_size_ = reserve_size;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::local!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        (*create_params).array_buffer_allocator = CcTest::array_buffer_allocator();
        let isolate = Isolate::New(create_params);
        {
            let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
            RunPreprocessExceptionOnWasmSecondaryStackTest(isolate, (*this).reserved_pages_, (*this).reserve_size_);
        }
        Isolate::Dispose(isolate);
    }
}

pub unsafe fn TestPreprocessExceptionOnWasmSecondaryStack() {
    if (*v8_flags.p()).jitless.to_bool() || FlagValues::wasm_jitless.to_bool() {
        return;
    }
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).experimental_report_exceptions_from_callbacks, true);
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_unsafe_fast_api_wrapper, true);
    // Test on a worker thread after freeing reserved pages above its stack,
    // placing the JSPI secondary stack at a higher address than the central stack
    // (reproducing crbug.com/575939904).
    let allocator = GetPlatformPageAllocator();
    let page_size: usize = ((**(allocator as *const *const PageAllocator_vtable)).AllocatePageSize)(allocator);
    let reserve_size = (16i32 * 1024 * 1024) as usize;
    let reserved_pages: *mut rt::c_void = ((**(allocator as *const *const PageAllocator_vtable)).AllocatePages)(
        allocator,
        std::ptr::null_mut::<rt::c_void>(),
        reserve_size,
        page_size,
        PageAllocator::kNoAccess,
    );
    rt::local!(thread, WasmSecondaryStackExceptionThread);
    WasmSecondaryStackExceptionThread::ctor(thread, reserved_pages, reserve_size);
    let _thread = rt::guard(thread);
    rt::check!(Thread::Start(&raw mut (*thread).base.base), V8_Fatal, c"thread.Start()");
    Thread::Join(&raw mut (*thread).base.base);
    // Also test with the JSPI secondary stack mapped below the main thread's
    // central stack.
    RunPreprocessExceptionOnWasmSecondaryStackTest(CcTest::isolate(), std::ptr::null_mut::<rt::c_void>(), 0);
}

pub static register_test_PreprocessExceptionOnWasmSecondaryStack: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_PreprocessExceptionOnWasmSecondaryStack() {
    CcTest::ctor(
        register_test_PreprocessExceptionOnWasmSecondaryStack.p(),
        Some(TestPreprocessExceptionOnWasmSecondaryStack),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"PreprocessExceptionOnWasmSecondaryStack".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_PreprocessExceptionOnWasmSecondaryStack.p());
}

pub unsafe fn BuildWrappedObject_ShouldInterceptData(
    isolate: *mut Isolate,
    data: *mut ShouldInterceptData,
) -> Local<Object> {
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetInternalFieldCount(Local::<ObjectTemplate>::op_arrow(&raw const templ), 1);
    let instance = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
        Local::<ObjectTemplate>::op_arrow(&raw const templ),
        Isolate::GetCurrentContext(isolate),
    ));
    Object::SetAlignedPointerInInternalField(
        Local::<Object>::op_arrow(&raw const instance),
        0,
        data as *mut rt::c_void,
        kApiInterceptorTag,
    );
    instance
}

pub unsafe fn GetWrappedObject_ShouldInterceptData(data: Local<Data>) -> *mut ShouldInterceptData {
    Object::GetAlignedPointerFromInternalField(
        Local::<Object>::op_arrow(&data.v8_As_const_432_fa655::<Value>().v8_As_const_432_fa655::<Object>()),
        0,
        kApiInterceptorTag,
    ) as *mut ShouldInterceptData
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShouldInterceptData {
    pub value: i32,
    pub should_intercept: bool,
}

pub unsafe fn ShouldNamedGetterInterceptor(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    CheckReturnValue_PropertyCallbackInfo_Value(
        info,
        rt::fn_address(
            ShouldNamedGetterInterceptor_plain as unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> Intercepted,
        ),
    );
    let data = GetWrappedObject_ShouldInterceptData(PropertyCallbackInfo::<Value>::DataV2::<
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kCallbackInfoIndex },
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
    >(info));
    if !(*data).should_intercept {
        return intercepted::kNo;
    }
    // Side effects are allowed only when the property is present or throws.
    ApiTestFuzzer::Fuzz();
    ReturnValue::<Value>::Set_T::<Number>(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        v8_num((*data).value as f64),
    );
    intercepted::kYes
}

pub unsafe fn ShouldNamedGetterInterceptor_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    ShouldNamedGetterInterceptor(rt::same_bytes(p0), p1)
}

pub unsafe fn ShouldIndexedGetterInterceptor(index: u32, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    CheckReturnValue_PropertyCallbackInfo_Value(
        info,
        rt::fn_address(
            ShouldIndexedGetterInterceptor as unsafe fn(u32, *const PropertyCallbackInfo<Value>) -> Intercepted,
        ),
    );
    let data = GetWrappedObject_ShouldInterceptData(PropertyCallbackInfo::<Value>::DataV2::<
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kCallbackInfoIndex },
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
    >(info));
    if !(*data).should_intercept {
        return intercepted::kNo;
    }
    // Side effects are allowed only when the property is present or throws.
    ApiTestFuzzer::Fuzz();
    ReturnValue::<Value>::Set_T::<Number>(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        v8_num((*data).value as f64),
    );
    intercepted::kYes
}

pub unsafe fn ShouldNamedSetterInterceptor(
    name: Local<Name>,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    CheckReturnValue_PropertyCallbackInfo_Boolean(
        info,
        rt::fn_address(
            ShouldNamedSetterInterceptor_plain
                as unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> Intercepted,
        ),
    );
    let data = GetWrappedObject_ShouldInterceptData(PropertyCallbackInfo::<Boolean>::DataV2::<
        { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kCallbackInfoIndex },
        { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
    >(info));
    if !(*data).should_intercept {
        return intercepted::kNo;
    }
    // Side effects are allowed only when the property is present or throws.
    ApiTestFuzzer::Fuzz();
    let context = Isolate::GetCurrentContext(PropertyCallbackInfo::<Boolean>::GetIsolate::<
        { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
    >(info));
    if Value::IsInt32(Local::<Value>::op_arrow(&raw const value)) {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new::<bool>(&mut Maybe::<i32>::v8_To_T_const_78c1d(
            &Value::Int32Value(Local::<Value>::op_arrow(&raw const value), context),
            &raw mut (*data).value,
        ))];
    }
    intercepted::kYes
}

pub unsafe fn ShouldNamedSetterInterceptor_plain(
    p0: usize,
    p1: usize,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    ShouldNamedSetterInterceptor(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

pub unsafe fn TestNonMaskingInterceptorOwnProperty(with_setter: bool) {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    let mut intercept_data = rt::room!(ShouldInterceptData);
    intercept_data.value = 239;
    intercept_data.should_intercept = true;
    let interceptor_templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    let mut conf = NamedPropertyHandlerConfiguration::new(
        Some(ShouldNamedGetterInterceptor_plain),
        None,
        None,
        None,
        None,
        Local::<Data>::new(),
        property_handler_flags::kNone,
    );
    if with_setter {
        conf.setter = Some(ShouldNamedSetterInterceptor_plain);
    }
    conf.flags = property_handler_flags::kNonMasking;
    conf.data =
        Local::<Data>::new_T_373::<Object>(BuildWrappedObject_ShouldInterceptData(isolate, &raw mut intercept_data));
    ObjectTemplate::SetHandler(Local::<ObjectTemplate>::op_arrow(&raw const interceptor_templ), &raw const conf);
    let interceptor = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
        Local::<ObjectTemplate>::op_arrow(&raw const interceptor_templ),
        LocalContext::local(context),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(interceptor),
    ));
    let i_interceptor = Utils::OpenHandle_Object_ptr(Local::<Object>::op_deref(&raw const interceptor), false);
    CompileRun(c"function get() { return obj.whatever; } function set(v) { obj.whatever = v; } function trainICs() {   for (var i = 0; i < 20; i++) {    var v = get();    set(v);  }}trainICs();".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(intercept_data.value, 239);
    rt::check!(_cmp, V8_Fatal, c"intercept_data.value == 239");
    ExpectInt32(c"obj.whatever".as_ptr(), 239);
    ExpectInt32(c"get()".as_ptr(), 239);
    CompileRun(c"obj.whatever = 4;".as_ptr());
    if with_setter {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::NumberOfOwnDescriptors(
                HeapObject::map(i_interceptor.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"i_interceptor->map()->NumberOfOwnDescriptors() == 0");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(intercept_data.value, 4);
        rt::check!(_cmp, V8_Fatal, c"intercept_data.value == 4");
        ExpectInt32(c"obj.whatever".as_ptr(), 4);
        // Store through IC should also trigger setter callback.
        CompileRun(c"set(44);".as_ptr());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(intercept_data.value, 44);
        rt::check!(_cmp, V8_Fatal, c"intercept_data.value == 44");
        ExpectInt32(c"obj.whatever".as_ptr(), 44);
    } else {
        // No interceptor setter -> store adds property to the receiver.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::NumberOfOwnDescriptors(
                HeapObject::map(i_interceptor.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"i_interceptor->map()->NumberOfOwnDescriptors() == 1");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(intercept_data.value, 239);
        rt::check!(_cmp, V8_Fatal, c"intercept_data.value == 239");
        // obj.whatever exists, thus it is not affected by the non-masking
        // interceptor.
        ExpectInt32(c"obj.whatever".as_ptr(), 4);
        // Stores through ICs should also store to the object.
        CompileRun(c"trainICs(); set(55);".as_ptr());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(intercept_data.value, 239);
        rt::check!(_cmp, V8_Fatal, c"intercept_data.value == 239");
        ExpectInt32(c"obj.whatever".as_ptr(), 55);
    }
    intercept_data.value = 1239;
    CompileRun(c"delete obj.whatever;".as_ptr());
    ExpectInt32(c"obj.whatever".as_ptr(), 1239);
    ExpectInt32(c"get()".as_ptr(), 1239);
    if with_setter {
        // If the store is not intercepted then the property should be added to
        // receiver.
        intercept_data.should_intercept = false;
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::NumberOfOwnDescriptors(
                HeapObject::map(i_interceptor.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"i_interceptor->map()->NumberOfOwnDescriptors() == 0");
        // CompileRun("obj.whatever = 257;");
        CompileRun(c"set(257);".as_ptr());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::NumberOfOwnDescriptors(
                HeapObject::map(i_interceptor.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"i_interceptor->map()->NumberOfOwnDescriptors() == 1");
        intercept_data.should_intercept = true;
        ExpectInt32(c"obj.whatever".as_ptr(), 257);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(intercept_data.value, 1239);
        rt::check!(_cmp, V8_Fatal, c"intercept_data.value == 1239");
    }
}

pub unsafe fn TestNonMaskingInterceptorWithSetterOwnProperty() { TestNonMaskingInterceptorOwnProperty(true); }

pub static register_NonMaskingInterceptorWithSetterOwnProperty: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_NonMaskingInterceptorWithSetterOwnProperty() {
    RegisterThreadedTest::ctor(
        register_NonMaskingInterceptorWithSetterOwnProperty.p(),
        Some(TestNonMaskingInterceptorWithSetterOwnProperty),
        c"NonMaskingInterceptorWithSetterOwnProperty".as_ptr(),
    );
}

pub static register_test_NonMaskingInterceptorWithSetterOwnProperty: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NonMaskingInterceptorWithSetterOwnProperty() {
    CcTest::ctor(
        register_test_NonMaskingInterceptorWithSetterOwnProperty.p(),
        Some(TestNonMaskingInterceptorWithSetterOwnProperty),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"NonMaskingInterceptorWithSetterOwnProperty".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_NonMaskingInterceptorWithSetterOwnProperty.p());
}

pub unsafe fn TestNonMaskingInterceptorWithoutSetterOwnProperty() { TestNonMaskingInterceptorOwnProperty(false); }

pub static register_NonMaskingInterceptorWithoutSetterOwnProperty: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_NonMaskingInterceptorWithoutSetterOwnProperty() {
    RegisterThreadedTest::ctor(
        register_NonMaskingInterceptorWithoutSetterOwnProperty.p(),
        Some(TestNonMaskingInterceptorWithoutSetterOwnProperty),
        c"NonMaskingInterceptorWithoutSetterOwnProperty".as_ptr(),
    );
}

pub static register_test_NonMaskingInterceptorWithoutSetterOwnProperty: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NonMaskingInterceptorWithoutSetterOwnProperty() {
    CcTest::ctor(
        register_test_NonMaskingInterceptorWithoutSetterOwnProperty.p(),
        Some(TestNonMaskingInterceptorWithoutSetterOwnProperty),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"NonMaskingInterceptorWithoutSetterOwnProperty".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_NonMaskingInterceptorWithoutSetterOwnProperty.p());
}

pub unsafe fn TestNonMaskingInterceptorPrototypeProperty(with_setter: bool) {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    let mut intercept_data = rt::room!(ShouldInterceptData);
    intercept_data.value = 239;
    intercept_data.should_intercept = true;
    let interceptor_templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    let mut conf = NamedPropertyHandlerConfiguration::new(
        Some(ShouldNamedGetterInterceptor_plain),
        None,
        None,
        None,
        None,
        Local::<Data>::new(),
        property_handler_flags::kNone,
    );
    if with_setter {
        conf.setter = Some(ShouldNamedSetterInterceptor_plain);
    }
    conf.flags = property_handler_flags::kNonMasking;
    conf.data =
        Local::<Data>::new_T_373::<Object>(BuildWrappedObject_ShouldInterceptData(isolate, &raw mut intercept_data));
    ObjectTemplate::SetHandler(Local::<ObjectTemplate>::op_arrow(&raw const interceptor_templ), &raw const conf);
    let interceptor = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
        Local::<ObjectTemplate>::op_arrow(&raw const interceptor_templ),
        LocalContext::local(context),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(interceptor),
    ));
    // [[Get]]
    ExpectInt32(c"obj.whatever".as_ptr(), 239);
    CompileRun(c"obj.__proto__ = {'whatever': 4};".as_ptr());
    ExpectInt32(c"obj.whatever".as_ptr(), 4);
    CompileRun(c"delete obj.__proto__.whatever;".as_ptr());
    ExpectInt32(c"obj.whatever".as_ptr(), 239);
    // [[Set]]
    CompileRun(c"obj.__proto__ = {'whatever': 77};".as_ptr());
    CompileRun(c"obj.whatever = 5;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(intercept_data.value, 239);
    rt::check!(_cmp, V8_Fatal, c"intercept_data.value == 239");
    CompileRun(c"delete obj.__proto__.whatever;".as_ptr());
    CompileRun(c"obj.whatever = 7;".as_ptr());
    ExpectInt32(c"obj.whatever".as_ptr(), 7);
    // Regardless of the setter existence, the property was already added to
    // the receiver.
    let _cmp = base_CmpEQImpl_T_T_424_52daf(intercept_data.value, 239);
    rt::check!(_cmp, V8_Fatal, c"intercept_data.value == 239");
    if with_setter {
        // Delete property on receiver to make stores trigger the setter again.
        CompileRun(c"delete obj.whatever;".as_ptr());
        CompileRun(c"obj.whatever = 157;".as_ptr());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(intercept_data.value, 157);
        rt::check!(_cmp, V8_Fatal, c"intercept_data.value == 157");
        ExpectInt32(c"obj.whatever".as_ptr(), 157);
        intercept_data.should_intercept = false;
        CompileRun(c"obj.whatever = 257;".as_ptr());
    }
}

pub unsafe fn TestNonMaskingInterceptorWithSetterPrototypeProperty() {
    TestNonMaskingInterceptorPrototypeProperty(true);
}

pub static register_NonMaskingInterceptorWithSetterPrototypeProperty: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_NonMaskingInterceptorWithSetterPrototypeProperty() {
    RegisterThreadedTest::ctor(
        register_NonMaskingInterceptorWithSetterPrototypeProperty.p(),
        Some(TestNonMaskingInterceptorWithSetterPrototypeProperty),
        c"NonMaskingInterceptorWithSetterPrototypeProperty".as_ptr(),
    );
}

pub static register_test_NonMaskingInterceptorWithSetterPrototypeProperty: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NonMaskingInterceptorWithSetterPrototypeProperty() {
    CcTest::ctor(
        register_test_NonMaskingInterceptorWithSetterPrototypeProperty.p(),
        Some(TestNonMaskingInterceptorWithSetterPrototypeProperty),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"NonMaskingInterceptorWithSetterPrototypeProperty".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_NonMaskingInterceptorWithSetterPrototypeProperty.p());
}

pub unsafe fn TestNonMaskingInterceptorWithoutSetterPrototypeProperty() {
    TestNonMaskingInterceptorPrototypeProperty(false);
}

pub static register_NonMaskingInterceptorWithoutSetterPrototypeProperty: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_NonMaskingInterceptorWithoutSetterPrototypeProperty() {
    RegisterThreadedTest::ctor(
        register_NonMaskingInterceptorWithoutSetterPrototypeProperty.p(),
        Some(TestNonMaskingInterceptorWithoutSetterPrototypeProperty),
        c"NonMaskingInterceptorWithoutSetterPrototypeProperty".as_ptr(),
    );
}

pub static register_test_NonMaskingInterceptorWithoutSetterPrototypeProperty: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NonMaskingInterceptorWithoutSetterPrototypeProperty() {
    CcTest::ctor(
        register_test_NonMaskingInterceptorWithoutSetterPrototypeProperty.p(),
        Some(TestNonMaskingInterceptorWithoutSetterPrototypeProperty),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"NonMaskingInterceptorWithoutSetterPrototypeProperty".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_NonMaskingInterceptorWithoutSetterPrototypeProperty.p());
}

pub unsafe fn TestNonMaskingInterceptorPrototypePropertyIC() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    let mut intercept_data = rt::room!(ShouldInterceptData);
    intercept_data.value = 239;
    intercept_data.should_intercept = true;
    let interceptor_templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    let mut conf = NamedPropertyHandlerConfiguration::new(
        Some(ShouldNamedGetterInterceptor_plain),
        None,
        None,
        None,
        None,
        Local::<Data>::new(),
        property_handler_flags::kNone,
    );
    conf.flags = property_handler_flags::kNonMasking;
    conf.data =
        Local::<Data>::new_T_373::<Object>(BuildWrappedObject_ShouldInterceptData(isolate, &raw mut intercept_data));
    ObjectTemplate::SetHandler(Local::<ObjectTemplate>::op_arrow(&raw const interceptor_templ), &raw const conf);
    let interceptor = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
        Local::<ObjectTemplate>::op_arrow(&raw const interceptor_templ),
        LocalContext::local(context),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(interceptor),
    ));
    CompileRun(c"outer = {};outer.__proto__ = obj;function f(obj) {  var x;  for (var i = 0; i < 4; i++) {    x = obj.whatever;  }  return x;}".as_ptr());
    // Receiver == holder.
    CompileRun(c"obj.__proto__ = null;".as_ptr());
    ExpectInt32(c"f(obj)".as_ptr(), 239);
    ExpectInt32(c"f(outer)".as_ptr(), 239);
    // Receiver != holder.
    CompileRun(c"Object.setPrototypeOf(obj, {});".as_ptr());
    ExpectInt32(c"f(obj)".as_ptr(), 239);
    ExpectInt32(c"f(outer)".as_ptr(), 239);
    // Masked value on prototype.
    CompileRun(c"obj.__proto__.whatever = 4;".as_ptr());
    CompileRun(c"obj.__proto__.__proto__ = { 'whatever' : 5 };".as_ptr());
    ExpectInt32(c"f(obj)".as_ptr(), 4);
    ExpectInt32(c"f(outer)".as_ptr(), 4);
    // Masked value on prototype prototype.
    CompileRun(c"delete obj.__proto__.whatever;".as_ptr());
    ExpectInt32(c"f(obj)".as_ptr(), 5);
    ExpectInt32(c"f(outer)".as_ptr(), 5);
    // Reset.
    CompileRun(c"delete obj.__proto__.__proto__.whatever;".as_ptr());
    ExpectInt32(c"f(obj)".as_ptr(), 239);
    ExpectInt32(c"f(outer)".as_ptr(), 239);
    // Masked value on self.
    CompileRun(c"obj.whatever = 4;".as_ptr());
    ExpectInt32(c"f(obj)".as_ptr(), 4);
    ExpectInt32(c"f(outer)".as_ptr(), 4);
    // Reset.
    CompileRun(c"delete obj.whatever;".as_ptr());
    ExpectInt32(c"f(obj)".as_ptr(), 239);
    ExpectInt32(c"f(outer)".as_ptr(), 239);
    CompileRun(c"outer.whatever = 4;".as_ptr());
    ExpectInt32(c"f(obj)".as_ptr(), 239);
    ExpectInt32(c"f(outer)".as_ptr(), 4);
}

pub static register_NonMaskingInterceptorPrototypePropertyIC: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_NonMaskingInterceptorPrototypePropertyIC() {
    RegisterThreadedTest::ctor(
        register_NonMaskingInterceptorPrototypePropertyIC.p(),
        Some(TestNonMaskingInterceptorPrototypePropertyIC),
        c"NonMaskingInterceptorPrototypePropertyIC".as_ptr(),
    );
}

pub static register_test_NonMaskingInterceptorPrototypePropertyIC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NonMaskingInterceptorPrototypePropertyIC() {
    CcTest::ctor(
        register_test_NonMaskingInterceptorPrototypePropertyIC.p(),
        Some(TestNonMaskingInterceptorPrototypePropertyIC),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"NonMaskingInterceptorPrototypePropertyIC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_NonMaskingInterceptorPrototypePropertyIC.p());
}

pub unsafe fn TestNonMaskingInterceptorOwnPropertyTransition() {
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    let isolate = LocalContext::isolate(context);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut intercept_data = rt::room!(ShouldInterceptData);
    intercept_data.value = 239;
    intercept_data.should_intercept = true;
    let interceptor_templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    let mut conf = NamedPropertyHandlerConfiguration::new(
        Some(ShouldNamedGetterInterceptor_plain),
        None,
        None,
        None,
        None,
        Local::<Data>::new(),
        property_handler_flags::kNone,
    );
    conf.flags = property_handler_flags::kNonMasking;
    conf.data =
        Local::<Data>::new_T_373::<Object>(BuildWrappedObject_ShouldInterceptData(isolate, &raw mut intercept_data));
    ObjectTemplate::SetHandler(Local::<ObjectTemplate>::op_arrow(&raw const interceptor_templ), &raw const conf);
    let interceptor = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
        Local::<ObjectTemplate>::op_arrow(&raw const interceptor_templ),
        LocalContext::local(context),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(interceptor),
    ));
    // Need prototype property to force lookup failure during transition below.
    CompileRun(c"Object.getPrototypeOf(obj).prop = 42;".as_ptr());
    CompileRun(c"\n    Object.defineProperty(obj, \"prop\", {\n      get: function () {\n        return 139;\n      }\n    });\n  ".as_ptr());
    ExpectInt32(c"obj.prop".as_ptr(), 139);
}

pub static register_NonMaskingInterceptorOwnPropertyTransition: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_NonMaskingInterceptorOwnPropertyTransition() {
    RegisterThreadedTest::ctor(
        register_NonMaskingInterceptorOwnPropertyTransition.p(),
        Some(TestNonMaskingInterceptorOwnPropertyTransition),
        c"NonMaskingInterceptorOwnPropertyTransition".as_ptr(),
    );
}

pub static register_test_NonMaskingInterceptorOwnPropertyTransition: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NonMaskingInterceptorOwnPropertyTransition() {
    CcTest::ctor(
        register_test_NonMaskingInterceptorOwnPropertyTransition.p(),
        Some(TestNonMaskingInterceptorOwnPropertyTransition),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"NonMaskingInterceptorOwnPropertyTransition".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_NonMaskingInterceptorOwnPropertyTransition.p());
}

pub unsafe fn TestNonMaskingIndexedInterceptorOwnProperty() {
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    let isolate = LocalContext::isolate(context);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut obj_data = rt::room!(ShouldInterceptData);
    obj_data.value = 239;
    obj_data.should_intercept = true;
    let mut proto_data = rt::room!(ShouldInterceptData);
    proto_data.value = 153;
    // The prototype's interceptor doesn't claim the property, so a regular get
    // still falls through to the receiver's non-masking interceptor. Its mere
    // presence is what must make the own-property lookup stop, though.
    proto_data.should_intercept = false;
    // Prototype object with a (masking) indexed interceptor.
    let proto_templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    let mut conf = IndexedPropertyHandlerConfiguration::new(
        Some(ShouldIndexedGetterInterceptor),
        None,
        None,
        None,
        None,
        Local::<Data>::new(),
        property_handler_flags::kNone,
    );
    conf.data =
        Local::<Data>::new_T_373::<Object>(BuildWrappedObject_ShouldInterceptData(isolate, &raw mut proto_data));
    ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
        Local::<ObjectTemplate>::op_arrow(&raw const proto_templ),
        &raw const conf,
    );
    let proto = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
        Local::<ObjectTemplate>::op_arrow(&raw const proto_templ),
        LocalContext::local(context),
    ));
    // Receiver object with a non-masking indexed interceptor.
    let obj_templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    let mut conf = IndexedPropertyHandlerConfiguration::new(
        Some(ShouldIndexedGetterInterceptor),
        None,
        None,
        None,
        None,
        Local::<Data>::new(),
        property_handler_flags::kNone,
    );
    conf.flags = property_handler_flags::kNonMasking;
    conf.data = Local::<Data>::new_T_373::<Object>(BuildWrappedObject_ShouldInterceptData(isolate, &raw mut obj_data));
    ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
        Local::<ObjectTemplate>::op_arrow(&raw const obj_templ),
        &raw const conf,
    );
    let obj = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
        Local::<ObjectTemplate>::op_arrow(&raw const obj_templ),
        LocalContext::local(context),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::SetPrototype(
        Local::<Object>::op_arrow(&raw const obj),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<Object>(proto),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(obj),
    ));
    // A second indexed interceptor on the prototype chain is *not* invisible (in
    // contrast to named interceptors). An own-property lookup that skips the
    // receiver's non-masking interceptor must not report the index as an own
    // property of the receiver.
    rt::check!(!v8_run_bool(c"obj.hasOwnProperty(0);".as_ptr()), V8_Fatal, c"!v8_run_bool(\"obj.hasOwnProperty(0);\")");
    // The non-masking interceptor still serves the value via a regular lookup.
    ExpectInt32(c"obj[0]".as_ptr(), 239);
}

pub static register_NonMaskingIndexedInterceptorOwnProperty: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_NonMaskingIndexedInterceptorOwnProperty() {
    RegisterThreadedTest::ctor(
        register_NonMaskingIndexedInterceptorOwnProperty.p(),
        Some(TestNonMaskingIndexedInterceptorOwnProperty),
        c"NonMaskingIndexedInterceptorOwnProperty".as_ptr(),
    );
}

pub static register_test_NonMaskingIndexedInterceptorOwnProperty: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NonMaskingIndexedInterceptorOwnProperty() {
    CcTest::ctor(
        register_test_NonMaskingIndexedInterceptorOwnProperty.p(),
        Some(TestNonMaskingIndexedInterceptorOwnProperty),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"NonMaskingIndexedInterceptorOwnProperty".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_NonMaskingIndexedInterceptorOwnProperty.p());
}

pub unsafe fn ConcatNamedPropertyGetter(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    // Return the property name concatenated with itself.
    ReturnValue::<Value>::Set_T::<String_>(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        String_::Concat(
            PropertyCallbackInfo::<Value>::GetIsolate::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            name.v8_As_const_432_fa655::<String_>(),
            name.v8_As_const_432_fa655::<String_>(),
        ),
    );
    intercepted::kYes
}

pub unsafe fn ConcatNamedPropertyGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    ConcatNamedPropertyGetter(rt::same_bytes(p0), p1)
}

pub unsafe fn ConcatIndexedPropertyGetter(index: u32, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    // Return the double value of the index.
    ReturnValue::<Value>::Set_T::<Number>(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        v8_num(index.wrapping_add(index) as f64),
    );
    intercepted::kYes
}

pub unsafe fn EnumCallbackWithNames(info: *const PropertyCallbackInfo<Array>) {
    ApiTestFuzzer::Fuzz();
    let result = Array::New(
        PropertyCallbackInfo::<Array>::GetIsolate::<
            { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
        >(info),
        4,
    );
    let context = Isolate::GetCurrentContext(PropertyCallbackInfo::<Array>::GetIsolate::<
        { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
    >(info));
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Array>::op_arrow(&raw const result) as *mut Object,
            context,
            Local::<Value>::new_T_373::<Integer>(Integer::New(
                PropertyCallbackInfo::<Array>::GetIsolate::<
                    { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
                >(info),
                0
            )),
            Local::<Value>::new_T_373::<String_>(v8_str(c"foo".as_ptr()))
        )),
        V8_Fatal,
        c"result ->Set(context, v8::Integer::New(info.GetIsolate(), 0), v8_str(\"foo\")) .FromJust()"
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Array>::op_arrow(&raw const result) as *mut Object,
            context,
            Local::<Value>::new_T_373::<Integer>(Integer::New(
                PropertyCallbackInfo::<Array>::GetIsolate::<
                    { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
                >(info),
                1
            )),
            Local::<Value>::new_T_373::<String_>(v8_str(c"bar".as_ptr()))
        )),
        V8_Fatal,
        c"result ->Set(context, v8::Integer::New(info.GetIsolate(), 1), v8_str(\"bar\")) .FromJust()"
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Array>::op_arrow(&raw const result) as *mut Object,
            context,
            Local::<Value>::new_T_373::<Integer>(Integer::New(
                PropertyCallbackInfo::<Array>::GetIsolate::<
                    { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
                >(info),
                2
            )),
            Local::<Value>::new_T_373::<String_>(v8_str(c"baz".as_ptr()))
        )),
        V8_Fatal,
        c"result ->Set(context, v8::Integer::New(info.GetIsolate(), 2), v8_str(\"baz\")) .FromJust()"
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Array>::op_arrow(&raw const result) as *mut Object,
            context,
            Local::<Value>::new_T_373::<Integer>(Integer::New(
                PropertyCallbackInfo::<Array>::GetIsolate::<
                    { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
                >(info),
                3
            )),
            Local::<Value>::new_T_373::<String_>(v8_str(c"10".as_ptr()))
        )),
        V8_Fatal,
        c"result->Set(context, v8::Integer::New(info.GetIsolate(), 3), v8_str(\"10\")) .FromJust()"
    );
    //  Create a holey array.
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Delete_Local_Value(
            Local::<Array>::op_arrow(&raw const result) as *mut Object,
            context,
            Local::<Value>::new_T_373::<Integer>(Integer::New(
                PropertyCallbackInfo::<Array>::GetIsolate::<
                    { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
                >(info),
                1
            ))
        )),
        V8_Fatal,
        c"result->Delete(context, v8::Integer::New(info.GetIsolate(), 1)) .FromJust()"
    );
    ReturnValue::<Array>::Set_T::<Array>(
        &mut PropertyCallbackInfo::<Array>::GetReturnValue::<
            { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kReturnValueIndex },
        >(info),
        result,
    );
}

pub unsafe fn EnumCallbackWithIndices(info: *const PropertyCallbackInfo<Array>) {
    ApiTestFuzzer::Fuzz();
    let result = Array::New(
        PropertyCallbackInfo::<Array>::GetIsolate::<
            { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
        >(info),
        4,
    );
    let context = Isolate::GetCurrentContext(PropertyCallbackInfo::<Array>::GetIsolate::<
        { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
    >(info));
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Array>::op_arrow(&raw const result) as *mut Object,
            context,
            Local::<Value>::new_T_373::<Integer>(Integer::New(
                PropertyCallbackInfo::<Array>::GetIsolate::<
                    { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
                >(info),
                0
            )),
            Local::<Value>::new_T_373::<Number>(v8_num(1e01))
        )),
        V8_Fatal,
        c"result->Set(context, v8::Integer::New(info.GetIsolate(), 0), v8_num(10)) .FromJust()"
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Array>::op_arrow(&raw const result) as *mut Object,
            context,
            Local::<Value>::new_T_373::<Integer>(Integer::New(
                PropertyCallbackInfo::<Array>::GetIsolate::<
                    { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
                >(info),
                1
            )),
            Local::<Value>::new_T_373::<Number>(v8_num(11.0))
        )),
        V8_Fatal,
        c"result->Set(context, v8::Integer::New(info.GetIsolate(), 1), v8_num(11)) .FromJust()"
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Array>::op_arrow(&raw const result) as *mut Object,
            context,
            Local::<Value>::new_T_373::<Integer>(Integer::New(
                PropertyCallbackInfo::<Array>::GetIsolate::<
                    { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
                >(info),
                2
            )),
            Local::<Value>::new_T_373::<Number>(v8_num(12.0))
        )),
        V8_Fatal,
        c"result->Set(context, v8::Integer::New(info.GetIsolate(), 2), v8_num(12)) .FromJust()"
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Array>::op_arrow(&raw const result) as *mut Object,
            context,
            Local::<Value>::new_T_373::<Integer>(Integer::New(
                PropertyCallbackInfo::<Array>::GetIsolate::<
                    { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
                >(info),
                3
            )),
            Local::<Value>::new_T_373::<Number>(v8_num(14.0))
        )),
        V8_Fatal,
        c"result->Set(context, v8::Integer::New(info.GetIsolate(), 3), v8_num(14)) .FromJust()"
    );
    //  Create a holey array.
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Delete_Local_Value(
            Local::<Array>::op_arrow(&raw const result) as *mut Object,
            context,
            Local::<Value>::new_T_373::<Integer>(Integer::New(
                PropertyCallbackInfo::<Array>::GetIsolate::<
                    { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
                >(info),
                1
            ))
        )),
        V8_Fatal,
        c"result->Delete(context, v8::Integer::New(info.GetIsolate(), 1)) .FromJust()"
    );
    ReturnValue::<Array>::Set_T::<Array>(
        &mut PropertyCallbackInfo::<Array>::GetReturnValue::<
            { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kReturnValueIndex },
        >(info),
        result,
    );
}

pub unsafe fn RestrictiveNamedQuery_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    RestrictiveNamedQuery(rt::same_bytes(p0), p1)
}

pub unsafe fn RestrictiveNamedQuery(property: Local<Name>, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    // Only "foo" is enumerable.
    if Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
        Local::<String_>::op_arrow(&v8_str(c"foo".as_ptr())) as *const Value,
        Isolate::GetCurrentContext(PropertyCallbackInfo::<Integer>::GetIsolate::<
            { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
        >(info)),
        Local::<Value>::new_T_373::<Name>(property),
    )) {
        ReturnValue::<Integer>::Set_i32(
            &mut PropertyCallbackInfo::<Integer>::GetReturnValue::<
                { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kReturnValueIndex },
            >(info),
            None_ as i32,
        );
        return intercepted::kYes;
    }
    ReturnValue::<Integer>::Set_i32(
        &mut PropertyCallbackInfo::<Integer>::GetReturnValue::<
            { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kReturnValueIndex },
        >(info),
        DontEnum as i32,
    );
    intercepted::kYes
}

pub unsafe fn RestrictiveIndexedQuery(index: u32, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    // Only index 2 and 12 are enumerable.
    if index == 2 || index == 12 {
        ReturnValue::<Integer>::Set_i32(
            &mut PropertyCallbackInfo::<Integer>::GetReturnValue::<
                { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kReturnValueIndex },
            >(info),
            None_ as i32,
        );
        return intercepted::kYes;
    }
    ReturnValue::<Integer>::Set_i32(
        &mut PropertyCallbackInfo::<Integer>::GetReturnValue::<
            { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kReturnValueIndex },
        >(info),
        DontEnum as i32,
    );
    intercepted::kYes
}

/// Regression test for V8 bug 6627.
/// Object.keys() must return enumerable keys only.
pub unsafe fn TestEnumeratorsAndUnenumerableNamedProperties() {
    // The enumerator interceptor returns a list
    // of items which are filtered according to the
    // properties defined in the query interceptor.
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const obj),
        &NamedPropertyHandlerConfiguration::new(
            Some(ConcatNamedPropertyGetter_plain),
            None,
            Some(RestrictiveNamedQuery_plain),
            None,
            Some(EnumCallbackWithNames),
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const obj),
            LocalContext::local(context),
        ))),
    ));
    ExpectInt32(c"Object.getOwnPropertyNames(obj).length".as_ptr(), 3);
    ExpectString(c"Object.getOwnPropertyNames(obj)[0]".as_ptr(), c"foo".as_ptr());
    ExpectString(c"Object.getOwnPropertyNames(obj)[1]".as_ptr(), c"baz".as_ptr());
    ExpectString(c"Object.getOwnPropertyNames(obj)[2]".as_ptr(), c"10".as_ptr());
    ExpectTrue(c"Object.getOwnPropertyDescriptor(obj, 'foo').enumerable".as_ptr());
    ExpectFalse(c"Object.getOwnPropertyDescriptor(obj, 'baz').enumerable".as_ptr());
    ExpectInt32(c"Object.entries(obj).length".as_ptr(), 1);
    ExpectString(c"Object.entries(obj)[0][0]".as_ptr(), c"foo".as_ptr());
    ExpectString(c"Object.entries(obj)[0][1]".as_ptr(), c"foofoo".as_ptr());
    ExpectInt32(c"Object.keys(obj).length".as_ptr(), 1);
    ExpectString(c"Object.keys(obj)[0]".as_ptr(), c"foo".as_ptr());
    ExpectInt32(c"Object.values(obj).length".as_ptr(), 1);
    ExpectString(c"Object.values(obj)[0]".as_ptr(), c"foofoo".as_ptr());
}

pub static register_EnumeratorsAndUnenumerableNamedProperties: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_EnumeratorsAndUnenumerableNamedProperties() {
    RegisterThreadedTest::ctor(
        register_EnumeratorsAndUnenumerableNamedProperties.p(),
        Some(TestEnumeratorsAndUnenumerableNamedProperties),
        c"EnumeratorsAndUnenumerableNamedProperties".as_ptr(),
    );
}

pub static register_test_EnumeratorsAndUnenumerableNamedProperties: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_EnumeratorsAndUnenumerableNamedProperties() {
    CcTest::ctor(
        register_test_EnumeratorsAndUnenumerableNamedProperties.p(),
        Some(TestEnumeratorsAndUnenumerableNamedProperties),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"EnumeratorsAndUnenumerableNamedProperties".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_EnumeratorsAndUnenumerableNamedProperties.p());
}

pub unsafe fn QueryInterceptorForFoo_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    QueryInterceptorForFoo(rt::same_bytes(p0), p1)
}

pub unsafe fn QueryInterceptorForFoo(property: Local<Name>, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    // Don't intercept anything except "foo."
    if !Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
        Local::<String_>::op_arrow(&v8_str(c"foo".as_ptr())) as *const Value,
        Isolate::GetCurrentContext(PropertyCallbackInfo::<Integer>::GetIsolate::<
            { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
        >(info)),
        Local::<Value>::new_T_373::<Name>(property),
    )) {
        return intercepted::kNo;
    }
    // "foo" is enumerable.
    ReturnValue::<Integer>::Set_i32(
        &mut PropertyCallbackInfo::<Integer>::GetReturnValue::<
            { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kReturnValueIndex },
        >(info),
        None_ as i32,
    );
    intercepted::kYes
}

/// Test that calls to the query interceptor are independent of each
/// other.
pub unsafe fn TestEnumeratorsAndUnenumerableNamedPropertiesWithoutSet() {
    // The enumerator interceptor returns a list
    // of items which are filtered according to the
    // properties defined in the query interceptor.
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const obj),
        &NamedPropertyHandlerConfiguration::new(
            Some(ConcatNamedPropertyGetter_plain),
            None,
            Some(QueryInterceptorForFoo_plain),
            None,
            Some(EnumCallbackWithNames),
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const obj),
            LocalContext::local(context),
        ))),
    ));
    ExpectInt32(c"Object.getOwnPropertyNames(obj).length".as_ptr(), 3);
    ExpectString(c"Object.getOwnPropertyNames(obj)[0]".as_ptr(), c"foo".as_ptr());
    ExpectString(c"Object.getOwnPropertyNames(obj)[1]".as_ptr(), c"baz".as_ptr());
    ExpectString(c"Object.getOwnPropertyNames(obj)[2]".as_ptr(), c"10".as_ptr());
    ExpectTrue(c"Object.getOwnPropertyDescriptor(obj, 'foo').enumerable".as_ptr());
    ExpectInt32(c"Object.keys(obj).length".as_ptr(), 1);
}

pub static register_EnumeratorsAndUnenumerableNamedPropertiesWithoutSet: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_EnumeratorsAndUnenumerableNamedPropertiesWithoutSet() {
    RegisterThreadedTest::ctor(
        register_EnumeratorsAndUnenumerableNamedPropertiesWithoutSet.p(),
        Some(TestEnumeratorsAndUnenumerableNamedPropertiesWithoutSet),
        c"EnumeratorsAndUnenumerableNamedPropertiesWithoutSet".as_ptr(),
    );
}

pub static register_test_EnumeratorsAndUnenumerableNamedPropertiesWithoutSet: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_EnumeratorsAndUnenumerableNamedPropertiesWithoutSet() {
    CcTest::ctor(
        register_test_EnumeratorsAndUnenumerableNamedPropertiesWithoutSet.p(),
        Some(TestEnumeratorsAndUnenumerableNamedPropertiesWithoutSet),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"EnumeratorsAndUnenumerableNamedPropertiesWithoutSet".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_EnumeratorsAndUnenumerableNamedPropertiesWithoutSet.p());
}

pub unsafe fn TestEnumeratorsAndUnenumerableIndexedProperties() {
    // The enumerator interceptor returns a list
    // of items which are filtered according to the
    // properties defined in the query interceptor.
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
        Local::<ObjectTemplate>::op_arrow(&raw const obj),
        &IndexedPropertyHandlerConfiguration::new(
            Some(ConcatIndexedPropertyGetter),
            None,
            Some(RestrictiveIndexedQuery),
            None,
            Some(EnumCallbackWithIndices),
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const obj),
            LocalContext::local(context),
        ))),
    ));
    ExpectInt32(c"Object.getOwnPropertyNames(obj).length".as_ptr(), 3);
    ExpectString(c"Object.getOwnPropertyNames(obj)[0]".as_ptr(), c"10".as_ptr());
    ExpectString(c"Object.getOwnPropertyNames(obj)[1]".as_ptr(), c"12".as_ptr());
    ExpectString(c"Object.getOwnPropertyNames(obj)[2]".as_ptr(), c"14".as_ptr());
    ExpectFalse(c"Object.getOwnPropertyDescriptor(obj, '10').enumerable".as_ptr());
    ExpectTrue(c"Object.getOwnPropertyDescriptor(obj, '12').enumerable".as_ptr());
    ExpectInt32(c"Object.entries(obj).length".as_ptr(), 1);
    ExpectString(c"Object.entries(obj)[0][0]".as_ptr(), c"12".as_ptr());
    ExpectInt32(c"Object.entries(obj)[0][1]".as_ptr(), 24);
    ExpectInt32(c"Object.keys(obj).length".as_ptr(), 1);
    ExpectString(c"Object.keys(obj)[0]".as_ptr(), c"12".as_ptr());
    ExpectInt32(c"Object.values(obj).length".as_ptr(), 1);
    ExpectInt32(c"Object.values(obj)[0]".as_ptr(), 24);
}

pub static register_EnumeratorsAndUnenumerableIndexedProperties: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_EnumeratorsAndUnenumerableIndexedProperties() {
    RegisterThreadedTest::ctor(
        register_EnumeratorsAndUnenumerableIndexedProperties.p(),
        Some(TestEnumeratorsAndUnenumerableIndexedProperties),
        c"EnumeratorsAndUnenumerableIndexedProperties".as_ptr(),
    );
}

pub static register_test_EnumeratorsAndUnenumerableIndexedProperties: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_EnumeratorsAndUnenumerableIndexedProperties() {
    CcTest::ctor(
        register_test_EnumeratorsAndUnenumerableIndexedProperties.p(),
        Some(TestEnumeratorsAndUnenumerableIndexedProperties),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"EnumeratorsAndUnenumerableIndexedProperties".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_EnumeratorsAndUnenumerableIndexedProperties.p());
}

pub unsafe fn TestEnumeratorsAndForIn() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const obj),
        &NamedPropertyHandlerConfiguration::new(
            Some(ConcatNamedPropertyGetter_plain),
            None,
            Some(RestrictiveNamedQuery_plain),
            None,
            Some(NamedEnum),
            Local::<Data>::new(),
            property_handler_flags::kNone,
        ),
    );
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const obj),
            LocalContext::local(context),
        ))),
    ));
    ExpectInt32(c"Object.getOwnPropertyNames(obj).length".as_ptr(), 3);
    ExpectString(c"Object.getOwnPropertyNames(obj)[0]".as_ptr(), c"foo".as_ptr());
    ExpectTrue(c"Object.getOwnPropertyDescriptor(obj, 'foo').enumerable".as_ptr());
    CompileRun(c"let concat = '';for(var prop in obj) {  concat += `key:${prop}:value:${obj[prop]}`;}".as_ptr());
    // Check that for...in only iterates over enumerable properties.
    ExpectString(c"concat".as_ptr(), c"key:foo:value:foofoo".as_ptr());
}

pub static register_EnumeratorsAndForIn: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_EnumeratorsAndForIn() {
    RegisterThreadedTest::ctor(
        register_EnumeratorsAndForIn.p(),
        Some(TestEnumeratorsAndForIn),
        c"EnumeratorsAndForIn".as_ptr(),
    );
}

pub static register_test_EnumeratorsAndForIn: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_EnumeratorsAndForIn() {
    CcTest::ctor(
        register_test_EnumeratorsAndForIn.p(),
        Some(TestEnumeratorsAndForIn),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"EnumeratorsAndForIn".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_EnumeratorsAndForIn.p());
}

pub unsafe fn DatabaseGetter(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    let context = Isolate::GetCurrentContext(PropertyCallbackInfo::<Value>::GetIsolate::<
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
    >(info));
    let mut maybe_db = Object::GetRealNamedProperty(
        Local::<Object>::op_arrow(&PropertyCallbackInfo::<Value>::Holder::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
        >(info)),
        context,
        Local::<Name>::new_T_373::<String_>(v8_str(c"db".as_ptr())),
    );
    if maybe_db.IsEmpty() {
        return intercepted::kNo;
    }
    let db = MaybeLocal::<Value>::ToLocalChecked(&raw mut maybe_db).v8_As_const_432_fa655::<Object>();
    if !Maybe::<bool>::v8_FromJust_d919d(&mut Object::Has_Local_Value(
        Local::<Object>::op_arrow(&raw const db),
        context,
        Local::<Value>::new_T_373::<Name>(name),
    )) {
        return intercepted::kNo;
    }
    // Side effects are allowed only when the property is present or throws.
    ApiTestFuzzer::Fuzz();
    ReturnValue::<Value>::Set_T::<Value>(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&raw const db),
            context,
            Local::<Value>::new_T_373::<Name>(name),
        )),
    );
    intercepted::kYes
}

pub unsafe fn DatabaseGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    DatabaseGetter(rt::same_bytes(p0), p1)
}

pub unsafe fn DatabaseSetter(
    name: Local<Name>,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    let context = Isolate::GetCurrentContext(PropertyCallbackInfo::<Boolean>::GetIsolate::<
        { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
    >(info));
    if Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
        Local::<Name>::op_arrow(&raw const name) as *const Value,
        context,
        Local::<Value>::new_T_373::<String_>(v8_str(c"db".as_ptr())),
    )) {
        return intercepted::kNo;
    }
    // Side effects are allowed only when the property is present or throws.
    ApiTestFuzzer::Fuzz();
    let db = MaybeLocal::<Value>::ToLocalChecked(&mut Object::GetRealNamedProperty(
        Local::<Object>::op_arrow(&PropertyCallbackInfo::<Boolean>::Holder::<
            { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kHolderIndex },
        >(info)),
        context,
        Local::<Name>::new_T_373::<String_>(v8_str(c"db".as_ptr())),
    ))
    .v8_As_const_432_fa655::<Object>();
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&raw const db),
        context,
        Local::<Value>::new_T_373::<Name>(name),
        value,
    ));
    intercepted::kYes
}

pub unsafe fn DatabaseSetter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> Intercepted {
    DatabaseSetter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

pub unsafe fn TestNonMaskingInterceptorGlobalEvalRegression() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    let interceptor_templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    let mut conf = NamedPropertyHandlerConfiguration::new(
        Some(DatabaseGetter_plain),
        Some(DatabaseSetter_plain),
        None,
        None,
        None,
        Local::<Data>::new(),
        property_handler_flags::kNone,
    );
    conf.flags = property_handler_flags::kNonMasking;
    ObjectTemplate::SetHandler(Local::<ObjectTemplate>::op_arrow(&raw const interceptor_templ), &raw const conf);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"intercepted_1".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const interceptor_templ),
            LocalContext::local(context),
        ))),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"intercepted_2".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const interceptor_templ),
            LocalContext::local(context),
        ))),
    ));
    // Init dbs.
    CompileRun(c"intercepted_1.db = {};intercepted_2.db = {};".as_ptr());
    ExpectInt32(c"var obj = intercepted_1;obj.x = 4;eval('obj.x');eval('obj.x');eval('obj.x');obj = intercepted_2;obj.x = 9;eval('obj.x');".as_ptr(), 9);
}

pub static register_NonMaskingInterceptorGlobalEvalRegression: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_NonMaskingInterceptorGlobalEvalRegression() {
    RegisterThreadedTest::ctor(
        register_NonMaskingInterceptorGlobalEvalRegression.p(),
        Some(TestNonMaskingInterceptorGlobalEvalRegression),
        c"NonMaskingInterceptorGlobalEvalRegression".as_ptr(),
    );
}

pub static register_test_NonMaskingInterceptorGlobalEvalRegression: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NonMaskingInterceptorGlobalEvalRegression() {
    CcTest::ctor(
        register_test_NonMaskingInterceptorGlobalEvalRegression.p(),
        Some(TestNonMaskingInterceptorGlobalEvalRegression),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"NonMaskingInterceptorGlobalEvalRegression".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_NonMaskingInterceptorGlobalEvalRegression.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayLike {
    pub data_: vector_i32,
    pub index_of_count_: u32,
}

impl rt::Destroy for ArrayLike {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayLike) { ArrayLike::dtor(this) }
}

impl ArrayLike {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: vector_i32::new(), index_of_count_: 0 } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_i32::__Cr_dtor_6810b(&raw mut (*this).data_); }

    #[inline]
    pub unsafe fn Getter(index: u32, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
        let data = &raw mut (*GetData::<
            Value,
            Self,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kCallbackInfoIndex },
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info))
        .data_;
        if (index as usize) < vector_i32::size(data) {
            ReturnValue::<Value>::Set_i32(
                &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                *vector_i32::op_index(data, index as usize),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }

    #[inline]
    pub unsafe fn Query(index: u32, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
        let data = &raw mut (*GetData::<
            Integer,
            Self,
            { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kCallbackInfoIndex },
            { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
        >(info))
        .data_;
        if (index as usize) < vector_i32::size(data) {
            return intercepted::kYes;
        }
        intercepted::kNo
    }

    #[inline]
    pub unsafe fn IndexOf(
        value: Local<Value>,
        mut start_index: u32,
        mut end_index: u32,
        in_out_length: *mut u32,
        info: *const PropertyCallbackInfo<()>,
    ) -> u32 {
        let self_ = GetData::<
            (),
            Self,
            { PropertyCallbackInfo::<()>::PropertyCallbackInfo_void_Enum_kCallbackInfoIndex },
            { PropertyCallbackInfo::<()>::PropertyCallbackInfo_void_Enum_kIsolateIndex },
        >(info);
        (*self_).index_of_count_ = (*self_).index_of_count_.wrapping_add(1);
        let context = Isolate::GetCurrentContext(PropertyCallbackInfo::<()>::GetIsolate::<
            { PropertyCallbackInfo::<()>::PropertyCallbackInfo_void_Enum_kIsolateIndex },
        >(info));
        let data = &raw mut (*self_).data_;
        let length = vector_i32::size(data) as u32;
        *in_out_length = length;
        // This array contains only int32_t values.
        if !Value::IsInt32(Local::<Value>::op_arrow(&raw const value)) {
            return kMaxUInt32;
        }
        let needle = Int32::Value(Local::<Int32>::op_arrow(&MaybeLocal::<Int32>::ToLocalChecked(&mut Value::ToInt32(
            Local::<Value>::op_arrow(&raw const value),
            context,
        ))));
        // Cap the indices, in case the builtin used arbitrary "length" value.
        start_index = start_index.min(length);
        end_index = end_index.min(length);
        let begin = vector_i32::begin(data).__Cr_op_add_isize_const_972f5(start_index as isize);
        let end = vector_i32::begin(data).__Cr_op_add_isize_const_972f5(end_index as isize);
        let iter = find___wrap_iter_i32_ptr_i32(begin, end, needle);
        if __Cr_op_eq_T_T_bc68b::<i32>(iter, vector_i32::end(data)) {
            return kMaxUInt32;
        }
        __Cr_distance_T_T_73_d2a2d::<i32>(vector_i32::begin(data), iter) as u32
    }

    pub unsafe fn IndexOf_plain(p0: usize, p1: u32, p2: u32, p3: *mut u32, p4: *const PropertyCallbackInfo<()>) -> u32 {
        Self::IndexOf(rt::same_bytes(p0), p1, p2, p3, p4)
    }

    #[inline]
    pub unsafe fn LengthGetter(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        let self_ = GetData::<
            Value,
            Self,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kCallbackInfoIndex },
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        ReturnValue::<Value>::Set_u32(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            vector_i32::size(&raw const (*self_).data_) as u32,
        );
    }

    pub unsafe fn LengthGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::LengthGetter(rt::same_bytes(p0), p1)
    }
}

pub unsafe fn TestArrayLikeInterceptor() {
    let isolate = CcTest::isolate();
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).fast_api_indexof, true);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    let N: usize = 512;
    let mut array_like = ArrayLike::new();
    let _array_like = rt::guard(&raw mut array_like);
    vector_i32::__Cr_reserve_usize_4df19(&raw mut array_like.data_, N);
    for i in 0..N {
        vector_i32::__Cr_push_back_T_780bf(&raw mut array_like.data_, i.wrapping_add(15) as i32);
    }
    let interceptor_templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    let mut conf = IndexedPropertyHandlerConfiguration::new(
        Some(ArrayLike::Getter),
        None,
        Some(ArrayLike::Query),
        None,
        None,
        Local::<Data>::new(),
        property_handler_flags::kNone,
    );
    conf.index_of = Some(ArrayLike::IndexOf_plain);
    conf.data = Local::<Data>::new_T_373::<External>(MakeData(isolate, &raw mut array_like as *mut rt::c_void));
    ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
        Local::<ObjectTemplate>::op_arrow(&raw const interceptor_templ),
        &raw const conf,
    );
    Template::SetNativeDataProperty(
        Local::<ObjectTemplate>::op_arrow(&raw const interceptor_templ) as *mut Template,
        Local::<Name>::new_T_373::<String_>(v8_str(c"length".as_ptr())),
        Some(ArrayLike::LengthGetter_plain),
        None,
        conf.data,
        ReadOnly,
        side_effect_type::kHasNoSideEffect,
        side_effect_type::kHasSideEffect,
    );
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"interceptor".as_ptr())),
        Local::<Value>::new_T_373::<Object>(MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const interceptor_templ),
            LocalContext::local(context),
        ))),
    ));
    ExpectInt32(c"interceptor.length".as_ptr(), N as i32);
    ExpectInt32(c"interceptor[153-15]".as_ptr(), 153);
    ExpectInt32(c"Array.prototype.indexOf.call(interceptor, 153);".as_ptr(), 153 - 15);
    let _cmp = base_CmpEQImpl_T_i32_455_c5fa3(array_like.index_of_count_, 1);
    rt::check!(_cmp, V8_Fatal, c"array_like.index_of_count_ == 1");
}

pub static register_ArrayLikeInterceptor: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_ArrayLikeInterceptor() {
    RegisterThreadedTest::ctor(
        register_ArrayLikeInterceptor.p(),
        Some(TestArrayLikeInterceptor),
        c"ArrayLikeInterceptor".as_ptr(),
    );
}

pub static register_test_ArrayLikeInterceptor: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayLikeInterceptor() {
    CcTest::ctor(
        register_test_ArrayLikeInterceptor.p(),
        Some(TestArrayLikeInterceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"ArrayLikeInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_ArrayLikeInterceptor.p());
}

pub const kCallsTag: u16 = 15;

pub unsafe fn Regress42204611_Getter(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    let calls = External::Value(
        Local::<External>::op_arrow(
            &PropertyCallbackInfo::<Value>::DataV2::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kCallbackInfoIndex },
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            >(info)
            .v8_As_const_432_fa655::<External>(),
        ),
        kCallsTag,
    ) as *mut vector_string;
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"getter".as_ptr(), rt::zeroed!(allocator<i8>));
        vector_string::__Cr_push_back_string_ref_206d1(calls, t_1.live());
    }
    intercepted::kNo
}

pub unsafe fn Regress42204611_Getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    Regress42204611_Getter(rt::same_bytes(p0), p1)
}

pub unsafe fn Regress42204611_Setter(
    name: Local<Name>,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    let calls = External::Value(
        Local::<External>::op_arrow(
            &PropertyCallbackInfo::<Boolean>::DataV2::<
                { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kCallbackInfoIndex },
                { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
            >(info)
            .v8_As_const_432_fa655::<External>(),
        ),
        kCallsTag,
    ) as *mut vector_string;
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"setter".as_ptr(), rt::zeroed!(allocator<i8>));
        vector_string::__Cr_push_back_string_ref_206d1(calls, t_1.live());
    }
    intercepted::kNo
}

pub unsafe fn Regress42204611_Setter_plain(
    p0: usize,
    p1: usize,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    Regress42204611_Setter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

pub unsafe fn Regress42204611_Definer(
    name: Local<Name>,
    descriptor: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    let calls = External::Value(
        Local::<External>::op_arrow(
            &PropertyCallbackInfo::<Boolean>::DataV2::<
                { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kCallbackInfoIndex },
                { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
            >(info)
            .v8_As_const_432_fa655::<External>(),
        ),
        kCallsTag,
    ) as *mut vector_string;
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"definer".as_ptr(), rt::zeroed!(allocator<i8>));
        vector_string::__Cr_push_back_string_ref_206d1(calls, t_1.live());
    }
    intercepted::kNo
}

pub unsafe fn Regress42204611_Definer_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    Regress42204611_Definer(rt::same_bytes(p0), p1, p2)
}

/// Regression test for crbug.com/42204611
pub unsafe fn TestRegress42204611() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut calls = vector_string::new();
    let _calls = rt::guard(&raw mut calls);
    let calls_ext = External::New(CcTest::isolate(), &raw mut calls as *mut rt::c_void, kCallsTag);
    let object_template = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const object_template),
        &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandlerFla(
            Some(Regress42204611_Getter_plain),
            Some(Regress42204611_Setter_plain),
            None,
            None,
            None,
            Some(Regress42204611_Definer_plain),
            Local::<Data>::new_T_373::<External>(calls_ext),
            property_handler_flags::kNonMasking | property_handler_flags::kHasNoSideEffect,
        ),
    );
    let ctx = Context::New(
        CcTest::isolate(),
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(object_template),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    {
        rt::local!(scope, Context_Scope);
        Context_Scope::ctor(scope, ctx);
        let _scope = rt::guard(scope);
        CompileRun(c"Object.defineProperty(globalThis, 'key', {  value: 9, enumerable: true, configurable: true, writable: true})".as_ptr());
    }
    // We should intercept:
    //   1. The getter when getting the current property attributes,
    //   2. The definer when trying to intercept the define itself,
    //   3. The setter when applying the property descriptor.
    let _cmp: bool = {
        rt::temp!(t_2, [basic_string<i8>; 3]);
        rt::temp!(t_1, vector_string);
        vector_string::__Cr_ctor_initializer_list_string_a6bf0(
            t_1.p(),
            initializer_list::<basic_string<i8>> {
                __begin_: {
                    let a_3 = t_2.p() as *mut basic_string<i8>;
                    <basic_string<i8>>::ctor_0(a_3, c"getter".as_ptr(), rt::zeroed!(allocator<i8>));
                    <basic_string<i8>>::ctor_0(a_3.add(1), c"definer".as_ptr(), rt::zeroed!(allocator<i8>));
                    <basic_string<i8>>::ctor_0(a_3.add(2), c"setter".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                } as *const basic_string<i8>,
                __size_: 3,
            },
        );
        CmpEQImpl_3735(&raw const calls, t_1.live())
    };
    rt::check!(_cmp, V8_Fatal, c"calls == std::vector<std::string>({\"getter\", \"definer\", \"setter\"})");
}

pub static register_Regress42204611: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_Regress42204611() {
    RegisterThreadedTest::ctor(register_Regress42204611.p(), Some(TestRegress42204611), c"Regress42204611".as_ptr());
}

pub static register_test_Regress42204611: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_Regress42204611() {
    CcTest::ctor(
        register_test_Regress42204611.p(),
        Some(TestRegress42204611),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"Regress42204611".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_Regress42204611.p());
}

pub unsafe fn ThrowingQueryCallback_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    ThrowingQueryCallback(rt::same_bytes(p0), p1)
}

pub unsafe fn ThrowingQueryCallback(property: Local<Name>, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    ApiTestFuzzer::Fuzz();
    let throw_on_query = *GetData::<
        Integer,
        bool,
        { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kCallbackInfoIndex },
        { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
    >(info);
    if !throw_on_query {
        return intercepted::kNo;
    }
    let isolate = PropertyCallbackInfo::<Integer>::GetIsolate::<
        { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
    >(info);
    let context = Isolate::GetCurrentContext(isolate);
    if Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
        Local::<String_>::op_arrow(&v8_str(c"foo".as_ptr())) as *const Value,
        context,
        Local::<Value>::new_T_373::<Name>(property),
    )) {
        Isolate::ThrowException(
            isolate,
            Local::<Value>::new_T_373::<String_>(v8_str(c"interceptor exception".as_ptr())),
        );
        return intercepted::kYes;
    }
    intercepted::kNo
}

pub unsafe fn TestHasOwnPropertyWithInterceptorThrow() {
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
    let instance_templ = FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const fun_templ));
    let mut throw_on_query = false;
    let data = MakeData(isolate, &raw mut throw_on_query as *mut rt::c_void);
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const instance_templ),
        &NamedPropertyHandlerConfiguration::new(
            None,
            None,
            Some(ThrowingQueryCallback_plain),
            None,
            None,
            Local::<Data>::new_T_373::<External>(data),
            property_handler_flags::kNone,
        ),
    );
    let function = MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
        Local::<FunctionTemplate>::op_arrow(&raw const fun_templ),
        LocalContext::local(env),
    ));
    let obj = MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
        Local::<Function>::op_arrow(&raw const function),
        LocalContext::local(env),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(obj),
    ));
    // Turn off throw while installing property behind masking interceptor.
    throw_on_query = false;
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&raw const obj),
            LocalContext::local(env),
            Local::<Value>::new_T_373::<String_>(v8_str(c"foo".as_ptr())),
            Local::<Value>::new_T_373::<Number>(v8_num(42.0))
        )),
        V8_Fatal,
        c"obj->Set(env.local(), v8_str(\"foo\"), v8_num(42)).FromJust()"
    );
    throw_on_query = true;
    // Check hasOwnProperty via api.
    {
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(try_catch, isolate);
        let _try_catch = rt::guard(try_catch);
        let result = Object::HasOwnProperty_Local_Name(
            Local::<Object>::op_arrow(&raw const obj),
            LocalContext::local(env),
            Local::<Name>::new_T_373::<String_>(v8_str(c"foo".as_ptr())),
        );
        rt::check!(result.v8_IsNothing_const_179c1(), V8_Fatal, c"result.IsNothing()");
        rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
        rt::check!(
            Value::StrictEquals(
                Local::<Value>::op_arrow(&TryCatch::Exception(try_catch)),
                Local::<Value>::new_T_373::<String_>(v8_str(c"interceptor exception".as_ptr()))
            ),
            V8_Fatal,
            c"try_catch.Exception()->StrictEquals(v8_str(\"interceptor exception\"))"
        );
    }
    // Check hasOwnProperty via js.
    {
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(try_catch, isolate);
        let _try_catch_2 = rt::guard(try_catch);
        let result = CompileRun(
            c"\n      var r;\n      try { r = obj.hasOwnProperty('foo'); } catch(e) { r = e; }\n      r;\n    "
                .as_ptr(),
        );
        rt::check!(
            Value::StrictEquals(
                Local::<Value>::op_arrow(&raw const result),
                Local::<Value>::new_T_373::<String_>(v8_str(c"interceptor exception".as_ptr()))
            ),
            V8_Fatal,
            c"result->StrictEquals(v8_str(\"interceptor exception\"))"
        );
    }
}

pub static register_HasOwnPropertyWithInterceptorThrow: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_HasOwnPropertyWithInterceptorThrow() {
    RegisterThreadedTest::ctor(
        register_HasOwnPropertyWithInterceptorThrow.p(),
        Some(TestHasOwnPropertyWithInterceptorThrow),
        c"HasOwnPropertyWithInterceptorThrow".as_ptr(),
    );
}

pub static register_test_HasOwnPropertyWithInterceptorThrow: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HasOwnPropertyWithInterceptorThrow() {
    CcTest::ctor(
        register_test_HasOwnPropertyWithInterceptorThrow.p(),
        Some(TestHasOwnPropertyWithInterceptorThrow),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"HasOwnPropertyWithInterceptorThrow".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_HasOwnPropertyWithInterceptorThrow.p());
}

pub unsafe fn ReenterOnLexicalQuery_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    ReenterOnLexicalQuery(rt::same_bytes(p0), p1)
}

/// Query interceptor that, on the outer script's first lexical name, re-enters
/// V8 to compile an inner script declaring c_0..c_9. That inner script grows the
/// (full) ScriptContextTable into a fresh, larger table.
pub unsafe fn ReenterOnLexicalQuery(property: Local<Name>, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    let isolate = PropertyCallbackInfo::<Integer>::GetIsolate::<
        { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
    >(info);
    rt::local!(name, String__Utf8Value);
    String__Utf8Value::ctor(name, isolate, Local::<Value>::new_T_373::<Name>(property));
    let _name = rt::guard(name);
    if String__Utf8Value::op_deref(name).is_null() || strncmp(String__Utf8Value::op_deref(name), c"v_".as_ptr(), 2) != 0
    {
        return intercepted::kNo;
    }
    rt::local!(inner, basic_string<i8>);
    <basic_string<i8>>::ctor(inner);
    let _inner = rt::guard(inner);
    for i in 0..9i32 {
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_2.p(), c"let c_".as_ptr(), {
                        to_string_i32(t_3.p(), i);
                        t_3.live()
                    });
                    t_2.live()
                },
                c" = 0;\n".as_ptr(),
            );
            <basic_string<i8>>::op_add_assign_string_ref(inner, t_1.live());
        }
    }
    <basic_string<i8>>::op_add_assign_i8_ptr(inner, c"let c_9 = 1234;\n".as_ptr());
    CompileRun(<basic_string<i8>>::__Cr_c_str_const_e0295(inner));
    intercepted::kNo
}

/// Adds script contexts until the native context's ScriptContextTable is full,
/// so that the next NewScriptContext grows (and reallocates) it.
pub unsafe fn FillScriptContextTableToCapacity(context: Local<Context>) {
    let mut i: i32 = 0;
    loop {
        let i_context = DirectHandle::<crate::src::objects::contexts::Context>::new_T_669::<NativeContext>(
            Utils::OpenDirectHandle_Context_ptr(Local::<Context>::op_deref(&raw const context), false),
        );
        let table = crate::src::objects::contexts::Context::script_context_table(
            crate::src::objects::contexts::Context::native_context(
                i_context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            )
            .op_arrow() as *const crate::src::objects::contexts::Context,
        );
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut ScriptContextTable::length(
            table.op_arrow(),
            kAcquireLoad,
        )) as i32;
        let capacity = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
            &mut TaggedArrayBase_442b::internal_capacity_const_4ef1a(table.op_arrow() as *const TaggedArrayBase_442b),
        ) as i32;
        if length > 0 && length == capacity {
            break;
        }
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_2.p(), c"let d_".as_ptr(), {
                        to_string_i32(t_3.p(), i);
                        t_3.live()
                    });
                    t_2.live()
                },
                c" = 0;".as_ptr(),
            );
            CompileRun(<basic_string<i8>>::__Cr_c_str_const_e0295(t_1.live()));
        }
        i = i.wrapping_add(1);
    }
}

/// Regression test for a re-entrancy bug in NewScriptContext: a global-object
/// property interceptor invoked from the name-clash check can grow and replace
/// the ScriptContextTable. Extending the stale table captured before the loop
/// resurrected the pre-interceptor table, dropping the re-entrant additions, so
/// two contexts ended up at the same index and cached global ICs read/wrote out
/// of bounds.
pub unsafe fn TestScriptContextTableReentrancy() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let global_template = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const global_template),
        &NamedPropertyHandlerConfiguration::new(
            None,
            None,
            Some(ReenterOnLexicalQuery_plain),
            None,
            None,
            Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
            property_handler_flags::kHasDontDeleteProperty,
        ),
    );
    let context = Context::New(
        isolate,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global_template),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, context);
    let _context_scope = rt::guard(context_scope);
    FillScriptContextTableToCapacity(context);
    // Compiling the outer script grabs a handle to the now-full table and, via
    // the clash check for `v_0`, re-enters V8 through the interceptor, which
    // declares an inner script (c_0..c_9) that grows and replaces the table.
    CompileRun(c"let v_0 = 0;".as_ptr());
    // Both the inner script's lexicals and the outer script's must survive: with
    // the stale-handle bug the outer Add dropped the inner script's context, so
    // c_9 was lost entirely.
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1234, v8_run_int32(c"c_9".as_ptr()));
    rt::check!(_cmp, V8_Fatal, c"1234 == v8_run_int32(\"c_9\")");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, v8_run_int32(c"v_0".as_ptr()));
    rt::check!(_cmp, V8_Fatal, c"0 == v8_run_int32(\"v_0\")");
}

pub static register_test_ScriptContextTableReentrancy: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ScriptContextTableReentrancy() {
    CcTest::ctor(
        register_test_ScriptContextTableReentrancy.p(),
        Some(TestScriptContextTableReentrancy),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"ScriptContextTableReentrancy".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_ScriptContextTableReentrancy.p());
}

pub unsafe fn ReenterAndDeclareEarlierName_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    ReenterAndDeclareEarlierName(rt::same_bytes(p0), p1)
}

/// Query interceptor that, the first time it sees the outer script's second
/// lexical name `b`, re-enters V8 to declare `a` -- a name the outer clash
/// check has already passed by then.
pub unsafe fn ReenterAndDeclareEarlierName(
    property: Local<Name>,
    info: *const PropertyCallbackInfo<Integer>,
) -> Intercepted {
    let isolate = PropertyCallbackInfo::<Integer>::GetIsolate::<
        { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
    >(info);
    rt::local!(name, String__Utf8Value);
    String__Utf8Value::ctor(name, isolate, Local::<Value>::new_T_373::<Name>(property));
    let _name = rt::guard(name);
    if String__Utf8Value::op_deref(name).is_null() || strcmp(String__Utf8Value::op_deref(name), c"b".as_ptr()) != 0 {
        return intercepted::kNo;
    }
    let declared_a = GetData::<
        Integer,
        bool,
        { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kCallbackInfoIndex },
        { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
    >(info);
    if !*declared_a {
        *declared_a = true;
        CompileRun(c"let a = 1;".as_ptr());
    }
    intercepted::kNo
}

/// Regression test: the name-clash check in NewScriptContext runs before each
/// name's interceptor, so a re-entrant declaration colliding with an
/// already-checked name used to slip past clash detection and end up as a
/// silent duplicate binding added by ScriptContextTable::Add. Compiling
/// `let a; let b;` re-enters on `b` to declare `a`, which must turn the outer
/// `a` into a redeclaration SyntaxError rather than a second binding.
pub unsafe fn TestScriptContextTableReentrantClash() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut declared_a = false;
    let global_template = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetHandler(
        Local::<ObjectTemplate>::op_arrow(&raw const global_template),
        &NamedPropertyHandlerConfiguration::new(
            None,
            None,
            Some(ReenterAndDeclareEarlierName_plain),
            None,
            None,
            Local::<Data>::new_T_373::<External>(MakeData(isolate, &raw mut declared_a as *mut rt::c_void)),
            property_handler_flags::kHasDontDeleteProperty,
        ),
    );
    let context = Context::New(
        isolate,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global_template),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, context);
    let _context_scope = rt::guard(context_scope);
    rt::local!(try_catch, TryCatch);
    TryCatch::ctor(try_catch, isolate);
    let _try_catch = rt::guard(try_catch);
    CompileRun(c"let a; let b;".as_ptr());
    rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
    rt::check!(
        Value::IsNativeError(Local::<Value>::op_arrow(&TryCatch::Exception(try_catch))),
        V8_Fatal,
        c"try_catch.Exception()->IsNativeError()"
    );
    rt::local!(message, String__Utf8Value);
    String__Utf8Value::ctor(
        message,
        isolate,
        Local::<Value>::new_T_373::<String_>(Message::Get(Local::<Message>::op_arrow(&TryCatch::Message(try_catch)))),
    );
    let _message = rt::guard(message);
    rt::check!(
        !strstr_i8_ptr_i8_ptr_f5909(String__Utf8Value::op_deref(message), c"has already been declared".as_ptr())
            .is_null(),
        V8_Fatal,
        c"(strstr(*message, \"has already been declared\")) != nullptr"
    );
    // The re-entrant declaration committed before the outer script was rejected.
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, v8_run_int32(c"a".as_ptr()));
    rt::check!(_cmp, V8_Fatal, c"1 == v8_run_int32(\"a\")");
}

pub static register_test_ScriptContextTableReentrantClash: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ScriptContextTableReentrantClash() {
    CcTest::ctor(
        register_test_ScriptContextTableReentrantClash.p(),
        Some(TestScriptContextTableReentrantClash),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"ScriptContextTableReentrantClash".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_ScriptContextTableReentrantClash.p());
}

pub const kDenseInterceptorLength: u32 = 2;

pub unsafe fn DenseSetterMonomorphicBypass(
    index: u32,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    if index >= kDenseInterceptorLength {
        return intercepted::kNo;
    }
    let setter_count = GetData::<
        Boolean,
        i32,
        { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kCallbackInfoIndex },
        { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
    >(info);
    *setter_count = (*setter_count).wrapping_add(1);
    intercepted::kYes
}

pub unsafe fn DenseSetterMonomorphicBypass_plain(
    p0: u32,
    p1: usize,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    DenseSetterMonomorphicBypass(p0, rt::same_bytes(p1), p2)
}

pub unsafe fn TestRegressKeyedStoreICMonomorphicBypassInterceptor() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let mut setter_count: i32 = 0;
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
    ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
        Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
            &raw const templ,
        ))),
        &IndexedPropertyHandlerConfiguration::new(
            None,
            Some(DenseSetterMonomorphicBypass_plain),
            None,
            None,
            None,
            Local::<Data>::new_T_373::<External>(MakeData(isolate, &raw mut setter_count as *mut rt::c_void)),
            property_handler_flags::kNone,
        ),
    );
    let obj = MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
        Local::<Function>::op_arrow(&MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local::<FunctionTemplate>::op_arrow(&raw const templ),
            LocalContext::local(env),
        ))),
        LocalContext::local(env),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())),
        Local::<Value>::new_T_373::<Object>(obj),
    ));
    // Index 2 is outside [0, length), so it is not intercepted and goes to
    // the fast elements backing store (allocating capacity > 2) while making
    // the IC monomorphic with StoreFastElementIC_InBounds.
    // Indices 0 and 1 are in [0, length) and must call the interceptor.
    CompileRun(c"function f(o, i, v) { o[i] = v; }\n%PrepareFunctionForOptimization(f);\nf(obj, 2, 1);\nf(obj, 0, 2);\nf(obj, 1, 3);\n".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(2, setter_count);
    rt::check!(_cmp, V8_Fatal, c"2 == setter_count");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, v8_run_int32(c"obj[2]".as_ptr()));
    rt::check!(_cmp, V8_Fatal, c"1 == v8_run_int32(\"obj[2]\")");
    rt::check!(
        Value::IsUndefined(Local::<Value>::op_arrow(&CompileRun(c"obj[0]".as_ptr()))),
        V8_Fatal,
        c"CompileRun(\"obj[0]\")->IsUndefined()"
    );
    rt::check!(
        Value::IsUndefined(Local::<Value>::op_arrow(&CompileRun(c"obj[1]".as_ptr()))),
        V8_Fatal,
        c"CompileRun(\"obj[1]\")->IsUndefined()"
    );
}

pub static register_test_RegressKeyedStoreICMonomorphicBypassInterceptor: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_RegressKeyedStoreICMonomorphicBypassInterceptor() {
    CcTest::ctor(
        register_test_RegressKeyedStoreICMonomorphicBypassInterceptor.p(),
        Some(TestRegressKeyedStoreICMonomorphicBypassInterceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"RegressKeyedStoreICMonomorphicBypassInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_RegressKeyedStoreICMonomorphicBypassInterceptor.p());
}
