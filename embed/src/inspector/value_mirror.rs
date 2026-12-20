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
    name_limit: *mut i32,
    index_limit: *mut i32,
    overflow: *mut bool,
    properties: *mut vector<PropertyMirror, allocator<PropertyMirror>>,
) -> bool {
    rt::scoped!(vector<String16, allocator<String16>>, blocklist = vector::<String16, allocator<String16>>::new());
    let mut length: usize = 0;
    if is_array_like(context, object, &raw mut length)
        || Value::is_string_object(Local::<Object>::arrow(&raw const object) as *const Value)
    {
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"length".as_ptr());
            vector::<String16, allocator<String16>>::push_back_move_6(&raw mut blocklist, t.live());
        }
    } else if WasmValueObject::is_wasm_value_object(Local::<Value>::from_local_object(object)) {
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"type".as_ptr());
            vector::<String16, allocator<String16>>::push_back_move_6(&raw mut blocklist, t.live());
        }
    } else {
        let object_2 = client_for(context);
        rt::scoped!(unique_ptr<StringBuffer, default_delete<StringBuffer>>, client_subtype = rt::same_bytes(((**(object_2 as *const *const V8InspectorClientVtable)).value_subtype)(object_2, rt::same_bytes(Local::<Value>::from_local_object(object)))));
        if {
            let mut t = rt::room!(StringView);
            rt::temp!(t_2, String16);
            rt::temp!(t_3, String16);
            client_subtype.to_bool()
                && String16::eq(
                    {
                        to_string16(t_2.p(), {
                            let object_3 = client_subtype.arrow() as *const StringBuffer;
                            t = ((**(object_3 as *const *const StringBufferVtable)).string)(object_3);
                            &raw const t
                        });
                        t_2.live()
                    },
                    {
                        String16::construct_from_str(t_3.p(), c"array".as_ptr());
                        t_3.live()
                    },
                )
        } {
            {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), c"length".as_ptr());
                vector::<String16, allocator<String16>>::push_back_move_6(&raw mut blocklist, t.live());
            }
        }
    }
    if Value::is_array_buffer(Local::<Object>::arrow(&raw const object) as *const Value)
        || Value::is_shared_array_buffer(Local::<Object>::arrow(&raw const object) as *const Value)
    {
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"[[Int8Array]]".as_ptr());
            vector::<String16, allocator<String16>>::push_back_move_6(&raw mut blocklist, t.live());
        }
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"[[Uint8Array]]".as_ptr());
            vector::<String16, allocator<String16>>::push_back_move_6(&raw mut blocklist, t.live());
        }
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"[[Int16Array]]".as_ptr());
            vector::<String16, allocator<String16>>::push_back_move_6(&raw mut blocklist, t.live());
        }
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"[[Int32Array]]".as_ptr());
            vector::<String16, allocator<String16>>::push_back_move_6(&raw mut blocklist, t.live());
        }
    }
    {
        rt::temp!(t, String16);
        String16::construct_from_str(t.p(), c"constructor".as_ptr());
        vector::<String16, allocator<String16>>::push_back_move_6(&raw mut blocklist, t.live());
    }
    let skip_index: i32 = if Value::is_string_object(Local::<Object>::arrow(&raw const object) as *const Value) {
        String::length(Local::<String>::arrow(&StringObject::value_of(Local::<StringObject>::arrow(
            &object.as_string_object(),
        ))))
        .wrapping_add(1)
    } else {
        -1
    };
    rt::scoped!(
        PreviewPropertyAccumulator,
        accumulator = PreviewPropertyAccumulator::new(
            Isolate::get_current(),
            &raw const blocklist,
            skip_index,
            name_limit,
            index_limit,
            overflow,
            properties
        )
    );
    ValueMirror::get_properties(
        context,
        object,
        false,
        false,
        false,
        &raw mut accumulator as *mut ValueMirrorPropertyAccumulator,
    )
}

pub unsafe extern "C" fn native_getter_callback_c(p0: *const FunctionCallbackInfo<Value>) { native_getter_callback(p0) }

