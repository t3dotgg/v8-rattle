// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/value-mirror.cc, src/inspector/value-mirror.h
// What libv8.so has in another form than src/inspector/value_mirror.rs, or alone.

use super::*;
use crate::include::v8_inspector::{StringBufferVtable, V8InspectorClientVtable};

pub unsafe fn get_properties_for_preview(
    context: Local<Context>,
    object: Local<Object>,
    name_limit: Ptr<i32>,
    index_limit: Ptr<i32>,
    overflow: Ptr<bool>,
    properties: Ptr<vector<PropertyMirror, allocator<PropertyMirror>>>,
) -> bool {
    rt::scoped!(vector<String16, allocator<String16>>, blocklist = vector::<String16, allocator<String16>>::new());
    let mut length: usize = 0;
    if is_array_like(context, object, length.p()) || object.is_string_object() {
        rt::object!(t = String16::construct_from_str(c"length".p()));
        blocklist.push_back_move_2(t);
    } else if WasmValueObject::is_wasm_value_object(Local::from_local_object(object)) {
        rt::object!(t = String16::construct_from_str(c"type".p()));
        blocklist.push_back_move_2(t);
    } else {
        let object_2 = client_for(context);
        rt::scoped!(unique_ptr<StringBuffer, default_delete<StringBuffer>>, client_subtype = rt::same_bytes(((*object_2.cast::<Ptr<V8InspectorClientVtable>>()).value_subtype)(object_2.raw(), rt::same_bytes(Local::<Value>::from_local_object(object)))));
        if {
            let mut t = rt::room!(StringView);
            client_subtype.to_bool() && {
                let object_3 = client_subtype.arrow();
                t = rt::same_bytes(((*object_3.cast::<Ptr<StringBufferVtable>>()).string)(object_3.raw()));
                rt::object!(String16, t_2 = to_string16(t.p()));
                rt::temp!(t_3, String16);
                (*t_2).eq({
                    t_3.p().construct_from_str(c"array".p());
                    t_3.live()
                })
            }
        } {
            rt::object!(t = String16::construct_from_str(c"length".p()));
            blocklist.push_back_move_2(t);
        }
    }
    if object.is_array_buffer() || object.is_shared_array_buffer() {
        {
            rt::object!(t = String16::construct_from_str(c"[[Int8Array]]".p()));
            blocklist.push_back_move_2(t);
        }
        {
            rt::object!(t = String16::construct_from_str(c"[[Uint8Array]]".p()));
            blocklist.push_back_move_2(t);
        }
        {
            rt::object!(t = String16::construct_from_str(c"[[Int16Array]]".p()));
            blocklist.push_back_move_2(t);
        }
        rt::object!(t = String16::construct_from_str(c"[[Int32Array]]".p()));
        blocklist.push_back_move_2(t);
    }
    {
        rt::object!(t = String16::construct_from_str(c"constructor".p()));
        blocklist.push_back_move_2(t);
    }
    let skip_index: i32 =
        if object.is_string_object() { object.as_string_object().value_of().length().wrapping_add(1) } else { -1 };
    rt::scoped!(
        PreviewPropertyAccumulator,
        accumulator = PreviewPropertyAccumulator::new(
            Isolate::get_current(),
            blocklist.p(),
            skip_index,
            name_limit,
            index_limit,
            overflow,
            properties
        )
    );
    ValueMirror::get_properties(context, object, false, false, false, accumulator.p().cast())
}

pub unsafe extern "C" fn native_getter_callback_c(p0: *const FunctionCallbackInfo<Value>) {
    native_getter_callback(Ptr::new(p0))
}

pub unsafe fn create_native_getter(
    context: Local<Context>,
    object: Local<Value>,
    name: Local<Name>,
) -> unique_ptr<ValueMirror, default_delete<ValueMirror>> {
    let isolate = Isolate::get_current();
    rt::object!(try_catch = TryCatch::construct(isolate));
    let data = Array::make(isolate, 2);
    if create_data_property_array(context, data, 0, Local::from_local_name(name)).is_nothing() {
        return unique_ptr::from_ptrrtcvoid(Ptr::null());
    }
    if create_data_property_array(context, data, 1, object).is_nothing() {
        return unique_ptr::from_ptrrtcvoid(Ptr::null());
    }
    let mut function = Local::<Function>::new();
    if !Function::make(
        context,
        Some(native_getter_callback_c),
        Local::from_local_array(data),
        0,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
    )
    .to_local(function.p())
    {
        return unique_ptr::from_ptrrtcvoid(Ptr::null());
    }
    ValueMirror::create(context, Local::from_local_function(function))
}