pub unsafe fn create_native_getter(
    context: Local<Context>,
    object: Local<Value>,
    name: Local<Name>,
) -> unique_ptr<ValueMirror, default_delete<ValueMirror>> {
    let isolate = Isolate::get_current();
    rt::object!(try_catch = TryCatch::construct(isolate));
    let data = Array::make(isolate, 2);
    if create_data_property_array(context, data, 0, Local::<Value>::from_local_name(name)).is_nothing() {
        return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    if create_data_property_array(context, data, 1, object).is_nothing() {
        return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    let mut function = Local::<Function>::new();
    if !MaybeLocal::<Function>::to_local(
        &Function::make(
            context,
            Some(native_getter_callback_c),
            Local::<Data>::from_local_array(data),
            0,
            ConstructorBehavior::Throw,
            SideEffectType::HasSideEffect,
        ),
        &raw mut function,
    ) {
        return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    ValueMirror::create(context, Local::<Value>::from_local_function(function))
}

pub unsafe extern "C" fn native_setter_callback_c(p0: *const FunctionCallbackInfo<Value>) { native_setter_callback(p0) }

pub unsafe fn create_native_setter(
    context: Local<Context>,
    object: Local<Value>,
    name: Local<Name>,
) -> unique_ptr<ValueMirror, default_delete<ValueMirror>> {
    let isolate = Isolate::get_current();
    rt::object!(try_catch = TryCatch::construct(isolate));
    let data = Array::make(isolate, 2);
    if create_data_property_array(context, data, 0, Local::<Value>::from_local_name(name)).is_nothing() {
        return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    if create_data_property_array(context, data, 1, object).is_nothing() {
        return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    let mut function = Local::<Function>::new();
    if !MaybeLocal::<Function>::to_local(
        &Function::make(
            context,
            Some(native_setter_callback_c),
            Local::<Data>::from_local_array(data),
            1,
            ConstructorBehavior::Throw,
            SideEffectType::HasSideEffect,
        ),
        &raw mut function,
    ) {
        return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    ValueMirror::create(context, Local::<Value>::from_local_function(function))
}

pub unsafe fn client_mirror(
    context: Local<Context>,
    value: Local<Object>,
    subtype: *const String16,
) -> unique_ptr<ValueMirror, default_delete<ValueMirror>> {
    let object = client_for(context);
    rt::scoped!(unique_ptr<StringBuffer, default_delete<StringBuffer>>, description_for_value_subtype = rt::same_bytes(((**(object as *const *const V8InspectorClientVtable)).description_for_value_subtype)(object, rt::same_bytes(context), rt::same_bytes(Local::<Value>::from_local_object(value)))));
    if description_for_value_subtype.to_bool() {
        return {
            let mut t = rt::room!(StringView);
            rt::temp!(t_2, String16);
            rt::temp!(t_3, unique_ptr<ObjectMirror, default_delete<ObjectMirror>>);
            to_string16(t_2.p(), {
                let object_2 = description_for_value_subtype.arrow() as *const StringBuffer;
                t = ((**(object_2 as *const *const StringBufferVtable)).string)(object_2);
                &raw const t
            });
            let p = t_2.live();
            *t_3.p() = make_unique::<ObjectMirror, unique_ptr<ObjectMirror, default_delete<ObjectMirror>>>(
                ObjectMirror::with_description(value, subtype, p),
            );
            unique_ptr::<ValueMirror, default_delete<ValueMirror>>::from_unique_ptr::<
                unique_ptr<ObjectMirror, default_delete<ObjectMirror>>,
                ObjectMirror,
            >(t_3.live())
        };
    }
    if {
        rt::temp!(t, String16);
        String16::construct_from_str(t.p(), c"error".as_ptr());
        String16::eq(subtype, t.live())
    } {
        rt::object!(String16, description = description_for_error(context, value));
        let isolate = Isolate::get_current();
        if Isolate::is_execution_terminating(isolate) {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        return unique_ptr::<ValueMirror, default_delete<ValueMirror>>::from_unique_ptr::<
            unique_ptr<ObjectMirror, default_delete<ObjectMirror>>,
            ObjectMirror,
        >(
            &mut rt::scoped(make_unique_with_args_object_str(value, *SUBTYPE_ENUM_ERROR.p(), description)).0
        );
    }
    if {
        rt::temp!(t, String16);
        String16::construct_from_str(t.p(), c"array".as_ptr());
        String16::eq(subtype, t.live()) && Value::is_object(Local::<Object>::arrow(&raw const value) as *const Value)
    } {
        let isolate = Isolate::get_current();
        rt::object!(try_catch = TryCatch::construct(isolate));
        let mut length_value = Local::<Value>::new();
        if {
            rt::temp!(t, String16);
            MaybeLocal::<Value>::to_local(
                &Object::get(
                    Local::<Object>::arrow(&raw const value),
                    context,
                    Local::<Value>::from_local(to_v8_string(isolate, {
                        String16::construct_from_str(t.p(), c"length".as_ptr());
                        t.live()
                    })),
                ),
                &raw mut length_value,
            )
        } {
            if Value::is_int32(Local::<Value>::arrow(&raw const length_value)) {
                return {
                    let mut t = rt::room!(Local<Int32>);
                    rt::temp!(t_2, String16);
                    rt::temp!(t_3, unique_ptr<ObjectMirror, default_delete<ObjectMirror>>);
                    description_for_collection(
                        t_2.p(),
                        isolate,
                        value,
                        Int32::value(Local::<Int32>::arrow({
                            t = length_value.as_int32();
                            &raw const t
                        })) as usize,
                    );
                    let a = t_2.live();
                    *t_3.p() = make_unique_with_args_object_str(value, *SUBTYPE_ENUM_ARRAY.p(), a);
                    unique_ptr::<ValueMirror, default_delete<ValueMirror>>::from_unique_ptr::<
                        unique_ptr<ObjectMirror, default_delete<ObjectMirror>>,
                        ObjectMirror,
                    >(t_3.live())
                };
            }
        }
        if TryCatch::has_terminated(try_catch) || Isolate::is_execution_terminating(isolate) {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
    }
    {
        rt::temp!(t, String16);
        rt::temp!(t_2, unique_ptr<ObjectMirror, default_delete<ObjectMirror>>);
        description_for_object(t.p(), Isolate::get_current(), value);
        let p = t.live();
        *t_2.p() = make_unique::<ObjectMirror, unique_ptr<ObjectMirror, default_delete<ObjectMirror>>>(
            ObjectMirror::new(value, p),
        );
        unique_ptr::<ValueMirror, default_delete<ValueMirror>>::from_unique_ptr::<
            unique_ptr<ObjectMirror, default_delete<ObjectMirror>>,
            ObjectMirror,
        >(t_2.live())
    }
}

impl ValueMirror {
    pub unsafe fn create(context: Local<Context>, value: Local<Value>) -> unique_ptr<Self, default_delete<Self>> {
        let isolate = Isolate::get_current();
        if Value::is_null(Local::<Value>::arrow(&raw const value)) {
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr::<
                unique_ptr<PrimitiveValueMirror, default_delete<PrimitiveValueMirror>>,
                PrimitiveValueMirror,
            >(
                &mut rt::scoped(make_unique_primitive_value_mirror(
                    isolate,
                    value.as_primitive(),
                    *REMOTE_OBJECT_TYPE_ENUM_OBJECT.p(),
                ))
                .0,
            );
        }
        if Value::is_boolean(Local::<Value>::arrow(&raw const value)) {
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr::<
                unique_ptr<PrimitiveValueMirror, default_delete<PrimitiveValueMirror>>,
                PrimitiveValueMirror,
            >(
                &mut rt::scoped(make_unique_primitive_value_mirror(
                    isolate,
                    value.as_primitive(),
                    *REMOTE_OBJECT_TYPE_ENUM_BOOLEAN.p(),
                ))
                .0,
            );
        }
        if Value::is_number(Local::<Value>::arrow(&raw const value)) {
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr_number_mirror(
                &mut rt::scoped(make_unique::<NumberMirror, unique_ptr<NumberMirror, default_delete<NumberMirror>>>(
                    NumberMirror::new(isolate, value.as_number()),
                ))
                .0,
            );
        }
        if Value::is_string(Local::<Value>::arrow(&raw const value)) {
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr::<
                unique_ptr<PrimitiveValueMirror, default_delete<PrimitiveValueMirror>>,
                PrimitiveValueMirror,
            >(
                &mut rt::scoped(make_unique_primitive_value_mirror(
                    isolate,
                    value.as_primitive(),
                    *REMOTE_OBJECT_TYPE_ENUM_STRING.p(),
                ))
                .0,
            );
        }
        if Value::is_bigint(Local::<Value>::arrow(&raw const value)) {
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr_bigint_mirror(
                &mut rt::scoped(make_unique::<BigIntMirror, unique_ptr<BigIntMirror, default_delete<BigIntMirror>>>(
                    BigIntMirror::new(isolate, value.as_bigint()),
                ))
                .0,
            );
        }
        if Value::is_symbol(Local::<Value>::arrow(&raw const value)) {
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr_symbol_mirror(
                &mut rt::scoped(make_unique::<SymbolMirror, unique_ptr<SymbolMirror, default_delete<SymbolMirror>>>(
                    SymbolMirror::new(isolate, value.as_symbol()),
                ))
                .0,
            );
        }
        if Value::is_undefined(Local::<Value>::arrow(&raw const value)) {
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr::<
                unique_ptr<PrimitiveValueMirror, default_delete<PrimitiveValueMirror>>,
                PrimitiveValueMirror,
            >(
                &mut rt::scoped(make_unique_primitive_value_mirror(
                    isolate,
                    value.as_primitive(),
                    *REMOTE_OBJECT_TYPE_ENUM_UNDEFINED.p(),
                ))
                .0,
            );
        }
        if !Value::is_object(Local::<Value>::arrow(&raw const value)) {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let object = value.as_();
        let object_2 = client_for(context);
        rt::scoped!(unique_ptr<StringBuffer, default_delete<StringBuffer>>, client_subtype = rt::same_bytes(((**(object_2 as *const *const V8InspectorClientVtable)).value_subtype)(object_2, rt::same_bytes(Local::<Value>::from_local_object(object)))));
        if client_subtype.to_bool() {
            rt::local!(subtype, String16);
            let object_3 = client_subtype.arrow() as *const StringBuffer;
            to_string16(subtype, &((**(object_3 as *const *const StringBufferVtable)).string)(object_3));
            let _subtype = rt::guard(subtype);
            return client_mirror(context, object, subtype);
        }
        if Value::is_deferred_module_namespace_object(Local::<Object>::arrow(&raw const object) as *const Value) {
            return {
                rt::temp!(t, String16);
                rt::temp!(t_2, unique_ptr<ObjectMirror, default_delete<ObjectMirror>>);
                description_for_object(t.p(), isolate, object);
                let a = t.live();
                *t_2.p() = make_unique_with_args_object_str(object, *SUBTYPE_ENUM_DEFERREDMODULE.p(), a);
                unique_ptr::<Self, default_delete<Self>>::from_unique_ptr::<
                    unique_ptr<ObjectMirror, default_delete<ObjectMirror>>,
                    ObjectMirror,
                >(t_2.live())
            };
        }
        if Value::is_regexp(Local::<Object>::arrow(&raw const object) as *const Value) {
            let regexp = object.as_regexp();
            return {
                rt::temp!(t, String16);
                rt::temp!(t_2, unique_ptr<ObjectMirror, default_delete<ObjectMirror>>);
                description_for_regexp(t.p(), isolate, regexp);
                let a = t.live();
                *t_2.p() = make_unique_with_args_local::<RegExp>(regexp, *SUBTYPE_ENUM_REGEXP.p(), a);
                unique_ptr::<Self, default_delete<Self>>::from_unique_ptr::<
                    unique_ptr<ObjectMirror, default_delete<ObjectMirror>>,
                    ObjectMirror,
                >(t_2.live())
            };
        }
        if Value::is_proxy(Local::<Object>::arrow(&raw const object) as *const Value) {
            let proxy = object.as_proxy();
            return {
                rt::temp!(t, String16);
                rt::temp!(t_2, unique_ptr<ObjectMirror, default_delete<ObjectMirror>>);
                description_for_proxy(t.p(), isolate, proxy);
                let a = t.live();
                *t_2.p() = make_unique_with_args_local::<Proxy>(proxy, *SUBTYPE_ENUM_PROXY.p(), a);
                unique_ptr::<Self, default_delete<Self>>::from_unique_ptr::<
                    unique_ptr<ObjectMirror, default_delete<ObjectMirror>>,
                    ObjectMirror,
                >(t_2.live())
            };
        }
        if Value::is_function(Local::<Object>::arrow(&raw const object) as *const Value) {
            let function = object.as_function();
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr_function_mirror(
                &mut rt::scoped(make_unique::<
                    FunctionMirror,
                    unique_ptr<FunctionMirror, default_delete<FunctionMirror>>,
                >(FunctionMirror::new(function)))
                .0,
            );
        }
        if Value::is_date(Local::<Object>::arrow(&raw const object) as *const Value) {
            let date = object.as_date();
            return {
                rt::temp!(t, String16);
                rt::temp!(t_2, unique_ptr<ObjectMirror, default_delete<ObjectMirror>>);
                description_for_date(t.p(), context, date);
                let a = t.live();
                *t_2.p() = make_unique_with_args_local::<Date>(date, *SUBTYPE_ENUM_DATE.p(), a);
                unique_ptr::<Self, default_delete<Self>>::from_unique_ptr::<
                    unique_ptr<ObjectMirror, default_delete<ObjectMirror>>,
                    ObjectMirror,
                >(t_2.live())
            };
        }
        if Value::is_promise(Local::<Object>::arrow(&raw const object) as *const Value) {
            let promise = object.as_promise();
            return {
                rt::temp!(t, String16);
                rt::temp!(t_2, unique_ptr<ObjectMirror, default_delete<ObjectMirror>>);
                description_for_object(t.p(), isolate, Local::<Object>::from_local_promise(promise));
                let a = t.live();
                *t_2.p() = make_unique_with_args_local::<Promise>(promise, *SUBTYPE_ENUM_PROMISE.p(), a);
                unique_ptr::<Self, default_delete<Self>>::from_unique_ptr::<
                    unique_ptr<ObjectMirror, default_delete<ObjectMirror>>,
                    ObjectMirror,
                >(t_2.live())
            };
        }
        if Value::is_native_error(Local::<Object>::arrow(&raw const object) as *const Value) {
            rt::object!(String16, description = description_for_error(context, object));
            if Isolate::is_execution_terminating(isolate) {
                return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr::<
                unique_ptr<ObjectMirror, default_delete<ObjectMirror>>,
                ObjectMirror,
            >(
                &mut rt::scoped(make_unique_with_args_object_str(object, *SUBTYPE_ENUM_ERROR.p(), description)).0
            );
        }
        if Value::is_map(Local::<Object>::arrow(&raw const object) as *const Value) {
            let map = object.as_map();
            return {
                rt::temp!(t, String16);
                rt::temp!(t_2, unique_ptr<ObjectMirror, default_delete<ObjectMirror>>);
                description_for_collection(
                    t.p(),
                    isolate,
                    Local::<Object>::from_local_map(map),
                    Map::size(Local::<Map>::arrow(&raw const map)),
                );
                let a = t.live();
                *t_2.p() = make_unique_with_args_local::<Map>(map, *SUBTYPE_ENUM_MAP.p(), a);
                unique_ptr::<Self, default_delete<Self>>::from_unique_ptr::<
                    unique_ptr<ObjectMirror, default_delete<ObjectMirror>>,
                    ObjectMirror,
                >(t_2.live())
            };
        }
        if Value::is_set(Local::<Object>::arrow(&raw const object) as *const Value) {
            let set = object.as_set();
            return {
                rt::temp!(t, String16);
                rt::temp!(t_2, unique_ptr<ObjectMirror, default_delete<ObjectMirror>>);
                description_for_collection(
                    t.p(),
                    isolate,
                    Local::<Object>::from_local_set(set),
                    Set::size(Local::<Set>::arrow(&raw const set)),
                );
                let a = t.live();
                *t_2.p() = make_unique_with_args_local::<Set>(set, *SUBTYPE_ENUM_SET.p(), a);
                unique_ptr::<Self, default_delete<Self>>::from_unique_ptr::<
                    unique_ptr<ObjectMirror, default_delete<ObjectMirror>>,
                    ObjectMirror,
                >(t_2.live())
            };
        }
        if Value::is_weak_map(Local::<Object>::arrow(&raw const object) as *const Value) {
            return {
                rt::temp!(t, String16);
                rt::temp!(t_2, unique_ptr<ObjectMirror, default_delete<ObjectMirror>>);
                description_for_object(t.p(), isolate, object);
                let a = t.live();
                *t_2.p() = make_unique_with_args_object_str(object, *SUBTYPE_ENUM_WEAKMAP.p(), a);
                unique_ptr::<Self, default_delete<Self>>::from_unique_ptr::<
                    unique_ptr<ObjectMirror, default_delete<ObjectMirror>>,
                    ObjectMirror,
                >(t_2.live())
            };
        }
        if Value::is_weak_set(Local::<Object>::arrow(&raw const object) as *const Value) {
            return {
                rt::temp!(t, String16);
                rt::temp!(t_2, unique_ptr<ObjectMirror, default_delete<ObjectMirror>>);
                description_for_object(t.p(), isolate, object);
                let a = t.live();
                *t_2.p() = make_unique_with_args_object_str(object, *SUBTYPE_ENUM_WEAKSET.p(), a);
                unique_ptr::<Self, default_delete<Self>>::from_unique_ptr::<
                    unique_ptr<ObjectMirror, default_delete<ObjectMirror>>,
                    ObjectMirror,
                >(t_2.live())
            };
        }
        if Value::is_map_iterator(Local::<Object>::arrow(&raw const object) as *const Value)
            || Value::is_set_iterator(Local::<Object>::arrow(&raw const object) as *const Value)
        {
            return {
                rt::temp!(t, String16);
                rt::temp!(t_2, unique_ptr<ObjectMirror, default_delete<ObjectMirror>>);
                description_for_object(t.p(), isolate, object);
                let a = t.live();
                *t_2.p() = make_unique_with_args_object_str(object, *SUBTYPE_ENUM_ITERATOR.p(), a);
                unique_ptr::<Self, default_delete<Self>>::from_unique_ptr::<
                    unique_ptr<ObjectMirror, default_delete<ObjectMirror>>,
                    ObjectMirror,
                >(t_2.live())
            };
        }
        if Value::is_generator_object(Local::<Object>::arrow(&raw const object) as *const Value) {
            return {
                rt::temp!(t, String16);
                rt::temp!(t_2, unique_ptr<ObjectMirror, default_delete<ObjectMirror>>);
                description_for_object(t.p(), isolate, object);
                let a = t.live();
                *t_2.p() = make_unique_with_args_object_str(object, *SUBTYPE_ENUM_GENERATOR.p(), a);
                unique_ptr::<Self, default_delete<Self>>::from_unique_ptr::<
                    unique_ptr<ObjectMirror, default_delete<ObjectMirror>>,
                    ObjectMirror,
                >(t_2.live())
            };
        }
        if Value::is_typed_array(Local::<Object>::arrow(&raw const object) as *const Value) {
            let array = object.as_typed_array();
            return {
                rt::temp!(t, String16);
                rt::temp!(t_2, unique_ptr<ObjectMirror, default_delete<ObjectMirror>>);
                description_for_collection(
                    t.p(),
                    isolate,
                    Local::<Object>::from_local_typed_array(array),
                    TypedArray::length(Local::<TypedArray>::arrow(&raw const array)),
                );
                let a = t.live();
                *t_2.p() = make_unique_with_args_local::<TypedArray>(array, *SUBTYPE_ENUM_TYPEDARRAY.p(), a);
                unique_ptr::<Self, default_delete<Self>>::from_unique_ptr::<
                    unique_ptr<ObjectMirror, default_delete<ObjectMirror>>,
                    ObjectMirror,
                >(t_2.live())
            };
        }
        if Value::is_array_buffer(Local::<Object>::arrow(&raw const object) as *const Value) {
            let buffer = object.as_array_buffer();
            return {
                rt::temp!(t, String16);
                rt::temp!(t_2, unique_ptr<ObjectMirror, default_delete<ObjectMirror>>);
                description_for_collection(
                    t.p(),
                    isolate,
                    Local::<Object>::from_local_array_buffer(buffer),
                    ArrayBufferBase::byte_length(
                        Local::<ArrayBuffer>::arrow(&raw const buffer) as *const ArrayBufferBase
                    ),
                );
                let a = t.live();
                *t_2.p() = make_unique_with_args_local::<ArrayBuffer>(buffer, *SUBTYPE_ENUM_ARRAYBUFFER.p(), a);
                unique_ptr::<Self, default_delete<Self>>::from_unique_ptr::<
                    unique_ptr<ObjectMirror, default_delete<ObjectMirror>>,
                    ObjectMirror,
                >(t_2.live())
            };
        }
        if Value::is_shared_array_buffer(Local::<Object>::arrow(&raw const object) as *const Value) {
            let buffer = object.as_shared_array_buffer();
            return {
                rt::temp!(t, String16);
                rt::temp!(t_2, unique_ptr<ObjectMirror, default_delete<ObjectMirror>>);
                description_for_collection(
                    t.p(),
                    isolate,
                    Local::<Object>::from_local_shared_array_buffer(buffer),
                    ArrayBufferBase::byte_length(
                        Local::<SharedArrayBuffer>::arrow(&raw const buffer) as *const ArrayBufferBase
                    ),
                );
                let a = t.live();
                *t_2.p() = make_unique_with_args_local::<SharedArrayBuffer>(buffer, *SUBTYPE_ENUM_ARRAYBUFFER.p(), a);
                unique_ptr::<Self, default_delete<Self>>::from_unique_ptr::<
                    unique_ptr<ObjectMirror, default_delete<ObjectMirror>>,
                    ObjectMirror,
                >(t_2.live())
            };
        }
        if Value::is_data_view(Local::<Object>::arrow(&raw const object) as *const Value) {
            let view = object.as_data_view();
            return {
                rt::temp!(t, String16);
                rt::temp!(t_2, unique_ptr<ObjectMirror, default_delete<ObjectMirror>>);
                description_for_collection(
                    t.p(),
                    isolate,
                    Local::<Object>::from_local_data_view(view),
                    ArrayBufferView::byte_length(Local::<DataView>::arrow(&raw const view) as *mut ArrayBufferView),
                );
                let a = t.live();
                *t_2.p() = make_unique_with_args_local::<DataView>(view, *SUBTYPE_ENUM_DATAVIEW.p(), a);
                unique_ptr::<Self, default_delete<Self>>::from_unique_ptr::<
                    unique_ptr<ObjectMirror, default_delete<ObjectMirror>>,
                    ObjectMirror,
                >(t_2.live())
            };
        }
        if Value::is_wasm_memory_object(Local::<Object>::arrow(&raw const object) as *const Value) {
            let memory = object.as_wasm_memory_object();
            return {
                let mut t = rt::room!(Local<ArrayBufferBase>);
                rt::temp!(t_2, String16);
                rt::temp!(t_3, unique_ptr<ObjectMirror, default_delete<ObjectMirror>>);
                description_for_collection(
                    t_2.p(),
                    isolate,
                    Local::<Object>::from_local_wasm_memory_object(memory),
                    ArrayBufferBase::byte_length(Local::<ArrayBufferBase>::arrow({
                        t = WasmMemoryObject::get_buffer(Local::<WasmMemoryObject>::arrow(&raw const memory));
                        &raw const t
                    })) / WASM_PAGE_SIZE,
                );
                let a = t_2.live();
                *t_3.p() =
                    make_unique_with_args_local::<WasmMemoryObject>(memory, *SUBTYPE_ENUM_WEBASSEMBLYMEMORY.p(), a);
                unique_ptr::<Self, default_delete<Self>>::from_unique_ptr::<
                    unique_ptr<ObjectMirror, default_delete<ObjectMirror>>,
                    ObjectMirror,
                >(t_3.live())
            };
        }
        if WasmValueObject::is_wasm_value_object(Local::<Value>::from_local_object(object)) {
            let value_object = object.as_wasm_value_object();
            return {
                rt::temp!(t, String16);
                rt::temp!(t_2, unique_ptr<ObjectMirror, default_delete<ObjectMirror>>);
                description_for_wasm_value_object(t.p(), context, value_object);
                let a = t.live();
                *t_2.p() = make_unique_with_args_local::<WasmValueObject>(value_object, *SUBTYPE_ENUM_WASMVALUE.p(), a);
                unique_ptr::<Self, default_delete<Self>>::from_unique_ptr::<
                    unique_ptr<ObjectMirror, default_delete<ObjectMirror>>,
                    ObjectMirror,
                >(t_2.live())
            };
        }
        if !Value::is_object(Local::<Value>::arrow(&raw const value)) {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let internal_type = v8_internal_value_type_from(context, Local::<Value>::from_local_object(object));
        if matches!(internal_type, V8InternalValueType::ScopeList) {
            let array = value.as_array();
            return {
                rt::temp!(t, String16);
                rt::temp!(t_2, unique_ptr<ObjectMirror, default_delete<ObjectMirror>>);
                let a = rt::literal(b"internal#scopeList\0");
                description_for_scope_list(t.p(), array);
                let a_2 = t.live();
                *t_2.p() = make_unique_with_args_array::<19>(array, a, a_2);
                unique_ptr::<Self, default_delete<Self>>::from_unique_ptr::<
                    unique_ptr<ObjectMirror, default_delete<ObjectMirror>>,
                    ObjectMirror,
                >(t_2.live())
            };
        }
        if matches!(internal_type, V8InternalValueType::PrivateMethodList) {
            let array = object.as_array();
            return {
                rt::temp!(t, String16);
                rt::temp!(t_2, unique_ptr<ObjectMirror, default_delete<ObjectMirror>>);
                let a = rt::literal(b"internal#privateMethodList\0");
                description_for_private_method_list(t.p(), array);
                let a_2 = t.live();
                *t_2.p() = make_unique_with_args_array::<27>(array, a, a_2);
                unique_ptr::<Self, default_delete<Self>>::from_unique_ptr::<
                    unique_ptr<ObjectMirror, default_delete<ObjectMirror>>,
                    ObjectMirror,
                >(t_2.live())
            };
        }
        if matches!(internal_type, V8InternalValueType::Entry) {
            rt::object!(String16, description = description_for_entry(context, object));
            if Isolate::is_execution_terminating(isolate) {
                return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr::<
                unique_ptr<ObjectMirror, default_delete<ObjectMirror>>,
                ObjectMirror,
            >(
                &mut rt::scoped(make_unique_with_args_object_i8::<15>(
                    object,
                    rt::literal(b"internal#entry\0"),
                    description,
                ))
                .0,
            );
        }
        if matches!(internal_type, V8InternalValueType::Scope) {
            rt::object!(String16, description = description_for_scope(context, object));
            if Isolate::is_execution_terminating(isolate) {
                return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr::<
                unique_ptr<ObjectMirror, default_delete<ObjectMirror>>,
                ObjectMirror,
            >(
                &mut rt::scoped(make_unique_with_args_object_i8::<15>(
                    object,
                    rt::literal(b"internal#scope\0"),
                    description,
                ))
                .0,
            );
        }
        if matches!(internal_type, V8InternalValueType::PrivateMethod) {
            rt::object!(String16, description = description_for_private_method(context, object));
            if Isolate::is_execution_terminating(isolate) {
                return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr::<
                unique_ptr<ObjectMirror, default_delete<ObjectMirror>>,
                ObjectMirror,
            >(
                &mut rt::scoped(make_unique_with_args_object_i8::<23>(
                    object,
                    rt::literal(b"internal#privateMethod\0"),
                    description,
                ))
                .0,
            );
        }
        let mut length: usize = 0;
        if is_array_like(context, object, &raw mut length) {
            return {
                rt::temp!(t, String16);
                rt::temp!(t_2, unique_ptr<ObjectMirror, default_delete<ObjectMirror>>);
                description_for_collection(t.p(), isolate, object, length);
                let a = t.live();
                *t_2.p() = make_unique_with_args_object_str(object, *SUBTYPE_ENUM_ARRAY.p(), a);
                unique_ptr::<Self, default_delete<Self>>::from_unique_ptr::<
                    unique_ptr<ObjectMirror, default_delete<ObjectMirror>>,
                    ObjectMirror,
                >(t_2.live())
            };
        }
        if Isolate::is_execution_terminating(isolate) {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        {
            rt::temp!(t, String16);
            rt::temp!(t_2, unique_ptr<ObjectMirror, default_delete<ObjectMirror>>);
            description_for_object(t.p(), isolate, object);
            let p = t.live();
            *t_2.p() = make_unique::<ObjectMirror, unique_ptr<ObjectMirror, default_delete<ObjectMirror>>>(
                ObjectMirror::new(object, p),
            );
            unique_ptr::<Self, default_delete<Self>>::from_unique_ptr::<
                unique_ptr<ObjectMirror, default_delete<ObjectMirror>>,
                ObjectMirror,
            >(t_2.live())
        }
    }
}