pub unsafe extern "C" fn native_setter_callback_c(p0: *const FunctionCallbackInfo<Value>) {
    native_setter_callback(Ptr::new(p0))
}

pub unsafe fn create_native_setter(
    context: Local<Context>,
    object: Local<Value>,
    name: Local<Name>,
) -> unique_ptr<ValueMirror, default_delete<ValueMirror>> {
    let isolate = Isolate::get_current();
    rt::object!(try_catch = TryCatch::construct(isolate));
    let data = Array::make(isolate, 2);
    if create_data_property_array(context, data, 0, Local::from_local_name(name)).is_nothing() {
        return unique_ptr::from_ptrrtcvoid(Ptr::null());
    }
    if create_data_property_array(context, data, 1, object).is_nothing() {
        return unique_ptr::from_ptrrtcvoid(Ptr::null());
    }
    let mut function = Local::<Function>::new();
    if !Function::make(
        context,
        Some(native_setter_callback_c),
        Local::from_local_array(data),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
    )
    .to_local(function.p())
    {
        return unique_ptr::from_ptrrtcvoid(Ptr::null());
    }
    ValueMirror::create(context, Local::from_local_function(function))
}

pub unsafe fn client_mirror(
    context: Local<Context>,
    value: Local<Object>,
    subtype: Ptr<String16>,
) -> unique_ptr<ValueMirror, default_delete<ValueMirror>> {
    let object = client_for(context);
    rt::scoped!(unique_ptr<StringBuffer, default_delete<StringBuffer>>, description_for_value_subtype = rt::same_bytes(((*object.cast::<Ptr<V8InspectorClientVtable>>()).description_for_value_subtype)(object.raw(), rt::same_bytes(context), rt::same_bytes(Local::<Value>::from_local_object(value)))));
    if description_for_value_subtype.to_bool() {
        let object_2 = description_for_value_subtype.arrow();
        let mut t: StringView = rt::same_bytes(((*object_2.cast::<Ptr<StringBufferVtable>>()).string)(object_2.raw()));
        rt::object!(String16, t_2 = to_string16(t.p()));
        rt::scoped!(unique_ptr<ObjectMirror, default_delete<ObjectMirror>>, t_3 = make_unique::<_, unique_ptr<ObjectMirror, default_delete<ObjectMirror>>>(ObjectMirror::with_description(value, subtype, t_2)));
        return unique_ptr::<ValueMirror, default_delete<ValueMirror>>::from_unique_ptr(t_3.p());
    }
    if {
        rt::object!(t = String16::construct_from_str(c"error".p()));
        (*subtype).eq(t)
    } {
        rt::object!(String16, description = description_for_error(context, value));
        let isolate = Isolate::get_current();
        if isolate.is_execution_terminating() {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        return unique_ptr::<ValueMirror, default_delete<ValueMirror>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_with_args_object_str(value, *SUBTYPE_ENUM_ERROR.p(), description)).0,
        ));
    }
    if {
        rt::object!(t = String16::construct_from_str(c"array".p()));
        (*subtype).eq(t) && value.is_object()
    } {
        let isolate = Isolate::get_current();
        rt::object!(try_catch = TryCatch::construct(isolate));
        let mut length_value = Local::<Value>::new();
        if {
            rt::temp!(t, String16);
            value
                .get(
                    context,
                    Local::from_local(to_v8_string(isolate, {
                        t.p().construct_from_str(c"length".p());
                        t.live()
                    })),
                )
                .to_local(length_value.p())
        } {
            if length_value.is_int32() {
                rt::object!(
                    String16,
                    t = description_for_collection(isolate, value, length_value.as_int32().value() as usize)
                );
                rt::scoped!(unique_ptr<ObjectMirror, default_delete<ObjectMirror>>, t_2 = make_unique_with_args_object_str(value, *SUBTYPE_ENUM_ARRAY.p(), t));
                return unique_ptr::<ValueMirror, default_delete<ValueMirror>>::from_unique_ptr(t_2.p());
            }
        }
        if try_catch.has_terminated() || isolate.is_execution_terminating() {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
    }
    rt::object!(String16, t = description_for_object(Isolate::get_current(), value));
    rt::scoped!(unique_ptr<ObjectMirror, default_delete<ObjectMirror>>, t_2 = make_unique::<_, unique_ptr<ObjectMirror, default_delete<ObjectMirror>>>(ObjectMirror::new(value, t)));
    unique_ptr::<ValueMirror, default_delete<ValueMirror>>::from_unique_ptr(t_2.p())
}

impl ValueMirror {
    pub unsafe fn create(context: Local<Context>, value: Local<Value>) -> unique_ptr<Self, default_delete<Self>> {
        let isolate = Isolate::get_current();
        if (*value.arrow()).is_null() {
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_with_args_primitive_value_mirror(
                    isolate,
                    value.as_primitive(),
                    *REMOTE_OBJECT_TYPE_ENUM_OBJECT.p(),
                ))
                .0,
            ));
        }
        if value.is_boolean() {
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_with_args_primitive_value_mirror(
                    isolate,
                    value.as_primitive(),
                    *REMOTE_OBJECT_TYPE_ENUM_BOOLEAN.p(),
                ))
                .0,
            ));
        }
        if value.is_number() {
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr_number_mirror(Ptr::to(
                &mut rt::scoped(make_unique::<_, unique_ptr<NumberMirror, default_delete<NumberMirror>>>(
                    NumberMirror::new(isolate, value.as_number()),
                ))
                .0,
            ));
        }
        if value.is_string() {
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_with_args_primitive_value_mirror(
                    isolate,
                    value.as_primitive(),
                    *REMOTE_OBJECT_TYPE_ENUM_STRING.p(),
                ))
                .0,
            ));
        }
        if value.is_bigint() {
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr_bigint_mirror(Ptr::to(
                &mut rt::scoped(make_unique::<_, unique_ptr<BigIntMirror, default_delete<BigIntMirror>>>(
                    BigIntMirror::new(isolate, value.as_bigint()),
                ))
                .0,
            ));
        }
        if value.is_symbol() {
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr_symbol_mirror(Ptr::to(
                &mut rt::scoped(make_unique::<_, unique_ptr<SymbolMirror, default_delete<SymbolMirror>>>(
                    SymbolMirror::new(isolate, value.as_symbol()),
                ))
                .0,
            ));
        }
        if value.is_undefined() {
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_with_args_primitive_value_mirror(
                    isolate,
                    value.as_primitive(),
                    *REMOTE_OBJECT_TYPE_ENUM_UNDEFINED.p(),
                ))
                .0,
            ));
        }
        if !value.is_object() {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        let object = value.as_();
        let object_2 = client_for(context);
        rt::scoped!(unique_ptr<StringBuffer, default_delete<StringBuffer>>, client_subtype = rt::same_bytes(((*object_2.cast::<Ptr<V8InspectorClientVtable>>()).value_subtype)(object_2.raw(), rt::same_bytes(Local::<Value>::from_local_object(object)))));
        if client_subtype.to_bool() {
            rt::local!(subtype, String16);
            let object_3 = client_subtype.arrow();
            to_string16(
                subtype,
                Ptr::to(&mut rt::same_bytes::<_, StringView>(((*object_3.cast::<Ptr<StringBufferVtable>>()).string)(
                    object_3.raw(),
                ))),
            );
            let _subtype = rt::guard(subtype);
            return client_mirror(context, object, subtype);
        }
        if object.is_deferred_module_namespace_object() {
            rt::object!(String16, t = description_for_object(isolate, object));
            rt::scoped!(unique_ptr<ObjectMirror, default_delete<ObjectMirror>>, t_2 = make_unique_with_args_object_str(object, *SUBTYPE_ENUM_DEFERREDMODULE.p(), t));
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(t_2.p());
        }
        if object.is_regexp() {
            let regexp = object.as_regexp();
            rt::object!(String16, t = description_for_regexp(isolate, regexp));
            rt::scoped!(unique_ptr<ObjectMirror, default_delete<ObjectMirror>>, t_2 = make_unique_with_args_local(regexp, *SUBTYPE_ENUM_REGEXP.p(), t));
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(t_2.p());
        }
        if object.is_proxy() {
            let proxy = object.as_proxy();
            rt::object!(String16, t = description_for_proxy(isolate, proxy));
            rt::scoped!(unique_ptr<ObjectMirror, default_delete<ObjectMirror>>, t_2 = make_unique_with_args_local(proxy, *SUBTYPE_ENUM_PROXY.p(), t));
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(t_2.p());
        }
        if object.is_function() {
            let function = object.as_function();
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr_function_mirror(Ptr::to(
                &mut rt::scoped(make_unique::<_, unique_ptr<FunctionMirror, default_delete<FunctionMirror>>>(
                    FunctionMirror::new(function),
                ))
                .0,
            ));
        }
        if object.is_date() {
            let date = object.as_date();
            rt::object!(String16, t = description_for_date(context, date));
            rt::scoped!(unique_ptr<ObjectMirror, default_delete<ObjectMirror>>, t_2 = make_unique_with_args_local(date, *SUBTYPE_ENUM_DATE.p(), t));
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(t_2.p());
        }
        if object.is_promise() {
            let promise = object.as_promise();
            rt::object!(String16, t = description_for_object(isolate, Local::<Object>::from_local_promise(promise)));
            rt::scoped!(unique_ptr<ObjectMirror, default_delete<ObjectMirror>>, t_2 = make_unique_with_args_local(promise, *SUBTYPE_ENUM_PROMISE.p(), t));
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(t_2.p());
        }
        if object.is_native_error() {
            rt::object!(String16, description = description_for_error(context, object));
            if isolate.is_execution_terminating() {
                return unique_ptr::from_ptrrtcvoid(Ptr::null());
            }
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_with_args_object_str(object, *SUBTYPE_ENUM_ERROR.p(), description)).0,
            ));
        }
        if object.is_map() {
            let map = object.as_map();
            rt::object!(
                String16,
                t = description_for_collection(isolate, Local::<Object>::from_local_map(map), map.size())
            );
            rt::scoped!(unique_ptr<ObjectMirror, default_delete<ObjectMirror>>, t_2 = make_unique_with_args_local(map, *SUBTYPE_ENUM_MAP.p(), t));
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(t_2.p());
        }
        if object.is_set() {
            let set = object.as_set();
            rt::object!(
                String16,
                t = description_for_collection(isolate, Local::<Object>::from_local_set(set), set.size())
            );
            rt::scoped!(unique_ptr<ObjectMirror, default_delete<ObjectMirror>>, t_2 = make_unique_with_args_local(set, *SUBTYPE_ENUM_SET.p(), t));
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(t_2.p());
        }
        if object.is_weak_map() {
            rt::object!(String16, t = description_for_object(isolate, object));
            rt::scoped!(unique_ptr<ObjectMirror, default_delete<ObjectMirror>>, t_2 = make_unique_with_args_object_str(object, *SUBTYPE_ENUM_WEAKMAP.p(), t));
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(t_2.p());
        }
        if object.is_weak_set() {
            rt::object!(String16, t = description_for_object(isolate, object));
            rt::scoped!(unique_ptr<ObjectMirror, default_delete<ObjectMirror>>, t_2 = make_unique_with_args_object_str(object, *SUBTYPE_ENUM_WEAKSET.p(), t));
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(t_2.p());
        }
        if object.is_map_iterator() || object.is_set_iterator() {
            rt::object!(String16, t = description_for_object(isolate, object));
            rt::scoped!(unique_ptr<ObjectMirror, default_delete<ObjectMirror>>, t_2 = make_unique_with_args_object_str(object, *SUBTYPE_ENUM_ITERATOR.p(), t));
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(t_2.p());
        }
        if object.is_generator_object() {
            rt::object!(String16, t = description_for_object(isolate, object));
            rt::scoped!(unique_ptr<ObjectMirror, default_delete<ObjectMirror>>, t_2 = make_unique_with_args_object_str(object, *SUBTYPE_ENUM_GENERATOR.p(), t));
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(t_2.p());
        }
        if object.is_typed_array() {
            let array = object.as_typed_array();
            rt::object!(
                String16,
                t = description_for_collection(isolate, Local::<Object>::from_local_typed_array(array), array.length())
            );
            rt::scoped!(unique_ptr<ObjectMirror, default_delete<ObjectMirror>>, t_2 = make_unique_with_args_local(array, *SUBTYPE_ENUM_TYPEDARRAY.p(), t));
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(t_2.p());
        }
        if object.is_array_buffer() {
            let buffer = object.as_array_buffer();
            rt::object!(
                String16,
                t = description_for_collection(
                    isolate,
                    Local::<Object>::from_local_array_buffer(buffer),
                    buffer.byte_length()
                )
            );
            rt::scoped!(unique_ptr<ObjectMirror, default_delete<ObjectMirror>>, t_2 = make_unique_with_args_local(buffer, *SUBTYPE_ENUM_ARRAYBUFFER.p(), t));
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(t_2.p());
        }
        if object.is_shared_array_buffer() {
            let buffer = object.as_shared_array_buffer();
            rt::object!(
                String16,
                t = description_for_collection(
                    isolate,
                    Local::<Object>::from_local_shared_array_buffer(buffer),
                    buffer.byte_length()
                )
            );
            rt::scoped!(unique_ptr<ObjectMirror, default_delete<ObjectMirror>>, t_2 = make_unique_with_args_local(buffer, *SUBTYPE_ENUM_ARRAYBUFFER.p(), t));
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(t_2.p());
        }
        if object.is_data_view() {
            let view = object.as_data_view();
            rt::object!(
                String16,
                t = description_for_collection(
                    isolate,
                    Local::<Object>::from_local_data_view(view),
                    view.byte_length()
                )
            );
            rt::scoped!(unique_ptr<ObjectMirror, default_delete<ObjectMirror>>, t_2 = make_unique_with_args_local(view, *SUBTYPE_ENUM_DATAVIEW.p(), t));
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(t_2.p());
        }
        if object.is_wasm_memory_object() {
            let memory = object.as_wasm_memory_object();
            rt::object!(
                String16,
                t = description_for_collection(
                    isolate,
                    Local::<Object>::from_local_wasm_memory_object(memory),
                    memory.get_buffer().byte_length() / WASM_PAGE_SIZE
                )
            );
            rt::scoped!(unique_ptr<ObjectMirror, default_delete<ObjectMirror>>, t_2 = make_unique_with_args_local(memory, *SUBTYPE_ENUM_WEBASSEMBLYMEMORY.p(), t));
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(t_2.p());
        }
        if WasmValueObject::is_wasm_value_object(Local::from_local_object(object)) {
            let value_object = object.as_wasm_value_object();
            rt::object!(String16, t = description_for_wasm_value_object(context, value_object));
            rt::scoped!(unique_ptr<ObjectMirror, default_delete<ObjectMirror>>, t_2 = make_unique_with_args_local(value_object, *SUBTYPE_ENUM_WASMVALUE.p(), t));
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(t_2.p());
        }
        if !value.is_object() {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        let internal_type = v8_internal_value_type_from(context, Local::from_local_object(object));
        if matches!(internal_type, V8InternalValueType::ScopeList) {
            let array = value.as_array_();
            let a = Ptr::new(rt::literal(b"internal#scopeList\0"));
            rt::object!(String16, t = description_for_scope_list(array));
            rt::scoped!(unique_ptr<ObjectMirror, default_delete<ObjectMirror>>, t_2 = make_unique_with_args_array(array, a, t));
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(t_2.p());
        }
        if matches!(internal_type, V8InternalValueType::PrivateMethodList) {
            let array = object.as_array_();
            let a = Ptr::new(rt::literal(b"internal#privateMethodList\0"));
            rt::object!(String16, t = description_for_private_method_list(array));
            rt::scoped!(unique_ptr<ObjectMirror, default_delete<ObjectMirror>>, t_2 = make_unique_with_args_array(array, a, t));
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(t_2.p());
        }
        if matches!(internal_type, V8InternalValueType::Entry) {
            rt::object!(String16, description = description_for_entry(context, object));
            if isolate.is_execution_terminating() {
                return unique_ptr::from_ptrrtcvoid(Ptr::null());
            }
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_with_args_object_i8::<15>(
                    object,
                    Ptr::new(rt::literal(b"internal#entry\0")),
                    description,
                ))
                .0,
            ));
        }
        if matches!(internal_type, V8InternalValueType::Scope) {
            rt::object!(String16, description = description_for_scope(context, object));
            if isolate.is_execution_terminating() {
                return unique_ptr::from_ptrrtcvoid(Ptr::null());
            }
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_with_args_object_i8::<15>(
                    object,
                    Ptr::new(rt::literal(b"internal#scope\0")),
                    description,
                ))
                .0,
            ));
        }
        if matches!(internal_type, V8InternalValueType::PrivateMethod) {
            rt::object!(String16, description = description_for_private_method(context, object));
            if isolate.is_execution_terminating() {
                return unique_ptr::from_ptrrtcvoid(Ptr::null());
            }
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_with_args_object_i8::<23>(
                    object,
                    Ptr::new(rt::literal(b"internal#privateMethod\0")),
                    description,
                ))
                .0,
            ));
        }
        let mut length: usize = 0;
        if is_array_like(context, object, length.p()) {
            rt::object!(String16, t = description_for_collection(isolate, object, length));
            rt::scoped!(unique_ptr<ObjectMirror, default_delete<ObjectMirror>>, t_2 = make_unique_with_args_object_str(object, *SUBTYPE_ENUM_ARRAY.p(), t));
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(t_2.p());
        }
        if isolate.is_execution_terminating() {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        rt::object!(String16, t = description_for_object(isolate, object));
        rt::scoped!(unique_ptr<ObjectMirror, default_delete<ObjectMirror>>, t_2 = make_unique::<_, unique_ptr<ObjectMirror, default_delete<ObjectMirror>>>(ObjectMirror::new(object, t)));
        unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(t_2.p())
    }
}
