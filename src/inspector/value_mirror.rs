// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/value-mirror.cc, src/inspector/value-mirror.h

use crate::gen_::src::inspector::protocol::Protocol;
use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, FundamentalValue, ListValue, StringValue};
use crate::gen_::src::inspector::protocol::Runtime::{
    EntryPreview, EntryPreviewBuilder, ObjectPreview, ObjectPreviewBuilder, PropertyPreview, PropertyPreviewBuilder,
    REMOTE_OBJECT_TYPE_ENUM_BIGINT, REMOTE_OBJECT_TYPE_ENUM_BOOLEAN, REMOTE_OBJECT_TYPE_ENUM_FUNCTION,
    REMOTE_OBJECT_TYPE_ENUM_NUMBER, REMOTE_OBJECT_TYPE_ENUM_OBJECT, REMOTE_OBJECT_TYPE_ENUM_STRING,
    REMOTE_OBJECT_TYPE_ENUM_SYMBOL, REMOTE_OBJECT_TYPE_ENUM_UNDEFINED, RemoteObject, RemoteObjectBuilder,
    SUBTYPE_ENUM_ARRAY, SUBTYPE_ENUM_ARRAYBUFFER, SUBTYPE_ENUM_DATAVIEW, SUBTYPE_ENUM_DATE,
    SUBTYPE_ENUM_DEFERREDMODULE, SUBTYPE_ENUM_ERROR, SUBTYPE_ENUM_GENERATOR, SUBTYPE_ENUM_ITERATOR, SUBTYPE_ENUM_MAP,
    SUBTYPE_ENUM_NULL, SUBTYPE_ENUM_PROMISE, SUBTYPE_ENUM_PROXY, SUBTYPE_ENUM_REGEXP, SUBTYPE_ENUM_SET,
    SUBTYPE_ENUM_TYPEDARRAY, SUBTYPE_ENUM_WASMVALUE, SUBTYPE_ENUM_WEAKMAP, SUBTYPE_ENUM_WEAKSET,
    SUBTYPE_ENUM_WEBASSEMBLYMEMORY, TYPE_ENUM_ACCESSOR, TYPE_ENUM_OBJECT,
};
use crate::include::v8_array_buffer::{ArrayBuffer, ArrayBufferBase, ArrayBufferView, DataView, SharedArrayBuffer};
use crate::include::v8_container::{Array, Map, Set};
use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_date::Date;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_inspector::{StringBuffer, StringView, V8InspectorClient};
use crate::include::v8_isolate::{DisallowJavascriptExecutionScope, Isolate, OnFailure};
use crate::include::v8_local_handle::{HandleScope, Local, LocalVector, MaybeLocal};
use crate::include::v8_maybe::{Destroy, Maybe, NewWithZone};
use crate::include::v8_microtask_queue::{MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_object::{DONT_DELETE, DONT_ENUM, Object, PropertyAttribute, READ_ONLY, SideEffectType};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{BigInt, Boolean, Int32, Name, Number, Primitive, String, Symbol, Uint32, true_};
use crate::include::v8_primitive_object::StringObject;
use crate::include::v8_promise::{Promise, PromiseState};
use crate::include::v8_proxy::Proxy;
use crate::include::v8_regexp::RegExp;
use crate::include::v8_script::UnboundScript;
use crate::include::v8_template::ConstructorBehavior;
use crate::include::v8_typed_array::TypedArray;
use crate::include::v8_value::Value;
use crate::include::v8_wasm::WasmMemoryObject;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::math::{isinf_f64, isnan_f64};
use crate::lib::memory::{
    Delete, allocator, default_delete, make_unique, make_unique_with_args_array, make_unique_with_args_local,
    make_unique_with_args_object_i8, make_unique_with_args_object_str, shared_ptr, unique_ptr,
};
use crate::lib::optional::{OptionalString16, __optional_destruct_base, __optional_storage_base};
use crate::lib::string::string;
use crate::lib::vector::{VectorEntryPreview, VectorPropertyPreview, vector};
use crate::src::base::logging::{check, unreachable};
use crate::src::base::macros::bit_cast;
use crate::src::copies::lib::algorithm::find_string16;
use crate::src::copies::lib::math::signbit_f64;
use crate::src::copies::lib::memory::make_unique_primitive_value_mirror;
use crate::src::debug::debug_interface::{
    AccessorPair, GeneratorObject, PropertyDescriptor, PropertyIterator, Script, SideEffectCheckScope, WasmValueObject,
    get_bigint_description, get_date_description, get_function_description, get_inspector, get_private_members,
    is_builtin_or_api_function, private_member_filter,
};
use crate::src::debug::debug_property_iterator::DebugPropertyIterator;
use crate::src::debug::interface_types::Location;
use crate::src::inspector::inspected_context::{InspectedContext, V8InternalValueType};
use crate::src::inspector::string_16::{String16, String16Builder, add};
use crate::src::inspector::string_util::{
    to_protocol_string, to_protocol_string_truncated, to_protocol_string_with_type_check, to_string16, to_v8_string,
};
use crate::src::inspector::v8_debugger::{V8Debugger, WrapMode, WrapOptions};
use crate::src::inspector::v8_deep_serializer::V8DeepSerializer;
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_serialization_duplicate_tracker::{ProtocolValueBudget, V8SerializationDuplicateTracker};
use crate::src::inspector::v8_value_utils::create_data_property_array;
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
#[cfg(not(feature = "libv8.so"))]
use crate::src::api::api::LINE_OFFSET_NOT_FOUND;
#[cfg(feature = "libv8.so")]
use crate::imports::LINE_OFFSET_NOT_FOUND;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrivatePropertyMirror {
    pub name: String16,
    pub value: unique_ptr<ValueMirror, default_delete<ValueMirror>>,
    pub getter: unique_ptr<ValueMirror, default_delete<ValueMirror>>,
    pub setter: unique_ptr<ValueMirror, default_delete<ValueMirror>>,
}

impl PrivatePropertyMirror {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            name: String16::new_move(&raw mut (*other).name),
            value: unique_ptr::<ValueMirror, default_delete<ValueMirror>>::new_move(&raw mut (*other).value),
            getter: unique_ptr::<ValueMirror, default_delete<ValueMirror>>::new_move(&raw mut (*other).getter),
            setter: unique_ptr::<ValueMirror, default_delete<ValueMirror>>::new_move(&raw mut (*other).setter),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<ValueMirror, default_delete<ValueMirror>>::destroy::<(), (), ()>(&raw mut (*this).setter);
        unique_ptr::<ValueMirror, default_delete<ValueMirror>>::destroy::<(), (), ()>(&raw mut (*this).getter);
        unique_ptr::<ValueMirror, default_delete<ValueMirror>>::destroy::<(), (), ()>(&raw mut (*this).value);
        String16::destroy(&raw mut (*this).name);
    }
}

rt::forward!(PrivatePropertyMirror as NewWithZone<*mut PrivatePropertyMirror, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(PrivatePropertyMirror as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl rt::Destroy for PrivatePropertyMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut PrivatePropertyMirror) { PrivatePropertyMirror::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalPropertyMirror {
    pub name: String16,
    pub value: unique_ptr<ValueMirror, default_delete<ValueMirror>>,
}

impl InternalPropertyMirror {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            name: String16::new_move(&raw mut (*other).name),
            value: unique_ptr::<ValueMirror, default_delete<ValueMirror>>::new_move(&raw mut (*other).value),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<ValueMirror, default_delete<ValueMirror>>::destroy::<(), (), ()>(&raw mut (*this).value);
        String16::destroy(&raw mut (*this).name);
    }
}

rt::forward!(InternalPropertyMirror as NewWithZone<*mut InternalPropertyMirror, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(InternalPropertyMirror as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl rt::Destroy for InternalPropertyMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut InternalPropertyMirror) { InternalPropertyMirror::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyMirror {
    pub name: String16,
    pub writable: bool,
    pub configurable: bool,
    pub enumerable: bool,
    pub is_own: bool,
    pub is_index: bool,
    pub is_synthetic: bool,
    pub value: unique_ptr<ValueMirror, default_delete<ValueMirror>>,
    pub getter: unique_ptr<ValueMirror, default_delete<ValueMirror>>,
    pub setter: unique_ptr<ValueMirror, default_delete<ValueMirror>>,
    pub symbol: unique_ptr<ValueMirror, default_delete<ValueMirror>>,
    pub exception: unique_ptr<ValueMirror, default_delete<ValueMirror>>,
}

impl PropertyMirror {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            name: String16::new_move(&raw mut (*other).name),
            writable: (*other).writable,
            configurable: (*other).configurable,
            enumerable: (*other).enumerable,
            is_own: (*other).is_own,
            is_index: (*other).is_index,
            is_synthetic: (*other).is_synthetic,
            value: unique_ptr::<ValueMirror, default_delete<ValueMirror>>::new_move(&raw mut (*other).value),
            getter: unique_ptr::<ValueMirror, default_delete<ValueMirror>>::new_move(&raw mut (*other).getter),
            setter: unique_ptr::<ValueMirror, default_delete<ValueMirror>>::new_move(&raw mut (*other).setter),
            symbol: unique_ptr::<ValueMirror, default_delete<ValueMirror>>::new_move(&raw mut (*other).symbol),
            exception: unique_ptr::<ValueMirror, default_delete<ValueMirror>>::new_move(&raw mut (*other).exception),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<ValueMirror, default_delete<ValueMirror>>::destroy::<(), (), ()>(&raw mut (*this).exception);
        unique_ptr::<ValueMirror, default_delete<ValueMirror>>::destroy::<(), (), ()>(&raw mut (*this).symbol);
        unique_ptr::<ValueMirror, default_delete<ValueMirror>>::destroy::<(), (), ()>(&raw mut (*this).setter);
        unique_ptr::<ValueMirror, default_delete<ValueMirror>>::destroy::<(), (), ()>(&raw mut (*this).getter);
        unique_ptr::<ValueMirror, default_delete<ValueMirror>>::destroy::<(), (), ()>(&raw mut (*this).value);
        String16::destroy(&raw mut (*this).name);
    }
}

rt::forward!(PropertyMirror as NewWithZone<*mut PropertyMirror, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(PropertyMirror as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl rt::Destroy for PropertyMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut PropertyMirror) { PropertyMirror::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMirror {
    pub vptr: *const rt::Table,
}

impl ValueMirror {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(VALUE_MIRROR_VTABLE) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMirrorPropertyAccumulator {
    pub vptr: *const rt::Table,
}

impl ValueMirrorPropertyAccumulator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline(always)]
    pub unsafe fn add(this: *mut Self, mirror: *mut PropertyMirror) -> bool {
        ((**(this as *const *const ValueMirrorPropertyAccumulatorVtable)).add)(this, mirror)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMirrorPropertyAccumulatorVtable {
    pub destroy: unsafe fn(*mut ValueMirrorPropertyAccumulator),
    pub delete: unsafe fn(*mut ValueMirrorPropertyAccumulator),
    pub add: unsafe fn(*mut ValueMirrorPropertyAccumulator, *mut PropertyMirror) -> bool,
}

impl ValueMirror {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ValueMirrorVtable)).delete)(this) }

    #[inline(always)]
    pub unsafe fn build_remote_object(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local<Context>,
        wrap_options: *const WrapOptions,
        result: *mut unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    ) {
        ((**(this as *const *const ValueMirrorVtable)).build_remote_object)(
            ret,
            this,
            rt::same_bytes(context),
            wrap_options,
            result,
        )
    }

    #[inline(always)]
    pub unsafe fn dyn_build_property_preview(
        this: *const Self,
        context: Local<Context>,
        name: *const String16,
        p3: *mut unique_ptr<PropertyPreview, default_delete<PropertyPreview>>,
    ) {
        ((**(this as *const *const ValueMirrorVtable)).build_property_preview)(this, rt::same_bytes(context), name, p3)
    }

    #[inline]
    pub unsafe fn build_property_preview(
        this: *const Self,
        context: Local<Context>,
        name: *const String16,
        p3: *mut unique_ptr<PropertyPreview, default_delete<PropertyPreview>>,
    ) {
    }

    #[inline(always)]
    pub unsafe fn dyn_build_object_preview(
        this: *const Self,
        context: Local<Context>,
        generate_preview_for_table: bool,
        name_limit: *mut i32,
        index_limit: *mut i32,
        p5: *mut unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    ) {
        ((**(this as *const *const ValueMirrorVtable)).build_object_preview)(
            this,
            rt::same_bytes(context),
            generate_preview_for_table,
            name_limit,
            index_limit,
            p5,
        )
    }

    #[inline]
    pub unsafe fn build_object_preview(
        this: *const Self,
        context: Local<Context>,
        generate_preview_for_table: bool,
        name_limit: *mut i32,
        index_limit: *mut i32,
        p5: *mut unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    ) {
    }

    #[inline(always)]
    pub unsafe fn dyn_build_entry_preview(
        this: *const Self,
        context: Local<Context>,
        name_limit: *mut i32,
        index_limit: *mut i32,
        p4: *mut unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    ) {
        ((**(this as *const *const ValueMirrorVtable)).build_entry_preview)(
            this,
            rt::same_bytes(context),
            name_limit,
            index_limit,
            p4,
        )
    }

    #[inline]
    pub unsafe fn build_entry_preview(
        this: *const Self,
        context: Local<Context>,
        name_limit: *mut i32,
        index_limit: *mut i32,
        p4: *mut unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    ) {
    }

    /// https://goo.gle/browser-automation-deepserialization
    #[inline(always)]
    pub unsafe fn build_deep_serialized_value(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local<Context>,
        max_depth: i32,
        additional_parameters: Local<Object>,
        duplicate_tracker: *mut V8SerializationDuplicateTracker,
        result: *mut unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
    ) {
        ((**(this as *const *const ValueMirrorVtable)).build_deep_serialized_value)(
            ret,
            this,
            rt::same_bytes(context),
            max_depth,
            rt::same_bytes(additional_parameters),
            duplicate_tracker,
            result,
        )
    }
}

impl ValueMirrorPropertyAccumulator {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(VALUE_MIRROR_PROPERTY_ACCUMULATOR_VTABLE) } }
}

pub static VALUE_MIRROR_PROPERTY_ACCUMULATOR_VTABLE: rt::Const<(rt::VTable<ValueMirrorPropertyAccumulatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ValueMirrorPropertyAccumulatorVtable {
            destroy: ValueMirrorPropertyAccumulator::destroy,
            delete: |p0| unsafe {
                ValueMirrorPropertyAccumulator::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            add: |p0, p1| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMirrorVtable {
    pub destroy: unsafe fn(*mut ValueMirror),
    pub delete: unsafe fn(*mut ValueMirror),
    pub build_remote_object: unsafe fn(
        *mut DispatchResponse,
        *const ValueMirror,
        usize,
        *const WrapOptions,
        *mut unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    ),
    pub build_property_preview: unsafe fn(
        *const ValueMirror,
        usize,
        *const String16,
        *mut unique_ptr<PropertyPreview, default_delete<PropertyPreview>>,
    ),
    pub build_object_preview: unsafe fn(
        *const ValueMirror,
        usize,
        bool,
        *mut i32,
        *mut i32,
        *mut unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    ),
    pub build_entry_preview: unsafe fn(
        *const ValueMirror,
        usize,
        *mut i32,
        *mut i32,
        *mut unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    ),
    pub v8_value: unsafe fn(*const ValueMirror, *mut Isolate) -> Local<Value>,
    pub build_deep_serialized_value: unsafe fn(
        *mut DispatchResponse,
        *const ValueMirror,
        usize,
        i32,
        usize,
        *mut V8SerializationDuplicateTracker,
        *mut unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
    ),
}

pub static VALUE_MIRROR_VTABLE: rt::Const<(rt::VTable<ValueMirrorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ValueMirrorVtable {
        destroy: ValueMirror::destroy,
        delete: |p0| unsafe {
            ValueMirror::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        build_remote_object: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        build_property_preview: |p0, p1, p2, p3| unsafe {
            ValueMirror::build_property_preview(p0, rt::same_bytes(p1), p2, p3)
        },
        build_object_preview: |p0, p1, p2, p3, p4, p5| unsafe {
            ValueMirror::build_object_preview(p0, rt::same_bytes(p1), p2, p3, p4, p5)
        },
        build_entry_preview: |p0, p1, p2, p3, p4| unsafe {
            ValueMirror::build_entry_preview(p0, rt::same_bytes(p1), p2, p3, p4)
        },
        v8_value: |p0, p1| rt::pure_virtual(),
        build_deep_serialized_value: |p0, p1, p2, p3, p4, p5, p6| rt::pure_virtual(),
    },
},));

rt::forward!(ValueMirror as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

pub const MAX_ARRAY_LENGTH: u32 = 10_000_000;

pub const MAX_PROTOCOL_DEPTH: i32 = 1000;

pub unsafe fn object_too_large_error(ret: *mut DispatchResponse) {
    DispatchResponse::server_error(
        ret,
        &mut rt::scoped(string::with_s(
            c"Object is too large to be returned by value".as_ptr(),
            rt::zeroed!(allocator<i8>),
        ))
        .0,
    );
}

pub unsafe fn array_to_protocol_value_impl(
    ret: *mut DispatchResponse,
    context: Local<Context>,
    array: Local<Array>,
    max_depth: i32,
    budget: *mut ProtocolValueBudget,
    result: *mut unique_ptr<ListValue, default_delete<ListValue>>,
) {
    let isolate = Isolate::get_current();
    let _handles = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(unique_ptr<ListValue, default_delete<ListValue>>, inspector_array = ListValue::create());
    let length = Array::length(Local::<Array>::arrow(&raw const array));
    if length > MAX_ARRAY_LENGTH {
        DispatchResponse::server_error(
            ret,
            &mut rt::scoped(string::with_s(c"Array length exceeds maximum limit".as_ptr(), rt::zeroed!(allocator<i8>)))
                .0,
        );
        return;
    }
    // Take all the elements from the budget upfront, so that we fail early
    // (before serializing any of the elements) if they don't fit.
    if !ProtocolValueBudget::take_values(budget, length) {
        object_too_large_error(ret);
        return;
    }
    ListValue::reserve(inspector_array.arrow(), length as usize);
    for i in 0..length {
        let _loop_handles = rt::scoped(HandleScope::new(isolate));
        let mut value = Local::<Value>::new();
        if !MaybeLocal::<Value>::to_local(
            &Object::get_u32(Local::<Array>::arrow(&raw const array) as *mut Object, context, i),
            &raw mut value,
        ) {
            DispatchResponse::internal_error(ret);
            return;
        }
        rt::scoped!(unique_ptr<Protocol::Value, default_delete<Protocol::Value>>, element = unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::new());
        to_protocol_value_impl(ret, context, value, max_depth.wrapping_sub(1), budget, &raw mut element);
        let _response = rt::guard(ret);
        if !DispatchResponse::is_success(ret) {
            core::mem::forget(_response);
            return;
        }
        ListValue::push_value(
            inspector_array.arrow(),
            unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::new_move(&raw mut element),
        );
    }
    unique_ptr::<ListValue, default_delete<ListValue>>::assign_move::<(), (), ()>(result, &raw mut inspector_array);
    DispatchResponse::success(ret);
}

pub unsafe fn object_to_protocol_value_impl(
    ret: *mut DispatchResponse,
    context: Local<Context>,
    object: Local<Object>,
    max_depth: i32,
    budget: *mut ProtocolValueBudget,
    result: *mut unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
) {
    let isolate = Isolate::get_current();
    let _handles = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(unique_ptr<DictionaryValue, default_delete<DictionaryValue>>, json_object = DictionaryValue::create());
    let mut property_names = Local::<Array>::new();
    if !MaybeLocal::<Array>::to_local(
        &Object::get_own_property_names(Local::<Object>::arrow(&raw const object), context),
        &raw mut property_names,
    ) {
        DispatchResponse::internal_error(ret);
        return;
    }
    let length = Array::length(Local::<Array>::arrow(&raw const property_names));
    if !ProtocolValueBudget::take_values(budget, length) {
        object_too_large_error(ret);
        return;
    }
    for i in 0..length {
        let _loop_handles = rt::scoped(HandleScope::new(isolate));
        let mut name = Local::<Value>::new();
        if !MaybeLocal::<Value>::to_local(
            &Object::get_u32(Local::<Array>::arrow(&raw const property_names) as *mut Object, context, i),
            &raw mut name,
        ) {
            DispatchResponse::internal_error(ret);
            return;
        }
        if Value::is_string(Local::<Value>::arrow(&raw const name)) {
            let has_real_named_property = Object::has_real_named_property(
                Local::<Object>::arrow(&raw const object),
                context,
                Local::<Name>::from_local(name.as_string()),
            );
            // Don't access properties with interceptors.
            if has_real_named_property.is_nothing() {
                DispatchResponse::internal_error(ret);
                return;
            }
            if !Maybe::<bool>::from_just(&raw const has_real_named_property) {
                continue;
            }
        }
        let mut property_name = Local::<String>::new();
        if !MaybeLocal::<String>::to_local(
            &Value::to_string(Local::<Value>::arrow(&raw const name), context),
            &raw mut property_name,
        ) {
            DispatchResponse::internal_error(ret);
            return;
        }
        let mut property = Local::<Value>::new();
        if !MaybeLocal::<Value>::to_local(
            &Object::get(Local::<Object>::arrow(&raw const object), context, name),
            &raw mut property,
        ) {
            DispatchResponse::internal_error(ret);
            return;
        }
        if Value::is_undefined(Local::<Value>::arrow(&raw const property)) {
            continue;
        }
        if !ProtocolValueBudget::take_characters(budget, property_name) {
            object_too_large_error(ret);
            return;
        }
        rt::scoped!(unique_ptr<Protocol::Value, default_delete<Protocol::Value>>, property_value = unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::new());
        to_protocol_value_impl(ret, context, property, max_depth.wrapping_sub(1), budget, &raw mut property_value);
        let _response = rt::guard(ret);
        if !DispatchResponse::is_success(ret) {
            core::mem::forget(_response);
            return;
        }
        {
            rt::temp!(t, String16);
            DictionaryValue::set_value(
                json_object.arrow(),
                {
                    to_protocol_string(t.p(), Isolate::get_current(), property_name);
                    t.live()
                },
                unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::new_move(&raw mut property_value),
            );
        }
    }
    unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::assign_move::<(), (), ()>(
        result,
        &raw mut json_object,
    );
    DispatchResponse::success(ret);
}

pub unsafe fn to_protocol_value(double_value: f64) -> unique_ptr<FundamentalValue, default_delete<FundamentalValue>> {
    if double_value >= i32::MIN as f64
        && double_value <= i32::MAX as f64
        && bit_cast::<f64, isize>(&raw const double_value) != bit_cast::<f64, isize>(&-0.0)
    {
        let int_value: i32 = rt::f64_to_i32(double_value);
        if int_value as f64 == double_value {
            return FundamentalValue::create_i32(int_value);
        }
    }
    FundamentalValue::create_f64(double_value)
}

pub unsafe fn to_protocol_value_impl(
    ret: *mut DispatchResponse,
    context: Local<Context>,
    value: Local<Value>,
    max_depth: i32,
    budget: *mut ProtocolValueBudget,
    result: *mut unique_ptr<Protocol::Value, default_delete<Protocol::Value>>,
) {
    if max_depth <= 0 {
        DispatchResponse::server_error(
            ret,
            &mut rt::scoped(string::with_s(c"Object reference chain is too long".as_ptr(), rt::zeroed!(allocator<i8>)))
                .0,
        );
        return;
    }
    if Value::is_null(Local::<Value>::arrow(&raw const value))
        || Value::is_undefined(Local::<Value>::arrow(&raw const value))
    {
        unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::assign_move::<(), (), ()>(
            result,
            &mut rt::scoped(Protocol::Value::null()).0,
        );
        DispatchResponse::success(ret);
        return;
    }
    if Value::is_boolean(Local::<Value>::arrow(&raw const value)) {
        unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::assign::<
            FundamentalValue,
            default_delete<FundamentalValue>,
        >(
            result,
            &mut rt::scoped(FundamentalValue::create(Boolean::value(Local::<Boolean>::arrow(&value.as_boolean())))).0,
        );
        DispatchResponse::success(ret);
        return;
    }
    if Value::is_number(Local::<Value>::arrow(&raw const value)) {
        let double_value = Number::value(Local::<Number>::arrow(&value.as_number()));
        unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::assign::<
            FundamentalValue,
            default_delete<FundamentalValue>,
        >(result, &mut rt::scoped(to_protocol_value(double_value)).0);
        DispatchResponse::success(ret);
        return;
    }
    if Value::is_string(Local::<Value>::arrow(&raw const value)) {
        let string = value.as_string();
        if !ProtocolValueBudget::take_characters(budget, string) {
            object_too_large_error(ret);
            return;
        }
        {
            rt::temp!(t, String16);
            rt::temp!(t_2, unique_ptr<StringValue, default_delete<StringValue>>);
            to_protocol_string(t.p(), Isolate::get_current(), string);
            *t_2.p() = StringValue::create(t.live());
            unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::assign::<
                StringValue,
                default_delete<StringValue>,
            >(result, t_2.live());
        }
        DispatchResponse::success(ret);
        return;
    }
    if Value::is_array(Local::<Value>::arrow(&raw const value)) {
        let array = value.as_array();
        rt::scoped!(unique_ptr<ListValue, default_delete<ListValue>>, list_result = unique_ptr::<ListValue, default_delete<ListValue>>::new());
        array_to_protocol_value_impl(ret, context, array, max_depth, budget, &raw mut list_result);
        let _response = rt::guard(ret);
        unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::assign::<ListValue, default_delete<ListValue>>(
            result,
            &raw mut list_result,
        );
        core::mem::forget(_response);
        return;
    }
    if Value::is_object(Local::<Value>::arrow(&raw const value)) {
        let object = value.as_();
        rt::scoped!(unique_ptr<DictionaryValue, default_delete<DictionaryValue>>, dict_result = unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::new());
        object_to_protocol_value_impl(ret, context, object, max_depth, budget, &raw mut dict_result);
        let _response = rt::guard(ret);
        unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::assign::<
            DictionaryValue,
            default_delete<DictionaryValue>,
        >(result, &raw mut dict_result);
        core::mem::forget(_response);
        return;
    }
    DispatchResponse::server_error(
        ret,
        &mut rt::scoped(string::with_s(c"Object couldn't be returned by value".as_ptr(), rt::zeroed!(allocator<i8>))).0,
    );
}

pub unsafe fn array_to_protocol_value(
    ret: *mut DispatchResponse,
    context: Local<Context>,
    array: Local<Array>,
    max_depth: i32,
    result: *mut unique_ptr<ListValue, default_delete<ListValue>>,
) {
    let mut budget = ProtocolValueBudget::new();
    array_to_protocol_value_impl(ret, context, array, max_depth, &raw mut budget, result);
}

pub unsafe fn object_to_protocol_value(
    ret: *mut DispatchResponse,
    context: Local<Context>,
    object: Local<Object>,
    max_depth: i32,
    result: *mut unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
) {
    let mut budget = ProtocolValueBudget::new();
    object_to_protocol_value_impl(ret, context, object, max_depth, &raw mut budget, result);
}

pub unsafe fn to_protocol_value_context_i32_protocol_value_budget(
    ret: *mut DispatchResponse,
    context: Local<Context>,
    value: Local<Value>,
    max_depth: i32,
    budget: *mut ProtocolValueBudget,
    result: *mut unique_ptr<Protocol::Value, default_delete<Protocol::Value>>,
) {
    to_protocol_value_impl(ret, context, value, max_depth, budget, result);
}

pub unsafe fn to_protocol_value_context_i32(
    ret: *mut DispatchResponse,
    context: Local<Context>,
    value: Local<Value>,
    max_depth: i32,
    result: *mut unique_ptr<Protocol::Value, default_delete<Protocol::Value>>,
) {
    let mut budget = ProtocolValueBudget::new();
    to_protocol_value_context_i32_protocol_value_budget(ret, context, value, max_depth, &raw mut budget, result);
}

pub unsafe fn to_protocol_value_context(
    ret: *mut DispatchResponse,
    context: Local<Context>,
    value: Local<Value>,
    result: *mut unique_ptr<Protocol::Value, default_delete<Protocol::Value>>,
) {
    if Value::is_undefined(Local::<Value>::arrow(&raw const value)) {
        DispatchResponse::success(ret);
        return;
    }
    to_protocol_value_context_i32(ret, context, value, MAX_PROTOCOL_DEPTH, result);
}

/// WebAssembly memory is organized in pages of size 64KiB.
pub const WASM_PAGE_SIZE: usize = 64 * 1024;

pub unsafe fn client_for(context: Local<Context>) -> *mut V8InspectorClient {
    V8InspectorImpl::client(get_inspector(Isolate::get_current()) as *mut V8InspectorImpl)
}

pub unsafe fn v8_internal_value_type_from(context: Local<Context>, value: Local<Value>) -> V8InternalValueType {
    if !Value::is_object(Local::<Value>::arrow(&raw const value)) {
        return V8InternalValueType::None;
    }
    let inspector = get_inspector(Isolate::get_current()) as *mut V8InspectorImpl;
    let context_id = InspectedContext::context_id_with_context(context);
    rt::scoped!(shared_ptr<InspectedContext>, inspected_context = V8InspectorImpl::get_context(inspector, context_id));
    if !inspected_context.to_bool() {
        return V8InternalValueType::None;
    }
    InspectedContext::get_internal_type(inspected_context.arrow(), value.as_())
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AbbreviateMode {
    Middle,
    End,
}

pub unsafe fn abbreviate_string(ret: *mut String16, value: *const String16, mode: AbbreviateMode) {
    let max_length: usize = 100;
    if String16::length(value) <= max_length {
        *ret = String16::new_copy(value);
        return;
    }
    let ellipsis: u16 = 0x2026;
    if matches!(mode, AbbreviateMode::Middle) {
        {
            rt::temp!(t, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_3, String16);
            String16::substring(t.p(), value, 0, max_length / 2);
            String16::concat_string16(
                ret,
                t.live(),
                {
                    String16::construct_with_size(t_2.p(), &raw const ellipsis, 1);
                    t_2.live()
                },
                {
                    String16::substring(
                        t_3.p(),
                        value,
                        String16::length(value).wrapping_sub(max_length / 2).wrapping_add(1),
                        (2147483647u32 * 2 + 1) as usize,
                    );
                    t_3.live()
                },
            );
        }
        return;
    }
    {
        rt::temp!(t, String16);
        String16::substring(t.p(), value, 0, max_length - 1);
        String16::concat_u16(ret, t.live(), ellipsis);
    }
}

pub const MAX_CONSTRUCTOR_NAME_LENGTH: usize = 1000;

pub unsafe fn constructor_name_for_object(ret: *mut String16, isolate: *mut Isolate, object: Local<Object>) {
    to_protocol_string_truncated(
        ret,
        isolate,
        Object::get_constructor_name(Local::<Object>::arrow(&raw const object)),
        MAX_CONSTRUCTOR_NAME_LENGTH,
    );
}

pub unsafe fn description_for_symbol(ret: *mut String16, context: Local<Context>, symbol: Local<Symbol>) {
    let isolate = Isolate::get_current();
    {
        rt::temp!(t, String16);
        String16::concat::<*const i8, *const i8>(
            ret,
            c"Symbol(".as_ptr(),
            {
                to_protocol_string_with_type_check(
                    t.p(),
                    isolate,
                    Symbol::description(Local::<Symbol>::arrow(&raw const symbol), isolate),
                );
                t.live()
            },
            c")".as_ptr(),
        );
    }
}

pub unsafe fn description_for_bigint(ret: *mut String16, context: Local<Context>, value: Local<BigInt>) {
    let isolate = Isolate::get_current();
    let description = get_bigint_description(isolate, value);
    to_protocol_string(ret, isolate, description);
}

pub unsafe fn description_for_primitive_type(ret: *mut String16, context: Local<Context>, value: Local<Value>) {
    if Value::is_undefined(Local::<Value>::arrow(&raw const value)) {
        String16::construct_from_str(ret, *REMOTE_OBJECT_TYPE_ENUM_UNDEFINED.p());
        return;
    }
    if Value::is_null(Local::<Value>::arrow(&raw const value)) {
        String16::construct_from_str(ret, *SUBTYPE_ENUM_NULL.p());
        return;
    }
    if Value::is_boolean(Local::<Value>::arrow(&raw const value)) {
        String16::construct_from_str(
            ret,
            if Boolean::value(Local::<Boolean>::arrow(&value.as_boolean())) {
                c"true".as_ptr()
            } else {
                c"false".as_ptr()
            },
        );
        return;
    }
    if Value::is_string(Local::<Value>::arrow(&raw const value)) {
        to_protocol_string(ret, Isolate::get_current(), value.as_string());
        return;
    }
    unreachable!()
}

pub unsafe fn description_for_regexp(ret: *mut String16, isolate: *mut Isolate, value: Local<RegExp>) {
    rt::object!(description = String16Builder::construct());
    String16Builder::append_i8(description, b'/' as i8);
    {
        rt::temp!(t, String16);
        to_protocol_string(t.p(), isolate, RegExp::get_source(Local::<RegExp>::arrow(&raw const value)));
        String16Builder::append(description, t.live());
    }
    String16Builder::append_i8(description, b'/' as i8);
    let flags = RegExp::get_flags(Local::<RegExp>::arrow(&raw const value));
    if (flags & RegExp::HAS_INDICES) as i32 != 0 {
        String16Builder::append_i8(description, b'd' as i8);
    }
    if (flags & RegExp::GLOBAL) as i32 != 0 {
        String16Builder::append_i8(description, b'g' as i8);
    }
    if (flags & RegExp::IGNORE_CASE) as i32 != 0 {
        String16Builder::append_i8(description, b'i' as i8);
    }
    if (flags & RegExp::LINEAR) as i32 != 0 {
        String16Builder::append_i8(description, b'l' as i8);
    }
    if (flags & RegExp::MULTILINE) as i32 != 0 {
        String16Builder::append_i8(description, b'm' as i8);
    }
    if (flags & RegExp::DOT_ALL) as i32 != 0 {
        String16Builder::append_i8(description, b's' as i8);
    }
    if (flags & RegExp::UNICODE) as i32 != 0 {
        String16Builder::append_i8(description, b'u' as i8);
    }
    if (flags & RegExp::UNICODE_SETS) as i32 != 0 {
        String16Builder::append_i8(description, b'v' as i8);
    }
    if (flags & RegExp::STICKY) as i32 != 0 {
        String16Builder::append_i8(description, b'y' as i8);
    }
    String16Builder::to_string(ret, description);
}

pub unsafe fn is_builtin_getter(function: Local<Function>) -> bool { is_builtin_or_api_function(function) }

pub unsafe fn get_error_property(
    context: Local<Context>,
    object: Local<Object>,
    name: Local<String>,
) -> MaybeLocal<Value> {
    let isolate = Isolate::get_current();
    rt::object!(try_catch = TryCatch::construct(isolate));
    rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
    let mut descriptor = Local::<Value>::new();
    if !MaybeLocal::<Value>::to_local(
        &Object::get_own_property_descriptor(
            Local::<Object>::arrow(&raw const object),
            context,
            Local::<Name>::from_local(name),
        ),
        &raw mut descriptor,
    ) {
        return MaybeLocal::new();
    }
    if !Value::is_object(Local::<Value>::arrow(&raw const descriptor)) {
        return Object::get(Local::<Object>::arrow(&raw const object), context, Local::<Value>::from_local(name));
    }
    let descriptor_object = descriptor.as_();
    let has_get: Maybe<bool> = {
        rt::temp!(t, String16);
        Object::has_own_property(
            Local::<Object>::arrow(&raw const descriptor_object),
            context,
            Local::<Name>::from_local(to_v8_string(isolate, {
                String16::construct_from_str(t.p(), c"get".as_ptr());
                t.live()
            })),
        )
    };
    if has_get.is_nothing() {
        return MaybeLocal::new();
    }
    if !Maybe::<bool>::from_just(&raw const has_get) {
        return Object::get(Local::<Object>::arrow(&raw const object), context, Local::<Value>::from_local(name));
    }
    if SideEffectCheckScope::is_active(isolate) {
        return MaybeLocal::new();
    }
    let mut get_descriptor = Local::<Value>::new();
    if {
        rt::temp!(t, String16);
        !MaybeLocal::<Value>::to_local(
            &Object::get(
                Local::<Object>::arrow(&raw const descriptor_object),
                context,
                Local::<Value>::from_local(to_v8_string(isolate, {
                    String16::construct_from_str(t.p(), c"get".as_ptr());
                    t.live()
                })),
            ),
            &raw mut get_descriptor,
        )
    } {
        return MaybeLocal::new();
    }
    if !Value::is_function(Local::<Value>::arrow(&raw const get_descriptor))
        || !is_builtin_getter(get_descriptor.as_function())
    {
        return MaybeLocal::new();
    }
    Object::get(Local::<Object>::arrow(&raw const object), context, Local::<Value>::from_local(name))
}

/// Build a description from an exception using the following pattern:
///   * The first line is "<name || constructor name>: <message property>". We
///     use the constructor name if the "name" property is "Error". Most custom
///     Error subclasses don't overwrite the "name" property.
///   * The rest is the content of the "stack" property but only with the actual
///     stack trace part.
pub unsafe fn description_for_error(ret: *mut String16, context: Local<Context>, object: Local<Object>) {
    let isolate = Isolate::get_current();
    rt::object!(try_catch = TryCatch::construct(isolate));
    rt::object!(String16, name = constructor_name_for_object(isolate, object));
    let mut name_value = Local::<Value>::new();
    if {
        rt::temp!(t, String16);
        String16::construct_from_str(t.p(), c"name".as_ptr());
        MaybeLocal::<Value>::to_local(
            &get_error_property(context, object, to_v8_string(isolate, t.live())),
            &raw mut name_value,
        ) && Value::is_string(Local::<Value>::arrow(&raw const name_value))
    } {
        let name_string = name_value.as_string();
        if {
            rt::temp!(t, String16);
            String::length(Local::<String>::arrow(&raw const name_string)) > 0
                && !String::string_equals(
                    Local::<String>::arrow(&raw const name_string),
                    to_v8_string(isolate, {
                        String16::construct_from_str(t.p(), c"Error".as_ptr());
                        t.live()
                    }),
                )
        } {
            {
                rt::temp!(t, String16);
                to_protocol_string(t.p(), isolate, name_string);
                String16::assign_move(name, t.live());
            }
        }
    }
    if TryCatch::has_terminated(try_catch) {
        *ret = String16::new();
        return;
    }
    rt::scoped!(OptionalString16, stack = OptionalString16::new());
    let mut stack_value = Local::<Value>::new();
    if {
        rt::temp!(t, String16);
        String16::construct_from_str(t.p(), c"stack".as_ptr());
        MaybeLocal::<Value>::to_local(
            &get_error_property(context, object, to_v8_string(isolate, t.live())),
            &raw mut stack_value,
        ) && Value::is_string(Local::<Value>::arrow(&raw const stack_value))
    } {
        rt::object!(String16, stack_string = to_protocol_string(isolate, stack_value.as_string()));
        let pos: usize = {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"\n    at ".as_ptr());
            String16::find(stack_string, t.live(), 0)
        };
        if pos != String16::NOT_FOUND {
            {
                rt::temp!(t, String16);
                String16::substring(t.p(), stack_string, pos, (2147483647u32 * 2 + 1) as usize);
                OptionalString16::assign_v_move(&raw mut stack, t.live());
            }
        }
    }
    if TryCatch::has_terminated(try_catch) {
        *ret = String16::new();
        return;
    }
    rt::scoped!(OptionalString16, message = OptionalString16::new());
    let mut message_value = Local::<Value>::new();
    if {
        rt::temp!(t, String16);
        String16::construct_from_str(t.p(), c"message".as_ptr());
        MaybeLocal::<Value>::to_local(
            &get_error_property(context, object, to_v8_string(isolate, t.live())),
            &raw mut message_value,
        ) && Value::is_string(Local::<Value>::arrow(&raw const message_value))
    } {
        rt::object!(String16, msg = to_protocol_string_with_type_check(isolate, message_value));
        if !String16::is_empty(msg) {
            OptionalString16::assign_v_ref(&raw mut message, msg);
        }
    }
    if TryCatch::has_terminated(try_catch) {
        *ret = String16::new();
        return;
    }
    *ret = String16::new_copy(name);
    let _description = rt::guard(ret);
    if __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(
        &raw const message.base.base.base.base.base,
    ) && String16::length(OptionalString16::arrow_mut_2(&raw mut message)) > 0
    {
        {
            rt::temp!(t, String16);
            add(t.p(), c": ".as_ptr(), OptionalString16::deref_mut(&raw mut message));
            String16::add_assign(ret, t.live());
        }
    }
    if __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(
        &raw const stack.base.base.base.base.base,
    ) && String16::length(OptionalString16::arrow_mut_2(&raw mut stack)) > 0
    {
        String16::add_assign(ret, OptionalString16::deref_mut(&raw mut stack));
    }
    core::mem::forget(_description);
}

pub unsafe fn description_for_object(ret: *mut String16, isolate: *mut Isolate, object: Local<Object>) {
    constructor_name_for_object(ret, isolate, object);
}

pub unsafe fn description_for_proxy(ret: *mut String16, isolate: *mut Isolate, proxy: Local<Proxy>) {
    let target = Proxy::get_target(Local::<Proxy>::arrow(&raw const proxy));
    if Value::is_object(Local::<Value>::arrow(&raw const target)) {
        {
            rt::temp!(t, String16);
            String16::concat::<*const i8, *const i8>(
                ret,
                c"Proxy(".as_ptr(),
                {
                    description_for_object(t.p(), isolate, target.as_());
                    t.live()
                },
                c")".as_ptr(),
            );
        }
        return;
    }
    String16::construct_from_str(ret, c"Proxy".as_ptr());
}

pub unsafe fn description_for_date(ret: *mut String16, context: Local<Context>, date: Local<Date>) {
    let isolate = Isolate::get_current();
    let description = get_date_description(date);
    to_protocol_string(ret, isolate, description);
}

pub unsafe fn description_for_scope_list(ret: *mut String16, list: Local<Array>) {
    {
        rt::temp!(t, String16);
        String16::concat::<*const i8, i8>(
            ret,
            c"Scopes[".as_ptr(),
            {
                String16::from_integer_usize(t.p(), Array::length(Local::<Array>::arrow(&raw const list)) as usize);
                t.live()
            },
            b']' as i8,
        );
    }
}

pub unsafe fn description_for_scope(ret: *mut String16, context: Local<Context>, object: Local<Object>) {
    let isolate = Isolate::get_current();
    let mut value = Local::<Value>::new();
    if {
        rt::temp!(t, String16);
        !MaybeLocal::<Value>::to_local(
            &Object::get_real_named_property(
                Local::<Object>::arrow(&raw const object),
                context,
                Local::<Name>::from_local(to_v8_string(isolate, {
                    String16::construct_from_str(t.p(), c"description".as_ptr());
                    t.live()
                })),
            ),
            &raw mut value,
        )
    } {
        *ret = String16::new();
        return;
    }
    to_protocol_string_with_type_check(ret, isolate, value);
}

pub unsafe fn description_for_collection(
    ret: *mut String16,
    isolate: *mut Isolate,
    object: Local<Object>,
    length: usize,
) {
    rt::object!(String16, class_name = constructor_name_for_object(isolate, object));
    {
        rt::temp!(t, String16);
        rt::temp!(t_2, String16);
        *t.p() = String16::new_copy(class_name);
        String16::concat_i8(
            ret,
            t.live(),
            b'(' as i8,
            {
                String16::from_integer_usize(t_2.p(), length);
                t_2.live()
            },
            b')' as i8,
        );
    }
}

pub unsafe fn description_for_wasm_value_object(
    ret: *mut String16,
    context: Local<Context>,
    object: Local<WasmValueObject>,
) {
    let isolate = Isolate::get_current();
    to_protocol_string(ret, isolate, WasmValueObject::type_(Local::<WasmValueObject>::arrow(&raw const object)));
}

pub unsafe fn description_for_entry(ret: *mut String16, context: Local<Context>, object: Local<Object>) {
    let isolate = Isolate::get_current();
    // Inspector clients can modify the "key" and "value" of entry wrappers, so
    // they might form a cycle, either directly or indirectly (e.g. via properties
    // of other objects). To avoid unbounded recursion between
    // descriptionForEntry() and ValueMirror::create(), break cycles by describing
    // already-active entry wrappers like regular objects instead.
    let mut entry = *ACTIVE_ENTRIES.p();
    while !entry.is_null() {
        if Value::strict_equals(
            Local::<Object>::arrow(&raw const (*entry).object) as *const Value,
            Local::<Value>::from_local_object(object),
        ) {
            description_for_object(ret, isolate, object);
            return;
        }
        entry = (*entry).previous;
    }
    let current_entry = ActiveEntry { object, previous: *ACTIVE_ENTRIES.p() };
    *ACTIVE_ENTRIES.p() = &raw const current_entry;
    rt::scoped!(String16, key = String16::new());
    let mut tmp = Local::<Value>::new();
    if {
        rt::temp!(t, String16);
        MaybeLocal::<Value>::to_local(
            &Object::get_real_named_property(
                Local::<Object>::arrow(&raw const object),
                context,
                Local::<Name>::from_local(to_v8_string(isolate, {
                    String16::construct_from_str(t.p(), c"key".as_ptr());
                    t.live()
                })),
            ),
            &raw mut tmp,
        )
    } {
        rt::scoped!(unique_ptr<ValueMirror, default_delete<ValueMirror>>, wrapper = ValueMirror::create(context, tmp));
        if wrapper.to_bool() {
            rt::scoped!(unique_ptr<ObjectPreview, default_delete<ObjectPreview>>, preview = unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::new());
            let mut limit: i32 = 5;
            ValueMirror::dyn_build_entry_preview(
                wrapper.arrow(),
                context,
                &raw mut limit,
                &raw mut limit,
                &raw mut preview,
            );
            if preview.to_bool() {
                {
                    rt::temp!(t, String16);
                    rt::temp!(t_2, String16);
                    ObjectPreview::get_description(t_2.p(), preview.arrow(), {
                        *t.p() = String16::new();
                        t.live()
                    });
                    String16::assign_move(&raw mut key, t_2.live());
                }
                if {
                    rt::temp!(t, String16);
                    rt::temp!(t_2, String16);
                    ObjectPreview::get_type(t.p(), preview.arrow());
                    String16::eq(t.live(), {
                        String16::construct_from_str(t_2.p(), *REMOTE_OBJECT_TYPE_ENUM_STRING.p());
                        t_2.live()
                    })
                } {
                    {
                        rt::temp!(t, String16);
                        rt::temp!(t_2, String16);
                        String16::concat::<i8, i8>(
                            t_2.p(),
                            b'"' as i8,
                            {
                                *t.p() = String16::new_copy(&raw const key);
                                t.live()
                            },
                            b'"' as i8,
                        );
                        String16::assign_move(&raw mut key, t_2.live());
                    }
                }
            }
        }
    }
    // Describing the key can terminate execution (e.g. when a side-effect check
    // fails). Don't call into V8 again in that case, since the next V8 API call
    // would clear the pending termination exception.
    rt::scoped!(String16, value = String16::new());
    if {
        rt::temp!(t, String16);
        !Isolate::is_execution_terminating(isolate)
            && MaybeLocal::<Value>::to_local(
                &Object::get_real_named_property(
                    Local::<Object>::arrow(&raw const object),
                    context,
                    Local::<Name>::from_local(to_v8_string(isolate, {
                        String16::construct_from_str(t.p(), c"value".as_ptr());
                        t.live()
                    })),
                ),
                &raw mut tmp,
            )
    } {
        rt::scoped!(unique_ptr<ValueMirror, default_delete<ValueMirror>>, wrapper = ValueMirror::create(context, tmp));
        if wrapper.to_bool() {
            rt::scoped!(unique_ptr<ObjectPreview, default_delete<ObjectPreview>>, preview = unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::new());
            let mut limit: i32 = 5;
            ValueMirror::dyn_build_entry_preview(
                wrapper.arrow(),
                context,
                &raw mut limit,
                &raw mut limit,
                &raw mut preview,
            );
            if preview.to_bool() {
                {
                    rt::temp!(t, String16);
                    rt::temp!(t_2, String16);
                    ObjectPreview::get_description(t_2.p(), preview.arrow(), {
                        *t.p() = String16::new();
                        t.live()
                    });
                    String16::assign_move(&raw mut value, t_2.live());
                }
                if {
                    rt::temp!(t, String16);
                    rt::temp!(t_2, String16);
                    ObjectPreview::get_type(t.p(), preview.arrow());
                    String16::eq(t.live(), {
                        String16::construct_from_str(t_2.p(), *REMOTE_OBJECT_TYPE_ENUM_STRING.p());
                        t_2.live()
                    })
                } {
                    {
                        rt::temp!(t, String16);
                        rt::temp!(t_2, String16);
                        String16::concat::<i8, i8>(
                            t_2.p(),
                            b'"' as i8,
                            {
                                *t.p() = String16::new_copy(&raw const value);
                                t.live()
                            },
                            b'"' as i8,
                        );
                        String16::assign_move(&raw mut value, t_2.live());
                    }
                }
            }
        }
    }
    *ACTIVE_ENTRIES.p() = current_entry.previous;
    {
        rt::temp!(t, String16);
        rt::temp!(t_2, String16);
        rt::temp!(t_3, String16);
        rt::temp!(t_4, String16);
        rt::temp!(t_5, String16);
        if String16::length(&raw const key) != 0 {
            String16::add(
                t_4.p(),
                {
                    String16::add(
                        t_3.p(),
                        {
                            add(t.p(), c"{".as_ptr(), &raw const key);
                            t.live()
                        },
                        {
                            String16::construct_from_str(t_2.p(), c" => ".as_ptr());
                            t_2.live()
                        },
                    );
                    t_3.live()
                },
                &raw const value,
            );
            String16::add(ret, t_4.live(), {
                String16::construct_from_str(t_5.p(), c"}".as_ptr());
                t_5.live()
            });
        } else {
            *ret = String16::new_copy(&raw const value);
        }
    }
}

/// Inspector clients can modify the "key" and "value" of entry wrappers, so
/// they might form a cycle, either directly or indirectly (e.g. via properties
/// of other objects). To avoid unbounded recursion between
/// descriptionForEntry() and ValueMirror::create(), break cycles by describing
/// already-active entry wrappers like regular objects instead.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActiveEntry {
    pub object: Local<Object>,
    pub previous: *const ActiveEntry,
}

rt::thread_local! { pub static ACTIVE_ENTRIES: *const ActiveEntry; }

pub unsafe fn description_for_function(ret: *mut String16, value: Local<Function>) {
    let isolate = Isolate::get_current();
    let description = get_function_description(value);
    to_protocol_string(ret, isolate, description);
}

pub unsafe fn description_for_private_method_list(ret: *mut String16, list: Local<Array>) {
    {
        rt::temp!(t, String16);
        String16::concat::<*const i8, i8>(
            ret,
            c"PrivateMethods[".as_ptr(),
            {
                String16::from_integer_usize(t.p(), Array::length(Local::<Array>::arrow(&raw const list)) as usize);
                t.live()
            },
            b']' as i8,
        );
    }
}

pub unsafe fn description_for_private_method(ret: *mut String16, context: Local<Context>, object: Local<Object>) {
    let isolate = Isolate::get_current();
    let mut value = Local::<Value>::new();
    if {
        rt::temp!(t, String16);
        !MaybeLocal::<Value>::to_local(
            &Object::get_real_named_property(
                Local::<Object>::arrow(&raw const object),
                context,
                Local::<Name>::from_local(to_v8_string(isolate, {
                    String16::construct_from_str(t.p(), c"value".as_ptr());
                    t.live()
                })),
            ),
            &raw mut value,
        )
    } {
        *ret = String16::new();
        return;
    }
    if !Value::is_function(Local::<Value>::arrow(&raw const value)) {
        *ret = String16::new();
        return;
    }
    description_for_function(ret, value.as_function());
}

pub unsafe fn description_for_number(ret: *mut String16, value: Local<Number>, unserializable: *mut bool) {
    *unserializable = true;
    let raw_value = Number::value(Local::<Number>::arrow(&raw const value));
    if isnan_f64(raw_value) {
        String16::construct_from_str(ret, c"NaN".as_ptr());
        return;
    }
    if raw_value == 0.0 && signbit_f64(raw_value) {
        String16::construct_from_str(ret, c"-0".as_ptr());
        return;
    }
    if isinf_f64(raw_value) {
        String16::construct_from_str(
            ret,
            if signbit_f64(raw_value) { c"-Infinity".as_ptr() } else { c"Infinity".as_ptr() },
        );
        return;
    }
    *unserializable = false;
    String16::from_double(ret, raw_value);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMirrorBase {
    pub base: ValueMirror,
    pub m_value: Global<Value>,
}

impl ValueMirrorBase {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(VALUE_MIRROR_BASE_VTABLE);
        Global::<Value>::destroy(&raw mut (*this).m_value);
        ValueMirror::destroy(this as *mut ValueMirror);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, value: Local<Value>) -> Self {
        let mut this = Self { base: ValueMirror::new(), m_value: Global::<Value>::with_isolate(isolate, value) };
        this.base.vptr = rt::table!(VALUE_MIRROR_BASE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn v8_value(this: *const Self, isolate: *mut Isolate) -> Local<Value> {
        PersistentBase::<Value>::get(&raw const (*this).m_value.base, isolate)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMirrorBaseVtable {
    pub destroy: unsafe fn(*mut ValueMirrorBase),
    pub delete: unsafe fn(*mut ValueMirrorBase),
    pub build_remote_object: unsafe fn(
        *mut DispatchResponse,
        *const ValueMirrorBase,
        usize,
        *const WrapOptions,
        *mut unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    ),
    pub build_property_preview: unsafe fn(
        *const ValueMirrorBase,
        usize,
        *const String16,
        *mut unique_ptr<PropertyPreview, default_delete<PropertyPreview>>,
    ),
    pub build_object_preview: unsafe fn(
        *const ValueMirrorBase,
        usize,
        bool,
        *mut i32,
        *mut i32,
        *mut unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    ),
    pub build_entry_preview: unsafe fn(
        *const ValueMirrorBase,
        usize,
        *mut i32,
        *mut i32,
        *mut unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    ),
    pub v8_value: unsafe fn(*const ValueMirrorBase, *mut Isolate) -> Local<Value>,
    pub build_deep_serialized_value: unsafe fn(
        *mut DispatchResponse,
        *const ValueMirrorBase,
        usize,
        i32,
        usize,
        *mut V8SerializationDuplicateTracker,
        *mut unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
    ),
}

pub static VALUE_MIRROR_BASE_VTABLE: rt::Const<(rt::VTable<ValueMirrorBaseVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ValueMirrorBaseVtable {
        destroy: ValueMirrorBase::destroy,
        delete: |p0| unsafe {
            ValueMirrorBase::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        build_remote_object: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        build_property_preview: |p0, p1, p2, p3| unsafe {
            ValueMirror::build_property_preview(p0 as *const ValueMirror, rt::same_bytes(p1), p2, p3)
        },
        build_object_preview: |p0, p1, p2, p3, p4, p5| unsafe {
            ValueMirror::build_object_preview(p0 as *const ValueMirror, rt::same_bytes(p1), p2, p3, p4, p5)
        },
        build_entry_preview: |p0, p1, p2, p3, p4| unsafe {
            ValueMirror::build_entry_preview(p0 as *const ValueMirror, rt::same_bytes(p1), p2, p3, p4)
        },
        v8_value: ValueMirrorBase::v8_value,
        build_deep_serialized_value: |p0, p1, p2, p3, p4, p5, p6| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrimitiveValueMirror {
    pub base: ValueMirrorBase,
    pub m_type: String16,
    pub m_subtype: String16,
}

impl PrimitiveValueMirror {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const PrimitiveValueMirrorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        String16::destroy(&raw mut (*this).m_subtype);
        String16::destroy(&raw mut (*this).m_type);
        ValueMirrorBase::destroy(this as *mut ValueMirrorBase);
    }
}

rt::forward!(PrimitiveValueMirror as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl PrimitiveValueMirror {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, value: Local<Primitive>, type_: *const String16) -> Self {
        let mut this = Self {
            base: ValueMirrorBase::new(isolate, Local::<Value>::from_local_primitive(value)),
            m_type: String16::new_copy(type_),
            m_subtype: String16::new(),
        };
        this.base.base.vptr = rt::table!(PRIMITIVE_VALUE_MIRROR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn build_remote_object(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local<Context>,
        wrap_options: *const WrapOptions,
        result: *mut unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    ) {
        rt::scoped!(unique_ptr<Protocol::Value, default_delete<Protocol::Value>>, protocol_value = unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::new());
        let value = ValueMirrorBase::v8_value(this as *const ValueMirrorBase, Isolate::get_current());
        {
            rt::temp!(t, DispatchResponse);
            to_protocol_value_context(t.p(), context, value, &raw mut protocol_value);
            t.live();
        }
        unique_ptr::<RemoteObject, default_delete<RemoteObject>>::assign_move::<(), (), ()>(
            result,
            &mut rt::scoped(RemoteObjectBuilder::<2>::build(RemoteObjectBuilder::<2>::set_value(
                RemoteObjectBuilder::<0>::set_type(
                    &mut rt::scoped(RemoteObject::create()).0,
                    &raw const (*this).m_type,
                ),
                unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::new_move(&raw mut protocol_value),
            )))
            .0,
        );
        if Value::is_null(Local::<Value>::arrow(&raw const value)) {
            {
                rt::temp!(t, String16);
                RemoteObject::set_subtype((*result).arrow(), {
                    String16::construct_from_str(t.p(), *SUBTYPE_ENUM_NULL.p());
                    t.live()
                });
            }
        }
        DispatchResponse::success(ret);
    }

    #[inline]
    pub unsafe fn build_entry_preview(
        this: *const Self,
        context: Local<Context>,
        name_limit: *mut i32,
        index_limit: *mut i32,
        preview: *mut unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    ) {
        let value = ValueMirrorBase::v8_value(this as *const ValueMirrorBase, Isolate::get_current());
        {
            rt::temp!(t, ObjectPreviewBuilder<0>);
            rt::temp!(t_2, String16);
            rt::temp!(t_3, unique_ptr<ObjectPreview, default_delete<ObjectPreview>>);
            *t.p() = ObjectPreview::create();
            *t_3.p() = ObjectPreviewBuilder::<14>::build(ObjectPreviewBuilder::<6>::set_properties(
                ObjectPreviewBuilder::<2>::set_overflow(
                    ObjectPreviewBuilder::<2>::set_description(
                        ObjectPreviewBuilder::<0>::set_type(t.live(), &raw const (*this).m_type),
                        {
                            description_for_primitive_type(t_2.p(), context, value);
                            t_2.live()
                        },
                    ),
                    false,
                ),
                make_unique::<
                    VectorPropertyPreview,
                    unique_ptr<VectorPropertyPreview, default_delete<VectorPropertyPreview>>,
                >(VectorPropertyPreview::new()),
            ));
            unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::assign_move::<(), (), ()>(preview, t_3.live());
        }
        if Value::is_null(Local::<Value>::arrow(&raw const value)) {
            {
                rt::temp!(t, String16);
                ObjectPreview::set_subtype((*preview).arrow(), {
                    String16::construct_from_str(t.p(), *SUBTYPE_ENUM_NULL.p());
                    t.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn build_property_preview(
        this: *const Self,
        context: Local<Context>,
        name: *const String16,
        preview: *mut unique_ptr<PropertyPreview, default_delete<PropertyPreview>>,
    ) {
        let value = ValueMirrorBase::v8_value(this as *const ValueMirrorBase, Isolate::get_current());
        {
            rt::temp!(t, PropertyPreviewBuilder<0>);
            rt::temp!(t_2, String16);
            rt::temp!(t_3, String16);
            rt::temp!(t_4, unique_ptr<PropertyPreview, default_delete<PropertyPreview>>);
            *t.p() = PropertyPreview::create();
            *t_4.p() = PropertyPreviewBuilder::<6>::build(PropertyPreviewBuilder::<2>::set_type(
                PropertyPreviewBuilder::<2>::set_value(PropertyPreviewBuilder::<0>::set_name(t.live(), name), {
                    abbreviate_string(
                        t_3.p(),
                        {
                            description_for_primitive_type(t_2.p(), context, value);
                            t_2.live()
                        },
                        AbbreviateMode::Middle,
                    );
                    t_3.live()
                }),
                &raw const (*this).m_type,
            ));
            unique_ptr::<PropertyPreview, default_delete<PropertyPreview>>::assign_move::<(), (), ()>(
                preview,
                t_4.live(),
            );
        }
        if Value::is_null(Local::<Value>::arrow(&raw const value)) {
            {
                rt::temp!(t, String16);
                PropertyPreview::set_subtype((*preview).arrow(), {
                    String16::construct_from_str(t.p(), *SUBTYPE_ENUM_NULL.p());
                    t.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn build_deep_serialized_value(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local<Context>,
        max_depth: i32,
        additional_parameters: Local<Object>,
        duplicate_tracker: *mut V8SerializationDuplicateTracker,
        result: *mut unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
    ) {
        V8DeepSerializer::serialize_v8_value_value(
            ret,
            ValueMirrorBase::v8_value(this as *const ValueMirrorBase, Isolate::get_current()),
            context,
            max_depth,
            additional_parameters,
            duplicate_tracker,
            result,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrimitiveValueMirrorVtable {
    pub destroy: unsafe fn(*mut PrimitiveValueMirror),
    pub delete: unsafe fn(*mut PrimitiveValueMirror),
    pub build_remote_object: unsafe fn(
        *mut DispatchResponse,
        *const PrimitiveValueMirror,
        usize,
        *const WrapOptions,
        *mut unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    ),
    pub build_property_preview: unsafe fn(
        *const PrimitiveValueMirror,
        usize,
        *const String16,
        *mut unique_ptr<PropertyPreview, default_delete<PropertyPreview>>,
    ),
    pub build_object_preview: unsafe fn(
        *const PrimitiveValueMirror,
        usize,
        bool,
        *mut i32,
        *mut i32,
        *mut unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    ),
    pub build_entry_preview: unsafe fn(
        *const PrimitiveValueMirror,
        usize,
        *mut i32,
        *mut i32,
        *mut unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    ),
    pub v8_value: unsafe fn(*const PrimitiveValueMirror, *mut Isolate) -> Local<Value>,
    pub build_deep_serialized_value: unsafe fn(
        *mut DispatchResponse,
        *const PrimitiveValueMirror,
        usize,
        i32,
        usize,
        *mut V8SerializationDuplicateTracker,
        *mut unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
    ),
}

pub static PRIMITIVE_VALUE_MIRROR_VTABLE: rt::Const<(rt::VTable<PrimitiveValueMirrorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PrimitiveValueMirrorVtable {
            destroy: PrimitiveValueMirror::destroy,
            delete: |p0| unsafe {
                PrimitiveValueMirror::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            build_remote_object: |p0, p1, p2, p3, p4| unsafe {
                PrimitiveValueMirror::build_remote_object(p0, p1, rt::same_bytes(p2), p3, p4)
            },
            build_property_preview: |p0, p1, p2, p3| unsafe {
                PrimitiveValueMirror::build_property_preview(p0, rt::same_bytes(p1), p2, p3)
            },
            build_object_preview: |p0, p1, p2, p3, p4, p5| unsafe {
                ValueMirror::build_object_preview(p0 as *const ValueMirror, rt::same_bytes(p1), p2, p3, p4, p5)
            },
            build_entry_preview: |p0, p1, p2, p3, p4| unsafe {
                PrimitiveValueMirror::build_entry_preview(p0, rt::same_bytes(p1), p2, p3, p4)
            },
            v8_value: |p0, p1| unsafe { ValueMirrorBase::v8_value(p0 as *const ValueMirrorBase, p1) },
            build_deep_serialized_value: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                PrimitiveValueMirror::build_deep_serialized_value(
                    p0,
                    p1,
                    rt::same_bytes(p2),
                    p3,
                    rt::same_bytes(p4),
                    p5,
                    p6,
                )
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberMirror {
    pub base: ValueMirrorBase,
}

impl NumberMirror {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const NumberMirrorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ValueMirrorBase::destroy(this as *mut ValueMirrorBase); }
}

rt::forward!(NumberMirror as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl NumberMirror {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, value: Local<Number>) -> Self {
        let mut this = Self { base: ValueMirrorBase::new(isolate, Local::<Value>::from_local_number(value)) };
        this.base.base.vptr = rt::table!(NUMBER_MIRROR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn build_remote_object(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local<Context>,
        wrap_options: *const WrapOptions,
        result: *mut unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    ) {
        let value = ValueMirrorBase::v8_value(this as *const ValueMirrorBase, Isolate::get_current()).as_number();
        let mut unserializable = false;
        rt::object!(String16, description_value = description_for_number(value, &raw mut unserializable));
        {
            rt::temp!(t, RemoteObjectBuilder<0>);
            rt::temp!(t_2, String16);
            rt::temp!(t_3, unique_ptr<RemoteObject, default_delete<RemoteObject>>);
            *t.p() = RemoteObject::create();
            *t_3.p() = RemoteObjectBuilder::<2>::build(RemoteObjectBuilder::<2>::set_description(
                RemoteObjectBuilder::<0>::set_type(t.live(), {
                    String16::construct_from_str(t_2.p(), *REMOTE_OBJECT_TYPE_ENUM_NUMBER.p());
                    t_2.live()
                }),
                description_value,
            ));
            unique_ptr::<RemoteObject, default_delete<RemoteObject>>::assign_move::<(), (), ()>(result, t_3.live());
        }
        if unserializable {
            RemoteObject::set_unserializable_value((*result).arrow(), description_value);
        } else {
            RemoteObject::set_value(
                (*result).arrow(),
                unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::from_unique_ptr::<
                    unique_ptr<FundamentalValue, default_delete<FundamentalValue>>,
                    FundamentalValue,
                >(
                    &mut rt::scoped(FundamentalValue::create_f64(Number::value(Local::<Number>::arrow(
                        &raw const value,
                    ))))
                    .0,
                ),
            );
        }
        DispatchResponse::success(ret);
    }

    #[inline]
    pub unsafe fn build_property_preview(
        this: *const Self,
        context: Local<Context>,
        name: *const String16,
        result: *mut unique_ptr<PropertyPreview, default_delete<PropertyPreview>>,
    ) {
        let value = ValueMirrorBase::v8_value(this as *const ValueMirrorBase, Isolate::get_current()).as_number();
        let mut unserializable = false;
        {
            rt::temp!(t, PropertyPreviewBuilder<0>);
            rt::temp!(t_3, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_4, unique_ptr<PropertyPreview, default_delete<PropertyPreview>>);
            *t.p() = PropertyPreview::create();
            *t_4.p() = PropertyPreviewBuilder::<6>::build(PropertyPreviewBuilder::<6>::set_value(
                PropertyPreviewBuilder::<2>::set_type(PropertyPreviewBuilder::<0>::set_name(t.live(), name), {
                    String16::construct_from_str(t_3.p(), *REMOTE_OBJECT_TYPE_ENUM_NUMBER.p());
                    t_3.live()
                }),
                {
                    description_for_number(t_2.p(), value, &raw mut unserializable);
                    t_2.live()
                },
            ));
            unique_ptr::<PropertyPreview, default_delete<PropertyPreview>>::assign_move::<(), (), ()>(
                result,
                t_4.live(),
            );
        }
    }

    #[inline]
    pub unsafe fn build_entry_preview(
        this: *const Self,
        context: Local<Context>,
        name_limit: *mut i32,
        index_limit: *mut i32,
        preview: *mut unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    ) {
        let value = ValueMirrorBase::v8_value(this as *const ValueMirrorBase, Isolate::get_current()).as_number();
        let mut unserializable = false;
        {
            rt::temp!(t, ObjectPreviewBuilder<0>);
            rt::temp!(t_3, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_4, unique_ptr<ObjectPreview, default_delete<ObjectPreview>>);
            *t.p() = ObjectPreview::create();
            *t_4.p() = ObjectPreviewBuilder::<14>::build(ObjectPreviewBuilder::<6>::set_properties(
                ObjectPreviewBuilder::<2>::set_overflow(
                    ObjectPreviewBuilder::<2>::set_description(
                        ObjectPreviewBuilder::<0>::set_type(t.live(), {
                            String16::construct_from_str(t_3.p(), *REMOTE_OBJECT_TYPE_ENUM_NUMBER.p());
                            t_3.live()
                        }),
                        {
                            description_for_number(t_2.p(), value, &raw mut unserializable);
                            t_2.live()
                        },
                    ),
                    false,
                ),
                make_unique::<
                    VectorPropertyPreview,
                    unique_ptr<VectorPropertyPreview, default_delete<VectorPropertyPreview>>,
                >(VectorPropertyPreview::new()),
            ));
            unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::assign_move::<(), (), ()>(preview, t_4.live());
        }
    }

    #[inline]
    pub unsafe fn build_deep_serialized_value(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local<Context>,
        max_depth: i32,
        additional_parameters: Local<Object>,
        duplicate_tracker: *mut V8SerializationDuplicateTracker,
        result: *mut unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
    ) {
        V8DeepSerializer::serialize_v8_value_value(
            ret,
            ValueMirrorBase::v8_value(this as *const ValueMirrorBase, Isolate::get_current()),
            context,
            max_depth,
            additional_parameters,
            duplicate_tracker,
            result,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberMirrorVtable {
    pub destroy: unsafe fn(*mut NumberMirror),
    pub delete: unsafe fn(*mut NumberMirror),
    pub build_remote_object: unsafe fn(
        *mut DispatchResponse,
        *const NumberMirror,
        usize,
        *const WrapOptions,
        *mut unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    ),
    pub build_property_preview: unsafe fn(
        *const NumberMirror,
        usize,
        *const String16,
        *mut unique_ptr<PropertyPreview, default_delete<PropertyPreview>>,
    ),
    pub build_object_preview: unsafe fn(
        *const NumberMirror,
        usize,
        bool,
        *mut i32,
        *mut i32,
        *mut unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    ),
    pub build_entry_preview: unsafe fn(
        *const NumberMirror,
        usize,
        *mut i32,
        *mut i32,
        *mut unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    ),
    pub v8_value: unsafe fn(*const NumberMirror, *mut Isolate) -> Local<Value>,
    pub build_deep_serialized_value: unsafe fn(
        *mut DispatchResponse,
        *const NumberMirror,
        usize,
        i32,
        usize,
        *mut V8SerializationDuplicateTracker,
        *mut unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
    ),
}

pub static NUMBER_MIRROR_VTABLE: rt::Const<(rt::VTable<NumberMirrorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NumberMirrorVtable {
        destroy: NumberMirror::destroy,
        delete: |p0| unsafe {
            NumberMirror::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        build_remote_object: |p0, p1, p2, p3, p4| unsafe {
            NumberMirror::build_remote_object(p0, p1, rt::same_bytes(p2), p3, p4)
        },
        build_property_preview: |p0, p1, p2, p3| unsafe {
            NumberMirror::build_property_preview(p0, rt::same_bytes(p1), p2, p3)
        },
        build_object_preview: |p0, p1, p2, p3, p4, p5| unsafe {
            ValueMirror::build_object_preview(p0 as *const ValueMirror, rt::same_bytes(p1), p2, p3, p4, p5)
        },
        build_entry_preview: |p0, p1, p2, p3, p4| unsafe {
            NumberMirror::build_entry_preview(p0, rt::same_bytes(p1), p2, p3, p4)
        },
        v8_value: |p0, p1| unsafe { ValueMirrorBase::v8_value(p0 as *const ValueMirrorBase, p1) },
        build_deep_serialized_value: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            NumberMirror::build_deep_serialized_value(p0, p1, rt::same_bytes(p2), p3, rt::same_bytes(p4), p5, p6)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntMirror {
    pub base: ValueMirrorBase,
}

impl BigIntMirror {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const BigIntMirrorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ValueMirrorBase::destroy(this as *mut ValueMirrorBase); }
}

rt::forward!(BigIntMirror as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl BigIntMirror {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, value: Local<BigInt>) -> Self {
        let mut this = Self { base: ValueMirrorBase::new(isolate, Local::<Value>::from_local_bigint(value)) };
        this.base.base.vptr = rt::table!(BIGINT_MIRROR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn build_remote_object(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local<Context>,
        wrap_options: *const WrapOptions,
        result: *mut unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    ) {
        let value = ValueMirrorBase::v8_value(this as *const ValueMirrorBase, Isolate::get_current()).as_bigint();
        rt::object!(String16, description = description_for_bigint(context, value));
        {
            rt::temp!(t, RemoteObjectBuilder<0>);
            rt::temp!(t_3, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_4, unique_ptr<RemoteObject, default_delete<RemoteObject>>);
            *t.p() = RemoteObject::create();
            *t_4.p() = RemoteObjectBuilder::<2>::build(RemoteObjectBuilder::<2>::set_description(
                RemoteObjectBuilder::<2>::set_unserializable_value(
                    RemoteObjectBuilder::<0>::set_type(t.live(), {
                        String16::construct_from_str(t_3.p(), *REMOTE_OBJECT_TYPE_ENUM_BIGINT.p());
                        t_3.live()
                    }),
                    description,
                ),
                {
                    abbreviate_string(t_2.p(), description, AbbreviateMode::Middle);
                    t_2.live()
                },
            ));
            unique_ptr::<RemoteObject, default_delete<RemoteObject>>::assign_move::<(), (), ()>(result, t_4.live());
        }
        DispatchResponse::success(ret);
    }

    #[inline]
    pub unsafe fn build_property_preview(
        this: *const Self,
        context: Local<Context>,
        name: *const String16,
        preview: *mut unique_ptr<PropertyPreview, default_delete<PropertyPreview>>,
    ) {
        let value = ValueMirrorBase::v8_value(this as *const ValueMirrorBase, Isolate::get_current()).as_bigint();
        {
            rt::temp!(t, PropertyPreviewBuilder<0>);
            rt::temp!(t_4, String16);
            rt::temp!(t_3, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_5, unique_ptr<PropertyPreview, default_delete<PropertyPreview>>);
            *t.p() = PropertyPreview::create();
            *t_5.p() = PropertyPreviewBuilder::<6>::build(PropertyPreviewBuilder::<6>::set_value(
                PropertyPreviewBuilder::<2>::set_type(PropertyPreviewBuilder::<0>::set_name(t.live(), name), {
                    String16::construct_from_str(t_4.p(), *REMOTE_OBJECT_TYPE_ENUM_BIGINT.p());
                    t_4.live()
                }),
                {
                    abbreviate_string(
                        t_2.p(),
                        {
                            description_for_bigint(t_3.p(), context, value);
                            t_3.live()
                        },
                        AbbreviateMode::Middle,
                    );
                    t_2.live()
                },
            ));
            unique_ptr::<PropertyPreview, default_delete<PropertyPreview>>::assign_move::<(), (), ()>(
                preview,
                t_5.live(),
            );
        }
    }

    #[inline]
    pub unsafe fn build_entry_preview(
        this: *const Self,
        context: Local<Context>,
        name_limit: *mut i32,
        index_limit: *mut i32,
        preview: *mut unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    ) {
        let value = ValueMirrorBase::v8_value(this as *const ValueMirrorBase, Isolate::get_current()).as_bigint();
        {
            rt::temp!(t, ObjectPreviewBuilder<0>);
            rt::temp!(t_4, String16);
            rt::temp!(t_3, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_5, unique_ptr<ObjectPreview, default_delete<ObjectPreview>>);
            *t.p() = ObjectPreview::create();
            *t_5.p() = ObjectPreviewBuilder::<14>::build(ObjectPreviewBuilder::<6>::set_properties(
                ObjectPreviewBuilder::<2>::set_overflow(
                    ObjectPreviewBuilder::<2>::set_description(
                        ObjectPreviewBuilder::<0>::set_type(t.live(), {
                            String16::construct_from_str(t_4.p(), *REMOTE_OBJECT_TYPE_ENUM_BIGINT.p());
                            t_4.live()
                        }),
                        {
                            abbreviate_string(
                                t_2.p(),
                                {
                                    description_for_bigint(t_3.p(), context, value);
                                    t_3.live()
                                },
                                AbbreviateMode::Middle,
                            );
                            t_2.live()
                        },
                    ),
                    false,
                ),
                make_unique::<
                    VectorPropertyPreview,
                    unique_ptr<VectorPropertyPreview, default_delete<VectorPropertyPreview>>,
                >(VectorPropertyPreview::new()),
            ));
            unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::assign_move::<(), (), ()>(preview, t_5.live());
        }
    }

    #[inline]
    pub unsafe fn build_deep_serialized_value(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local<Context>,
        max_depth: i32,
        additional_parameters: Local<Object>,
        duplicate_tracker: *mut V8SerializationDuplicateTracker,
        result: *mut unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
    ) {
        V8DeepSerializer::serialize_v8_value_value(
            ret,
            ValueMirrorBase::v8_value(this as *const ValueMirrorBase, Isolate::get_current()),
            context,
            max_depth,
            additional_parameters,
            duplicate_tracker,
            result,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntMirrorVtable {
    pub destroy: unsafe fn(*mut BigIntMirror),
    pub delete: unsafe fn(*mut BigIntMirror),
    pub build_remote_object: unsafe fn(
        *mut DispatchResponse,
        *const BigIntMirror,
        usize,
        *const WrapOptions,
        *mut unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    ),
    pub build_property_preview: unsafe fn(
        *const BigIntMirror,
        usize,
        *const String16,
        *mut unique_ptr<PropertyPreview, default_delete<PropertyPreview>>,
    ),
    pub build_object_preview: unsafe fn(
        *const BigIntMirror,
        usize,
        bool,
        *mut i32,
        *mut i32,
        *mut unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    ),
    pub build_entry_preview: unsafe fn(
        *const BigIntMirror,
        usize,
        *mut i32,
        *mut i32,
        *mut unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    ),
    pub v8_value: unsafe fn(*const BigIntMirror, *mut Isolate) -> Local<Value>,
    pub build_deep_serialized_value: unsafe fn(
        *mut DispatchResponse,
        *const BigIntMirror,
        usize,
        i32,
        usize,
        *mut V8SerializationDuplicateTracker,
        *mut unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
    ),
}

pub static BIGINT_MIRROR_VTABLE: rt::Const<(rt::VTable<BigIntMirrorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BigIntMirrorVtable {
        destroy: BigIntMirror::destroy,
        delete: |p0| unsafe {
            BigIntMirror::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        build_remote_object: |p0, p1, p2, p3, p4| unsafe {
            BigIntMirror::build_remote_object(p0, p1, rt::same_bytes(p2), p3, p4)
        },
        build_property_preview: |p0, p1, p2, p3| unsafe {
            BigIntMirror::build_property_preview(p0, rt::same_bytes(p1), p2, p3)
        },
        build_object_preview: |p0, p1, p2, p3, p4, p5| unsafe {
            ValueMirror::build_object_preview(p0 as *const ValueMirror, rt::same_bytes(p1), p2, p3, p4, p5)
        },
        build_entry_preview: |p0, p1, p2, p3, p4| unsafe {
            BigIntMirror::build_entry_preview(p0, rt::same_bytes(p1), p2, p3, p4)
        },
        v8_value: |p0, p1| unsafe { ValueMirrorBase::v8_value(p0 as *const ValueMirrorBase, p1) },
        build_deep_serialized_value: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            BigIntMirror::build_deep_serialized_value(p0, p1, rt::same_bytes(p2), p3, rt::same_bytes(p4), p5, p6)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SymbolMirror {
    pub base: ValueMirrorBase,
}

impl SymbolMirror {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const SymbolMirrorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ValueMirrorBase::destroy(this as *mut ValueMirrorBase); }
}

rt::forward!(SymbolMirror as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl SymbolMirror {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, value: Local<Symbol>) -> Self {
        let mut this = Self { base: ValueMirrorBase::new(isolate, Local::<Value>::from_local_symbol(value)) };
        this.base.base.vptr = rt::table!(SYMBOL_MIRROR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn build_remote_object(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local<Context>,
        wrap_options: *const WrapOptions,
        result: *mut unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    ) {
        if matches!((*wrap_options).mode, WrapMode::Json) {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(
                    c"Object couldn't be returned by value".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
            return;
        }
        let value = ValueMirrorBase::v8_value(this as *const ValueMirrorBase, Isolate::get_current()).as_symbol();
        {
            rt::temp!(t, RemoteObjectBuilder<0>);
            rt::temp!(t_3, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_4, unique_ptr<RemoteObject, default_delete<RemoteObject>>);
            *t.p() = RemoteObject::create();
            *t_4.p() = RemoteObjectBuilder::<2>::build(RemoteObjectBuilder::<2>::set_description(
                RemoteObjectBuilder::<0>::set_type(t.live(), {
                    String16::construct_from_str(t_3.p(), *REMOTE_OBJECT_TYPE_ENUM_SYMBOL.p());
                    t_3.live()
                }),
                {
                    description_for_symbol(t_2.p(), context, value);
                    t_2.live()
                },
            ));
            unique_ptr::<RemoteObject, default_delete<RemoteObject>>::assign_move::<(), (), ()>(result, t_4.live());
        }
        DispatchResponse::success(ret);
    }

    #[inline]
    pub unsafe fn build_property_preview(
        this: *const Self,
        context: Local<Context>,
        name: *const String16,
        preview: *mut unique_ptr<PropertyPreview, default_delete<PropertyPreview>>,
    ) {
        let value = ValueMirrorBase::v8_value(this as *const ValueMirrorBase, Isolate::get_current()).as_symbol();
        {
            rt::temp!(t, PropertyPreviewBuilder<0>);
            rt::temp!(t_4, String16);
            rt::temp!(t_3, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_5, unique_ptr<PropertyPreview, default_delete<PropertyPreview>>);
            *t.p() = PropertyPreview::create();
            *t_5.p() = PropertyPreviewBuilder::<6>::build(PropertyPreviewBuilder::<6>::set_value(
                PropertyPreviewBuilder::<2>::set_type(PropertyPreviewBuilder::<0>::set_name(t.live(), name), {
                    String16::construct_from_str(t_4.p(), *REMOTE_OBJECT_TYPE_ENUM_SYMBOL.p());
                    t_4.live()
                }),
                {
                    abbreviate_string(
                        t_2.p(),
                        {
                            description_for_symbol(t_3.p(), context, value);
                            t_3.live()
                        },
                        AbbreviateMode::End,
                    );
                    t_2.live()
                },
            ));
            unique_ptr::<PropertyPreview, default_delete<PropertyPreview>>::assign_move::<(), (), ()>(
                preview,
                t_5.live(),
            );
        }
    }

    #[inline]
    pub unsafe fn build_entry_preview(
        this: *const Self,
        context: Local<Context>,
        name_limit: *mut i32,
        index_limit: *mut i32,
        preview: *mut unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    ) {
        let value = ValueMirrorBase::v8_value(this as *const ValueMirrorBase, Isolate::get_current()).as_symbol();
        {
            rt::temp!(t, ObjectPreviewBuilder<0>);
            rt::temp!(t_3, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_4, unique_ptr<ObjectPreview, default_delete<ObjectPreview>>);
            *t.p() = ObjectPreview::create();
            *t_4.p() = ObjectPreviewBuilder::<14>::build(ObjectPreviewBuilder::<6>::set_properties(
                ObjectPreviewBuilder::<2>::set_overflow(
                    ObjectPreviewBuilder::<2>::set_description(
                        ObjectPreviewBuilder::<0>::set_type(t.live(), {
                            String16::construct_from_str(t_3.p(), *REMOTE_OBJECT_TYPE_ENUM_SYMBOL.p());
                            t_3.live()
                        }),
                        {
                            description_for_symbol(t_2.p(), context, value);
                            t_2.live()
                        },
                    ),
                    false,
                ),
                make_unique::<
                    VectorPropertyPreview,
                    unique_ptr<VectorPropertyPreview, default_delete<VectorPropertyPreview>>,
                >(VectorPropertyPreview::new()),
            ));
            unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::assign_move::<(), (), ()>(preview, t_4.live());
        }
    }

    #[inline]
    pub unsafe fn build_deep_serialized_value(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local<Context>,
        max_depth: i32,
        additional_parameters: Local<Object>,
        duplicate_tracker: *mut V8SerializationDuplicateTracker,
        result: *mut unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
    ) {
        V8DeepSerializer::serialize_v8_value_value(
            ret,
            ValueMirrorBase::v8_value(this as *const ValueMirrorBase, Isolate::get_current()),
            context,
            max_depth,
            additional_parameters,
            duplicate_tracker,
            result,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SymbolMirrorVtable {
    pub destroy: unsafe fn(*mut SymbolMirror),
    pub delete: unsafe fn(*mut SymbolMirror),
    pub build_remote_object: unsafe fn(
        *mut DispatchResponse,
        *const SymbolMirror,
        usize,
        *const WrapOptions,
        *mut unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    ),
    pub build_property_preview: unsafe fn(
        *const SymbolMirror,
        usize,
        *const String16,
        *mut unique_ptr<PropertyPreview, default_delete<PropertyPreview>>,
    ),
    pub build_object_preview: unsafe fn(
        *const SymbolMirror,
        usize,
        bool,
        *mut i32,
        *mut i32,
        *mut unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    ),
    pub build_entry_preview: unsafe fn(
        *const SymbolMirror,
        usize,
        *mut i32,
        *mut i32,
        *mut unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    ),
    pub v8_value: unsafe fn(*const SymbolMirror, *mut Isolate) -> Local<Value>,
    pub build_deep_serialized_value: unsafe fn(
        *mut DispatchResponse,
        *const SymbolMirror,
        usize,
        i32,
        usize,
        *mut V8SerializationDuplicateTracker,
        *mut unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
    ),
}

pub static SYMBOL_MIRROR_VTABLE: rt::Const<(rt::VTable<SymbolMirrorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SymbolMirrorVtable {
        destroy: SymbolMirror::destroy,
        delete: |p0| unsafe {
            SymbolMirror::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        build_remote_object: |p0, p1, p2, p3, p4| unsafe {
            SymbolMirror::build_remote_object(p0, p1, rt::same_bytes(p2), p3, p4)
        },
        build_property_preview: |p0, p1, p2, p3| unsafe {
            SymbolMirror::build_property_preview(p0, rt::same_bytes(p1), p2, p3)
        },
        build_object_preview: |p0, p1, p2, p3, p4, p5| unsafe {
            ValueMirror::build_object_preview(p0 as *const ValueMirror, rt::same_bytes(p1), p2, p3, p4, p5)
        },
        build_entry_preview: |p0, p1, p2, p3, p4| unsafe {
            SymbolMirror::build_entry_preview(p0, rt::same_bytes(p1), p2, p3, p4)
        },
        v8_value: |p0, p1| unsafe { ValueMirrorBase::v8_value(p0 as *const ValueMirrorBase, p1) },
        build_deep_serialized_value: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            SymbolMirror::build_deep_serialized_value(p0, p1, rt::same_bytes(p2), p3, rt::same_bytes(p4), p5, p6)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationMirror {
    pub base: ValueMirrorBase,
    pub m_script_id: i32,
    pub m_line_number: i32,
    pub m_column_number: i32,
}

impl LocationMirror {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const LocationMirrorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ValueMirrorBase::destroy(this as *mut ValueMirrorBase); }
}

rt::forward!(LocationMirror as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl LocationMirror {
    #[inline]
    pub unsafe fn create(function: Local<Function>) -> unique_ptr<Self, default_delete<Self>> {
        Self::create_object(
            Local::<Object>::from_local_function(function),
            Function::script_id(Local::<Function>::arrow(&raw const function)),
            Function::get_script_line_number(Local::<Function>::arrow(&raw const function)),
            Function::get_script_column_number(Local::<Function>::arrow(&raw const function)),
        )
    }

    #[inline]
    pub unsafe fn create_for_generator(value: Local<Object>) -> unique_ptr<Self, default_delete<Self>> {
        let generator_object = GeneratorObject::cast(Local::<Value>::from_local_object(value));
        if !GeneratorObject::is_suspended(Local::<GeneratorObject>::arrow(&raw const generator_object)) {
            return Self::create(GeneratorObject::function(Local::<GeneratorObject>::arrow(
                &raw const generator_object,
            )));
        }
        let mut script = Local::<Script>::new();
        if !MaybeLocal::<Script>::to_local(
            &GeneratorObject::script(Local::<GeneratorObject>::arrow(&raw const generator_object)),
            &raw mut script,
        ) {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let suspended_location =
            GeneratorObject::suspended_location(Local::<GeneratorObject>::arrow(&raw const generator_object));
        Self::create_object(
            value,
            Script::id(Local::<Script>::arrow(&raw const script)),
            Location::get_line_number(&raw const suspended_location),
            Location::get_column_number(&raw const suspended_location),
        )
    }

    #[inline]
    pub unsafe fn build_remote_object(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local<Context>,
        wrap_options: *const WrapOptions,
        result: *mut unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    ) {
        rt::scoped!(unique_ptr<DictionaryValue, default_delete<DictionaryValue>>, location = DictionaryValue::create());
        {
            rt::temp!(t, String16);
            rt::temp!(t_2, String16);
            DictionaryValue::set_string(
                location.arrow(),
                {
                    String16::construct_from_str(t.p(), c"scriptId".as_ptr());
                    t.live()
                },
                {
                    String16::from_integer(t_2.p(), (*this).m_script_id);
                    t_2.live()
                },
            );
        }
        {
            rt::temp!(t, String16);
            DictionaryValue::set_integer(
                location.arrow(),
                {
                    String16::construct_from_str(t.p(), c"lineNumber".as_ptr());
                    t.live()
                },
                (*this).m_line_number,
            );
        }
        {
            rt::temp!(t, String16);
            DictionaryValue::set_integer(
                location.arrow(),
                {
                    String16::construct_from_str(t.p(), c"columnNumber".as_ptr());
                    t.live()
                },
                (*this).m_column_number,
            );
        }
        {
            rt::temp!(t, RemoteObjectBuilder<0>);
            rt::temp!(t_2, String16);
            rt::temp!(t_3, String16);
            rt::temp!(t_4, String16);
            rt::temp!(t_5, unique_ptr<RemoteObject, default_delete<RemoteObject>>);
            *t.p() = RemoteObject::create();
            *t_5.p() = RemoteObjectBuilder::<2>::build(RemoteObjectBuilder::<2>::set_value(
                RemoteObjectBuilder::<2>::set_description(
                    RemoteObjectBuilder::<2>::set_subtype(
                        RemoteObjectBuilder::<0>::set_type(t.live(), {
                            String16::construct_from_str(t_2.p(), *REMOTE_OBJECT_TYPE_ENUM_OBJECT.p());
                            t_2.live()
                        }),
                        {
                            String16::construct_from_str(t_3.p(), c"internal#location".as_ptr());
                            t_3.live()
                        },
                    ),
                    {
                        String16::construct_from_str(t_4.p(), c"Object".as_ptr());
                        t_4.live()
                    },
                ),
                unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::from_unique_ptr::<
                    unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
                    DictionaryValue,
                >(&raw mut location),
            ));
            unique_ptr::<RemoteObject, default_delete<RemoteObject>>::assign_move::<(), (), ()>(result, t_5.live());
        }
        DispatchResponse::success(ret);
    }

    #[inline]
    pub unsafe fn build_deep_serialized_value(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local<Context>,
        max_depth: i32,
        additional_parameters: Local<Object>,
        duplicate_tracker: *mut V8SerializationDuplicateTracker,
        result: *mut unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
    ) {
        let mut is_known = false;
        let value = ValueMirrorBase::v8_value(this as *const ValueMirrorBase, Isolate::get_current());
        unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::assign_move::<(), (), ()>(
            result,
            &mut rt::scoped(V8SerializationDuplicateTracker::link_existing_or_create(
                duplicate_tracker,
                value,
                &raw mut is_known,
            ))
            .0,
        );
        // Fail serialization if duplicate tracker Map operations threw.
        if !(*result).to_bool() {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(
                    c"exception during deep serialization".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
            return;
        }
        if is_known {
            DispatchResponse::success(ret);
            return;
        }
        {
            rt::temp!(t, String16);
            rt::temp!(t_2, String16);
            DictionaryValue::set_string(
                (*result).arrow(),
                {
                    String16::construct_from_str(t.p(), c"type".as_ptr());
                    t.live()
                },
                {
                    String16::construct_from_str(t_2.p(), *TYPE_ENUM_OBJECT.p());
                    t_2.live()
                },
            );
        }
        DispatchResponse::success(ret);
    }

    #[inline]
    pub unsafe fn create_object(
        value: Local<Object>,
        script_id: i32,
        line_number: i32,
        column_number: i32,
    ) -> unique_ptr<Self, default_delete<Self>> {
        if script_id == UnboundScript::NO_SCRIPT_ID {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        if line_number == *LINE_OFFSET_NOT_FOUND.p() || column_number == *LINE_OFFSET_NOT_FOUND.p() {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        unique_ptr::with_p(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new(value, script_id, line_number, column_number),
        ))
    }

    #[inline]
    pub unsafe fn new(value: Local<Object>, script_id: i32, line_number: i32, column_number: i32) -> Self {
        let mut this = Self {
            base: ValueMirrorBase::new(Isolate::get_current(), Local::<Value>::from_local_object(value)),
            m_script_id: script_id,
            m_line_number: line_number,
            m_column_number: column_number,
        };
        this.base.base.vptr = rt::table!(LOCATION_MIRROR_VTABLE);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationMirrorVtable {
    pub destroy: unsafe fn(*mut LocationMirror),
    pub delete: unsafe fn(*mut LocationMirror),
    pub build_remote_object: unsafe fn(
        *mut DispatchResponse,
        *const LocationMirror,
        usize,
        *const WrapOptions,
        *mut unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    ),
    pub build_property_preview: unsafe fn(
        *const LocationMirror,
        usize,
        *const String16,
        *mut unique_ptr<PropertyPreview, default_delete<PropertyPreview>>,
    ),
    pub build_object_preview: unsafe fn(
        *const LocationMirror,
        usize,
        bool,
        *mut i32,
        *mut i32,
        *mut unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    ),
    pub build_entry_preview: unsafe fn(
        *const LocationMirror,
        usize,
        *mut i32,
        *mut i32,
        *mut unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    ),
    pub v8_value: unsafe fn(*const LocationMirror, *mut Isolate) -> Local<Value>,
    pub build_deep_serialized_value: unsafe fn(
        *mut DispatchResponse,
        *const LocationMirror,
        usize,
        i32,
        usize,
        *mut V8SerializationDuplicateTracker,
        *mut unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
    ),
}

pub static LOCATION_MIRROR_VTABLE: rt::Const<(rt::VTable<LocationMirrorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LocationMirrorVtable {
        destroy: LocationMirror::destroy,
        delete: |p0| unsafe {
            LocationMirror::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        build_remote_object: |p0, p1, p2, p3, p4| unsafe {
            LocationMirror::build_remote_object(p0, p1, rt::same_bytes(p2), p3, p4)
        },
        build_property_preview: |p0, p1, p2, p3| unsafe {
            ValueMirror::build_property_preview(p0 as *const ValueMirror, rt::same_bytes(p1), p2, p3)
        },
        build_object_preview: |p0, p1, p2, p3, p4, p5| unsafe {
            ValueMirror::build_object_preview(p0 as *const ValueMirror, rt::same_bytes(p1), p2, p3, p4, p5)
        },
        build_entry_preview: |p0, p1, p2, p3, p4| unsafe {
            ValueMirror::build_entry_preview(p0 as *const ValueMirror, rt::same_bytes(p1), p2, p3, p4)
        },
        v8_value: |p0, p1| unsafe { ValueMirrorBase::v8_value(p0 as *const ValueMirrorBase, p1) },
        build_deep_serialized_value: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            LocationMirror::build_deep_serialized_value(p0, p1, rt::same_bytes(p2), p3, rt::same_bytes(p4), p5, p6)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionMirror {
    pub base: ValueMirrorBase,
}

impl FunctionMirror {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const FunctionMirrorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ValueMirrorBase::destroy(this as *mut ValueMirrorBase); }
}

rt::forward!(FunctionMirror as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl FunctionMirror {
    #[inline]
    pub unsafe fn new(value: Local<Function>) -> Self {
        let mut this =
            Self { base: ValueMirrorBase::new(Isolate::get_current(), Local::<Value>::from_local_function(value)) };
        this.base.base.vptr = rt::table!(FUNCTION_MIRROR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn build_remote_object(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local<Context>,
        wrap_options: *const WrapOptions,
        result: *mut unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    ) {
        let value = ValueMirrorBase::v8_value(this as *const ValueMirrorBase, Isolate::get_current()).as_function();
        // TODO(alph): drop this functionality.
        if matches!((*wrap_options).mode, WrapMode::Json) {
            rt::scoped!(unique_ptr<Protocol::Value, default_delete<Protocol::Value>>, protocol_value = unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::new());
            to_protocol_value_context(
                ret,
                context,
                Local::<Value>::from_local_function(value),
                &raw mut protocol_value,
            );
            let _response = rt::guard(ret);
            if !DispatchResponse::is_success(ret) {
                core::mem::forget(_response);
                return;
            }
            {
                rt::temp!(t, RemoteObjectBuilder<0>);
                rt::temp!(t_2, String16);
                rt::temp!(t_3, unique_ptr<RemoteObject, default_delete<RemoteObject>>);
                *t.p() = RemoteObject::create();
                *t_3.p() = RemoteObjectBuilder::<2>::build(RemoteObjectBuilder::<2>::set_value(
                    RemoteObjectBuilder::<0>::set_type(t.live(), {
                        String16::construct_from_str(t_2.p(), *REMOTE_OBJECT_TYPE_ENUM_FUNCTION.p());
                        t_2.live()
                    }),
                    unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::new_move(&raw mut protocol_value),
                ));
                unique_ptr::<RemoteObject, default_delete<RemoteObject>>::assign_move::<(), (), ()>(result, t_3.live());
            }
        } else {
            {
                rt::temp!(t, RemoteObjectBuilder<0>);
                rt::temp!(t_2, String16);
                rt::temp!(t_3, String16);
                rt::temp!(t_4, String16);
                rt::temp!(t_5, unique_ptr<RemoteObject, default_delete<RemoteObject>>);
                *t.p() = RemoteObject::create();
                *t_5.p() = RemoteObjectBuilder::<2>::build(RemoteObjectBuilder::<2>::set_description(
                    RemoteObjectBuilder::<2>::set_class_name(
                        RemoteObjectBuilder::<0>::set_type(t.live(), {
                            String16::construct_from_str(t_2.p(), *REMOTE_OBJECT_TYPE_ENUM_FUNCTION.p());
                            t_2.live()
                        }),
                        {
                            constructor_name_for_object(
                                t_3.p(),
                                Isolate::get_current(),
                                Local::<Object>::from_local_function(value),
                            );
                            t_3.live()
                        },
                    ),
                    {
                        description_for_function(t_4.p(), value);
                        t_4.live()
                    },
                ));
                unique_ptr::<RemoteObject, default_delete<RemoteObject>>::assign_move::<(), (), ()>(result, t_5.live());
            }
        }
        DispatchResponse::success(ret);
    }

    #[inline]
    pub unsafe fn build_property_preview(
        this: *const Self,
        context: Local<Context>,
        name: *const String16,
        result: *mut unique_ptr<PropertyPreview, default_delete<PropertyPreview>>,
    ) {
        {
            rt::temp!(t, PropertyPreviewBuilder<0>);
            rt::temp!(t_2, String16);
            rt::temp!(t_3, String16);
            rt::temp!(t_4, unique_ptr<PropertyPreview, default_delete<PropertyPreview>>);
            *t.p() = PropertyPreview::create();
            *t_4.p() = PropertyPreviewBuilder::<6>::build(PropertyPreviewBuilder::<6>::set_value(
                PropertyPreviewBuilder::<2>::set_type(PropertyPreviewBuilder::<0>::set_name(t.live(), name), {
                    String16::construct_from_str(t_2.p(), *REMOTE_OBJECT_TYPE_ENUM_FUNCTION.p());
                    t_2.live()
                }),
                {
                    *t_3.p() = String16::new();
                    t_3.live()
                },
            ));
            unique_ptr::<PropertyPreview, default_delete<PropertyPreview>>::assign_move::<(), (), ()>(
                result,
                t_4.live(),
            );
        }
    }

    #[inline]
    pub unsafe fn build_entry_preview(
        this: *const Self,
        context: Local<Context>,
        name_limit: *mut i32,
        index_limit: *mut i32,
        preview: *mut unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    ) {
        let value = ValueMirrorBase::v8_value(this as *const ValueMirrorBase, Isolate::get_current()).as_function();
        {
            rt::temp!(t, ObjectPreviewBuilder<0>);
            rt::temp!(t_3, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_4, unique_ptr<ObjectPreview, default_delete<ObjectPreview>>);
            *t.p() = ObjectPreview::create();
            *t_4.p() = ObjectPreviewBuilder::<14>::build(ObjectPreviewBuilder::<6>::set_properties(
                ObjectPreviewBuilder::<2>::set_overflow(
                    ObjectPreviewBuilder::<2>::set_description(
                        ObjectPreviewBuilder::<0>::set_type(t.live(), {
                            String16::construct_from_str(t_3.p(), *REMOTE_OBJECT_TYPE_ENUM_FUNCTION.p());
                            t_3.live()
                        }),
                        {
                            description_for_function(t_2.p(), value);
                            t_2.live()
                        },
                    ),
                    false,
                ),
                make_unique::<
                    VectorPropertyPreview,
                    unique_ptr<VectorPropertyPreview, default_delete<VectorPropertyPreview>>,
                >(VectorPropertyPreview::new()),
            ));
            unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::assign_move::<(), (), ()>(preview, t_4.live());
        }
    }

    #[inline]
    pub unsafe fn build_deep_serialized_value(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local<Context>,
        max_depth: i32,
        additional_parameters: Local<Object>,
        duplicate_tracker: *mut V8SerializationDuplicateTracker,
        result: *mut unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
    ) {
        V8DeepSerializer::serialize_v8_value_value(
            ret,
            ValueMirrorBase::v8_value(this as *const ValueMirrorBase, Isolate::get_current()),
            context,
            max_depth,
            additional_parameters,
            duplicate_tracker,
            result,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionMirrorVtable {
    pub destroy: unsafe fn(*mut FunctionMirror),
    pub delete: unsafe fn(*mut FunctionMirror),
    pub build_remote_object: unsafe fn(
        *mut DispatchResponse,
        *const FunctionMirror,
        usize,
        *const WrapOptions,
        *mut unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    ),
    pub build_property_preview: unsafe fn(
        *const FunctionMirror,
        usize,
        *const String16,
        *mut unique_ptr<PropertyPreview, default_delete<PropertyPreview>>,
    ),
    pub build_object_preview: unsafe fn(
        *const FunctionMirror,
        usize,
        bool,
        *mut i32,
        *mut i32,
        *mut unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    ),
    pub build_entry_preview: unsafe fn(
        *const FunctionMirror,
        usize,
        *mut i32,
        *mut i32,
        *mut unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    ),
    pub v8_value: unsafe fn(*const FunctionMirror, *mut Isolate) -> Local<Value>,
    pub build_deep_serialized_value: unsafe fn(
        *mut DispatchResponse,
        *const FunctionMirror,
        usize,
        i32,
        usize,
        *mut V8SerializationDuplicateTracker,
        *mut unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
    ),
}

pub static FUNCTION_MIRROR_VTABLE: rt::Const<(rt::VTable<FunctionMirrorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMirrorVtable {
        destroy: FunctionMirror::destroy,
        delete: |p0| unsafe {
            FunctionMirror::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        build_remote_object: |p0, p1, p2, p3, p4| unsafe {
            FunctionMirror::build_remote_object(p0, p1, rt::same_bytes(p2), p3, p4)
        },
        build_property_preview: |p0, p1, p2, p3| unsafe {
            FunctionMirror::build_property_preview(p0, rt::same_bytes(p1), p2, p3)
        },
        build_object_preview: |p0, p1, p2, p3, p4, p5| unsafe {
            ValueMirror::build_object_preview(p0 as *const ValueMirror, rt::same_bytes(p1), p2, p3, p4, p5)
        },
        build_entry_preview: |p0, p1, p2, p3, p4| unsafe {
            FunctionMirror::build_entry_preview(p0, rt::same_bytes(p1), p2, p3, p4)
        },
        v8_value: |p0, p1| unsafe { ValueMirrorBase::v8_value(p0 as *const ValueMirrorBase, p1) },
        build_deep_serialized_value: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            FunctionMirror::build_deep_serialized_value(p0, p1, rt::same_bytes(p2), p3, rt::same_bytes(p4), p5, p6)
        },
    },
},));

pub unsafe fn is_array_like(context: Local<Context>, object: Local<Object>, length: *mut usize) -> bool {
    if Value::is_array(Local::<Object>::arrow(&raw const object) as *const Value) {
        *length = Array::length(Local::<Array>::arrow(&object.as_array())) as usize;
        return true;
    }
    if Value::is_arguments_object(Local::<Object>::arrow(&raw const object) as *const Value) {
        let isolate = Isolate::get_current();
        rt::object!(try_catch = TryCatch::construct(isolate));
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
        let mut length_descriptor = Local::<Value>::new();
        if {
            rt::temp!(t, String16);
            !MaybeLocal::<Value>::to_local(
                &Object::get_own_property_descriptor(
                    Local::<Object>::arrow(&raw const object),
                    context,
                    Local::<Name>::from_local(to_v8_string(isolate, {
                        String16::construct_from_str(t.p(), c"length".as_ptr());
                        t.live()
                    })),
                ),
                &raw mut length_descriptor,
            )
        } {
            return false;
        }
        let mut length_value = Local::<Value>::new();
        if {
            rt::temp!(t, String16);
            !Value::is_object(Local::<Value>::arrow(&raw const length_descriptor))
                || !MaybeLocal::<Value>::to_local(
                    &Object::get(
                        Local::<Object>::arrow(&length_descriptor.as_()),
                        context,
                        Local::<Value>::from_local(to_v8_string(isolate, {
                            String16::construct_from_str(t.p(), c"value".as_ptr());
                            t.live()
                        })),
                    ),
                    &raw mut length_value,
                )
                || !Value::is_uint32(Local::<Value>::arrow(&raw const length_value))
        } {
            return false;
        }
        *length = Uint32::value(Local::<Uint32>::arrow(&length_value.as_uint32())) as usize;
        return true;
    }
    false
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EntryMirror {
    pub key: unique_ptr<ValueMirror, default_delete<ValueMirror>>,
    pub value: unique_ptr<ValueMirror, default_delete<ValueMirror>>,
}

impl EntryMirror {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            key: unique_ptr::<ValueMirror, default_delete<ValueMirror>>::new_move(&raw mut (*other).key),
            value: unique_ptr::<ValueMirror, default_delete<ValueMirror>>::new_move(&raw mut (*other).value),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<ValueMirror, default_delete<ValueMirror>>::destroy::<(), (), ()>(&raw mut (*this).value);
        unique_ptr::<ValueMirror, default_delete<ValueMirror>>::destroy::<(), (), ()>(&raw mut (*this).key);
    }
}

rt::forward!(EntryMirror as NewWithZone<*mut EntryMirror, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(EntryMirror as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl EntryMirror {
    #[inline]
    pub unsafe fn get_entries(
        context: Local<Context>,
        object: Local<Object>,
        limit: usize,
        overflow: *mut bool,
        mirrors: *mut vector<Self, allocator<Self>>,
    ) -> bool {
        let isolate = Isolate::get_current();
        let mut is_key_value = false;
        let mut entries = Local::<Array>::new();
        if !MaybeLocal::<Array>::to_local(
            &Object::preview_entries(Local::<Object>::arrow(&raw const object), &raw mut is_key_value),
            &raw mut entries,
        ) {
            return false;
        }
        let mut i: u32 = 0;
        while i < Array::length(Local::<Array>::arrow(&raw const entries)) {
            'next: {
                let mut tmp = Local::<Value>::new();
                rt::scoped!(unique_ptr<ValueMirror, default_delete<ValueMirror>>, key_mirror = unique_ptr::<ValueMirror, default_delete<ValueMirror>>::new());
                if is_key_value
                    && MaybeLocal::<Value>::to_local(
                        &Object::get_u32(Local::<Array>::arrow(&raw const entries) as *mut Object, context, i),
                        &raw mut tmp,
                    )
                {
                    unique_ptr::<ValueMirror, default_delete<ValueMirror>>::assign_move::<(), (), ()>(
                        &raw mut key_mirror,
                        &mut rt::scoped(ValueMirror::create(context, tmp)).0,
                    );
                    // Creating the mirror can run JavaScript, which might terminate
                    // execution. Don't call into V8 anymore in that case, since the next
                    // V8 API call would clear the pending termination exception.
                    if Isolate::is_execution_terminating(isolate) {
                        return false;
                    }
                }
                rt::scoped!(unique_ptr<ValueMirror, default_delete<ValueMirror>>, value_mirror = unique_ptr::<ValueMirror, default_delete<ValueMirror>>::new());
                if MaybeLocal::<Value>::to_local(
                    &Object::get_u32(
                        Local::<Array>::arrow(&raw const entries) as *mut Object,
                        context,
                        if is_key_value { i + 1 } else { i },
                    ),
                    &raw mut tmp,
                ) {
                    unique_ptr::<ValueMirror, default_delete<ValueMirror>>::assign_move::<(), (), ()>(
                        &raw mut value_mirror,
                        &mut rt::scoped(ValueMirror::create(context, tmp)).0,
                    );
                    if Isolate::is_execution_terminating(isolate) {
                        return false;
                    }
                }
                if !value_mirror.to_bool() {
                    break 'next;
                }
                if vector::<Self, allocator<Self>>::size(mirrors) == limit {
                    *overflow = true;
                    return true;
                }
                vector::<Self, allocator<Self>>::emplace_back_12::<*mut Self>(
                    mirrors,
                    &mut rt::scoped(Self {
                        key: unique_ptr::<ValueMirror, default_delete<ValueMirror>>::new_move(&raw mut key_mirror),
                        value: unique_ptr::<ValueMirror, default_delete<ValueMirror>>::new_move(&raw mut value_mirror),
                    })
                    .0,
                );
            }
            i = i.wrapping_add(if is_key_value { 2i32 } else { 1i32 } as u32);
        }
        !vector::<Self, allocator<Self>>::empty(mirrors)
    }
}

impl rt::Destroy for EntryMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut EntryMirror) { EntryMirror::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreviewPropertyAccumulator {
    pub base: ValueMirrorPropertyAccumulator,
    pub m_isolate: *mut Isolate,
    pub m_blocklist: vector<String16, allocator<String16>>,
    pub m_skip_index: i32,
    pub m_name_limit: *mut i32,
    pub m_index_limit: *mut i32,
    pub m_overflow: *mut bool,
    pub m_mirrors: *mut vector<PropertyMirror, allocator<PropertyMirror>>,
}

impl PreviewPropertyAccumulator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PREVIEW_PROPERTY_ACCUMULATOR_VTABLE);
        vector::<String16, allocator<String16>>::destroy_2(&raw mut (*this).m_blocklist);
        ValueMirrorPropertyAccumulator::destroy(this as *mut ValueMirrorPropertyAccumulator);
    }

    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        blocklist: *const vector<String16, allocator<String16>>,
        skip_index: i32,
        name_limit: *mut i32,
        index_limit: *mut i32,
        overflow: *mut bool,
        mirrors: *mut vector<PropertyMirror, allocator<PropertyMirror>>,
    ) -> Self {
        let mut this = Self {
            base: ValueMirrorPropertyAccumulator::new(),
            m_isolate: isolate,
            m_blocklist: vector::<String16, allocator<String16>>::new_copy_vector_2(blocklist),
            m_skip_index: skip_index,
            m_name_limit: name_limit,
            m_index_limit: index_limit,
            m_overflow: overflow,
            m_mirrors: mirrors,
        };
        this.base.vptr = rt::table!(PREVIEW_PROPERTY_ACCUMULATOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn add(this: *mut Self, mirror: *mut PropertyMirror) -> bool {
        if (*mirror).exception.to_bool() {
            return true;
        }
        if (!(*mirror).getter.to_bool()
            || !Value::is_function(Local::<Value>::arrow(&ValueMirrorBase::v8_value(
                (*mirror).getter.arrow() as *const ValueMirrorBase,
                (*this).m_isolate,
            ))))
            && !(*mirror).value.to_bool()
        {
            return true;
        }
        if !(*mirror).is_own && !(*mirror).is_synthetic {
            return true;
        }
        if !eq_wrap_iter::<String16>(
            find_string16(
                vector::<String16, allocator<String16>>::begin_mut(&raw mut (*this).m_blocklist),
                vector::<String16, allocator<String16>>::end_mut(&raw mut (*this).m_blocklist),
                &raw const (*mirror).name,
            ),
            vector::<String16, allocator<String16>>::end_mut(&raw mut (*this).m_blocklist),
        ) {
            return true;
        }
        if (*mirror).is_index && (*this).m_skip_index > 0 {
            (*this).m_skip_index = (*this).m_skip_index.wrapping_sub(1);
            if (*this).m_skip_index > 0 {
                return true;
            }
        }
        let limit: *mut i32 = if (*mirror).is_index { (*this).m_index_limit } else { (*this).m_name_limit };
        if *limit == 0 {
            *(*this).m_overflow = true;
            return false;
        }
        *limit = (*limit).wrapping_sub(1);
        vector::<PropertyMirror, allocator<PropertyMirror>>::push_back_move_6((*this).m_mirrors, mirror);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreviewPropertyAccumulatorVtable {
    pub destroy: unsafe fn(*mut PreviewPropertyAccumulator),
    pub delete: unsafe fn(*mut PreviewPropertyAccumulator),
    pub add: unsafe fn(*mut PreviewPropertyAccumulator, *mut PropertyMirror) -> bool,
}

impl rt::Destroy for PreviewPropertyAccumulator {
    #[inline(always)]
    unsafe fn destroy(this: *mut PreviewPropertyAccumulator) { PreviewPropertyAccumulator::destroy(this) }
}

pub static PREVIEW_PROPERTY_ACCUMULATOR_VTABLE: rt::Const<(rt::VTable<PreviewPropertyAccumulatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PreviewPropertyAccumulatorVtable {
            destroy: PreviewPropertyAccumulator::destroy,
            delete: |p0| unsafe {
                PreviewPropertyAccumulator::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            add: PreviewPropertyAccumulator::add,
        },
    },));

#[cfg(not(feature = "libv8.so"))]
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
        rt::scoped!(unique_ptr<StringBuffer, default_delete<StringBuffer>>, client_subtype = V8InspectorClient::dyn_value_subtype(client_for(context), Local::<Value>::from_local_object(object)));
        if {
            let mut t = rt::room!(StringView);
            rt::temp!(t_2, String16);
            rt::temp!(t_3, String16);
            client_subtype.to_bool()
                && String16::eq(
                    {
                        to_string16(t_2.p(), {
                            t = StringBuffer::string(client_subtype.arrow());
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

pub unsafe fn get_internal_properties_for_preview(
    context: Local<Context>,
    object: Local<Object>,
    name_limit: *mut i32,
    overflow: *mut bool,
    properties: *mut vector<InternalPropertyMirror, allocator<InternalPropertyMirror>>,
) {
    rt::scoped!(vector<InternalPropertyMirror, allocator<InternalPropertyMirror>>, mirrors = vector::<InternalPropertyMirror, allocator<InternalPropertyMirror>>::new());
    ValueMirror::get_internal_properties(context, object, &raw mut mirrors);
    rt::scoped!(vector<String16, allocator<String16>>, allowlist = vector::<String16, allocator<String16>>::new());
    if Value::is_boolean_object(Local::<Object>::arrow(&raw const object) as *const Value)
        || Value::is_number_object(Local::<Object>::arrow(&raw const object) as *const Value)
        || Value::is_string_object(Local::<Object>::arrow(&raw const object) as *const Value)
        || Value::is_symbol_object(Local::<Object>::arrow(&raw const object) as *const Value)
        || Value::is_bigint_object(Local::<Object>::arrow(&raw const object) as *const Value)
    {
        vector::<String16, allocator<String16>>::emplace_back_i8_array::<19>(
            &raw mut allowlist,
            rt::literal(b"[[PrimitiveValue]]\0"),
        );
    } else if Value::is_promise(Local::<Object>::arrow(&raw const object) as *const Value) {
        vector::<String16, allocator<String16>>::emplace_back_i8_array::<17>(
            &raw mut allowlist,
            rt::literal(b"[[PromiseState]]\0"),
        );
        vector::<String16, allocator<String16>>::emplace_back_i8_array::<18>(
            &raw mut allowlist,
            rt::literal(b"[[PromiseResult]]\0"),
        );
    } else if Value::is_generator_object(Local::<Object>::arrow(&raw const object) as *const Value) {
        vector::<String16, allocator<String16>>::emplace_back_i8_array::<19>(
            &raw mut allowlist,
            rt::literal(b"[[GeneratorState]]\0"),
        );
    } else if Value::is_weak_ref(Local::<Object>::arrow(&raw const object) as *const Value) {
        vector::<String16, allocator<String16>>::emplace_back_i8_array::<18>(
            &raw mut allowlist,
            rt::literal(b"[[WeakRefTarget]]\0"),
        );
    } else if Value::is_module_namespace_object(Local::<Object>::arrow(&raw const object) as *const Value) {
        // Having it in the preview lets the front-end tell an unevaluated namespace
        // from an evaluated one without a second round trip.
        vector::<String16, allocator<String16>>::emplace_back_i8_array::<17>(
            &raw mut allowlist,
            rt::literal(b"[[ModuleStatus]]\0"),
        );
    }
    for mirror in rt::each(
        vector::<InternalPropertyMirror, allocator<InternalPropertyMirror>>::begin_mut(&raw mut mirrors).__i,
        vector::<InternalPropertyMirror, allocator<InternalPropertyMirror>>::end_mut(&raw mut mirrors).__i,
    ) {
        if eq_wrap_iter::<String16>(
            find_string16(
                vector::<String16, allocator<String16>>::begin_mut(&raw mut allowlist),
                vector::<String16, allocator<String16>>::end_mut(&raw mut allowlist),
                &raw const (*mirror).name,
            ),
            vector::<String16, allocator<String16>>::end_mut(&raw mut allowlist),
        ) {
            continue;
        }
        if *name_limit == 0 {
            *overflow = true;
            return;
        }
        *name_limit = (*name_limit).wrapping_sub(1);
        vector::<InternalPropertyMirror, allocator<InternalPropertyMirror>>::push_back_move_6(properties, mirror);
    }
}

pub unsafe fn get_private_properties_for_preview(
    context: Local<Context>,
    object: Local<Object>,
    name_limit: *mut i32,
    overflow: *mut bool,
    private_properties: *mut VectorPropertyPreview,
) {
    rt::object!(vector<PrivatePropertyMirror, allocator<PrivatePropertyMirror>>, mirrors = ValueMirror::get_private_properties(context, object, /* accessPropertiesOnly */ false));
    for mirror in rt::each(
        vector::<PrivatePropertyMirror, allocator<PrivatePropertyMirror>>::begin_mut(mirrors).__i,
        vector::<PrivatePropertyMirror, allocator<PrivatePropertyMirror>>::end_mut(mirrors).__i,
    ) {
        rt::scoped!(unique_ptr<PropertyPreview, default_delete<PropertyPreview>>, property_preview = unique_ptr::<PropertyPreview, default_delete<PropertyPreview>>::new());
        if (*mirror).value.to_bool() {
            ValueMirror::dyn_build_property_preview(
                (*mirror).value.arrow(),
                context,
                &raw const (*mirror).name,
                &raw mut property_preview,
            );
        } else {
            {
                rt::temp!(t, PropertyPreviewBuilder<0>);
                rt::temp!(t_2, String16);
                rt::temp!(t_3, unique_ptr<PropertyPreview, default_delete<PropertyPreview>>);
                *t.p() = PropertyPreview::create();
                *t_3.p() = PropertyPreviewBuilder::<6>::build(PropertyPreviewBuilder::<2>::set_type(
                    PropertyPreviewBuilder::<0>::set_name(t.live(), &raw const (*mirror).name),
                    {
                        String16::construct_from_str(t_2.p(), *TYPE_ENUM_ACCESSOR.p());
                        t_2.live()
                    },
                ));
                unique_ptr::<PropertyPreview, default_delete<PropertyPreview>>::assign_move::<(), (), ()>(
                    &raw mut property_preview,
                    t_3.live(),
                );
            }
        }
        if !property_preview.to_bool() {
            continue;
        }
        if *name_limit == 0 {
            *overflow = true;
            return;
        }
        *name_limit = (*name_limit).wrapping_sub(1);
        VectorPropertyPreview::emplace_back_10::<*mut unique_ptr<PropertyPreview, default_delete<PropertyPreview>>>(
            private_properties,
            &raw mut property_preview,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectMirror {
    pub base: ValueMirrorBase,
    pub m_description: String16,
    pub m_has_subtype: bool,
    pub m_subtype: String16,
}

impl ObjectMirror {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ObjectMirrorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        String16::destroy(&raw mut (*this).m_subtype);
        String16::destroy(&raw mut (*this).m_description);
        ValueMirrorBase::destroy(this as *mut ValueMirrorBase);
    }
}

rt::forward!(ObjectMirror as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ObjectMirror {
    #[inline]
    pub unsafe fn new(value: Local<Object>, description: *const String16) -> Self {
        let mut this = Self {
            base: ValueMirrorBase::new(Isolate::get_current(), Local::<Value>::from_local_object(value)),
            m_description: String16::new_copy(description),
            m_has_subtype: false,
            m_subtype: String16::new(),
        };
        this.base.base.vptr = rt::table!(OBJECT_MIRROR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn with_description(
        value: Local<Object>,
        subtype: *const String16,
        description: *const String16,
    ) -> Self {
        let mut this = Self {
            base: ValueMirrorBase::new(Isolate::get_current(), Local::<Value>::from_local_object(value)),
            m_description: String16::new_copy(description),
            m_has_subtype: true,
            m_subtype: String16::new_copy(subtype),
        };
        this.base.base.vptr = rt::table!(OBJECT_MIRROR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn build_remote_object(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local<Context>,
        wrap_options: *const WrapOptions,
        result: *mut unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    ) {
        let isolate = Isolate::get_current();
        if Isolate::is_execution_terminating(isolate) {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(c"Execution was terminated".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        let value = ValueMirrorBase::v8_value(this as *const ValueMirrorBase, isolate).as_();
        if matches!((*wrap_options).mode, WrapMode::Json) {
            rt::scoped!(unique_ptr<Protocol::Value, default_delete<Protocol::Value>>, protocol_value = unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::new());
            to_protocol_value_context(ret, context, Local::<Value>::from_local_object(value), &raw mut protocol_value);
            let _response = rt::guard(ret);
            if !DispatchResponse::is_success(ret) {
                core::mem::forget(_response);
                return;
            }
            {
                rt::temp!(t, RemoteObjectBuilder<0>);
                rt::temp!(t_2, String16);
                rt::temp!(t_3, unique_ptr<RemoteObject, default_delete<RemoteObject>>);
                *t.p() = RemoteObject::create();
                *t_3.p() = RemoteObjectBuilder::<2>::build(RemoteObjectBuilder::<2>::set_value(
                    RemoteObjectBuilder::<0>::set_type(t.live(), {
                        String16::construct_from_str(t_2.p(), *REMOTE_OBJECT_TYPE_ENUM_OBJECT.p());
                        t_2.live()
                    }),
                    unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::new_move(&raw mut protocol_value),
                ));
                unique_ptr::<RemoteObject, default_delete<RemoteObject>>::assign_move::<(), (), ()>(result, t_3.live());
            }
        } else {
            {
                rt::temp!(t, RemoteObjectBuilder<0>);
                rt::temp!(t_2, String16);
                rt::temp!(t_3, String16);
                rt::temp!(t_4, unique_ptr<RemoteObject, default_delete<RemoteObject>>);
                *t.p() = RemoteObject::create();
                *t_4.p() = RemoteObjectBuilder::<2>::build(RemoteObjectBuilder::<2>::set_description(
                    RemoteObjectBuilder::<2>::set_class_name(
                        RemoteObjectBuilder::<0>::set_type(t.live(), {
                            String16::construct_from_str(t_2.p(), *REMOTE_OBJECT_TYPE_ENUM_OBJECT.p());
                            t_2.live()
                        }),
                        {
                            constructor_name_for_object(t_3.p(), isolate, value);
                            t_3.live()
                        },
                    ),
                    &raw const (*this).m_description,
                ));
                unique_ptr::<RemoteObject, default_delete<RemoteObject>>::assign_move::<(), (), ()>(result, t_4.live());
            }
            if (*this).m_has_subtype {
                RemoteObject::set_subtype((*result).arrow(), &raw const (*this).m_subtype);
            }
            if matches!((*wrap_options).mode, WrapMode::Preview) {
                rt::scoped!(unique_ptr<ObjectPreview, default_delete<ObjectPreview>>, preview_value = unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::new());
                let mut name_limit: i32 = 5;
                let mut index_limit: i32 = 100;
                Self::build_object_preview(
                    this,
                    context,
                    false,
                    &raw mut name_limit,
                    &raw mut index_limit,
                    &raw mut preview_value,
                );
                if Isolate::is_execution_terminating(isolate) {
                    DispatchResponse::server_error(
                        ret,
                        &mut rt::scoped(string::with_s(
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    );
                    return;
                }
                RemoteObject::set_preview(
                    (*result).arrow(),
                    unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::new_move(&raw mut preview_value),
                );
            }
        }
        DispatchResponse::success(ret);
    }

    #[inline]
    pub unsafe fn build_object_preview(
        this: *const Self,
        context: Local<Context>,
        generate_preview_for_table: bool,
        name_limit: *mut i32,
        index_limit: *mut i32,
        result: *mut unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    ) {
        // forEntry
        Self::build_object_preview_internal(
            this,
            context,
            false,
            generate_preview_for_table,
            name_limit,
            index_limit,
            result,
        );
    }

    #[inline]
    pub unsafe fn build_entry_preview(
        this: *const Self,
        context: Local<Context>,
        name_limit: *mut i32,
        index_limit: *mut i32,
        result: *mut unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    ) {
        // forEntry
        // generatePreviewForTable
        Self::build_object_preview_internal(this, context, true, false, name_limit, index_limit, result);
    }

    #[inline]
    pub unsafe fn build_property_preview(
        this: *const Self,
        context: Local<Context>,
        name: *const String16,
        result: *mut unique_ptr<PropertyPreview, default_delete<PropertyPreview>>,
    ) {
        {
            rt::temp!(t, PropertyPreviewBuilder<0>);
            rt::temp!(t_4, String16);
            rt::temp!(t_3, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_5, unique_ptr<PropertyPreview, default_delete<PropertyPreview>>);
            *t.p() = PropertyPreview::create();
            *t_5.p() = PropertyPreviewBuilder::<6>::build(PropertyPreviewBuilder::<6>::set_value(
                PropertyPreviewBuilder::<2>::set_type(PropertyPreviewBuilder::<0>::set_name(t.live(), name), {
                    String16::construct_from_str(t_4.p(), *REMOTE_OBJECT_TYPE_ENUM_OBJECT.p());
                    t_4.live()
                }),
                {
                    abbreviate_string(
                        t_2.p(),
                        &raw const (*this).m_description,
                        if String16::eq(&raw const (*this).m_subtype, {
                            String16::construct_from_str(t_3.p(), *SUBTYPE_ENUM_REGEXP.p());
                            t_3.live()
                        }) {
                            AbbreviateMode::Middle
                        } else {
                            AbbreviateMode::End
                        },
                    );
                    t_2.live()
                },
            ));
            unique_ptr::<PropertyPreview, default_delete<PropertyPreview>>::assign_move::<(), (), ()>(
                result,
                t_5.live(),
            );
        }
        if (*this).m_has_subtype {
            PropertyPreview::set_subtype((*result).arrow(), &raw const (*this).m_subtype);
        }
    }

    #[inline]
    pub unsafe fn build_deep_serialized_value(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local<Context>,
        max_depth: i32,
        additional_parameters: Local<Object>,
        duplicate_tracker: *mut V8SerializationDuplicateTracker,
        result: *mut unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
    ) {
        V8DeepSerializer::serialize_v8_value_value(
            ret,
            ValueMirrorBase::v8_value(this as *const ValueMirrorBase, Isolate::get_current()),
            context,
            max_depth,
            additional_parameters,
            duplicate_tracker,
            result,
        );
    }

    #[inline]
    pub unsafe fn build_object_preview_internal(
        this: *const Self,
        context: Local<Context>,
        for_entry: bool,
        generate_preview_for_table: bool,
        name_limit: *mut i32,
        index_limit: *mut i32,
        result: *mut unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    ) {
        // Building the preview can run JavaScript (e.g. getters on Error objects),
        // which might terminate execution. Don't call into V8 anymore in that case,
        // since the next V8 API call would clear the pending termination exception.
        let isolate = Isolate::get_current();
        if Isolate::is_execution_terminating(isolate) {
            return;
        }
        rt::scoped!(unique_ptr<VectorPropertyPreview, default_delete<VectorPropertyPreview>>, properties = make_unique::<VectorPropertyPreview, unique_ptr<VectorPropertyPreview, default_delete<VectorPropertyPreview>>>(VectorPropertyPreview::new()));
        rt::scoped!(unique_ptr<VectorEntryPreview, default_delete<VectorEntryPreview>>, entries_preview = unique_ptr::<VectorEntryPreview, default_delete<VectorEntryPreview>>::new());
        let mut overflow = false;
        let mut value = ValueMirrorBase::v8_value(this as *const ValueMirrorBase, isolate);
        while Value::is_proxy(Local::<Value>::arrow(&raw const value)) {
            value = Proxy::get_target(Local::<Proxy>::arrow(&value.as_proxy()));
        }
        if Value::is_object(Local::<Value>::arrow(&raw const value))
            && !Value::is_proxy(Local::<Value>::arrow(&raw const value))
        {
            let object_for_preview = value.as_();
            rt::scoped!(vector<InternalPropertyMirror, allocator<InternalPropertyMirror>>, internal_properties = vector::<InternalPropertyMirror, allocator<InternalPropertyMirror>>::new());
            get_internal_properties_for_preview(
                context,
                object_for_preview,
                name_limit,
                &raw mut overflow,
                &raw mut internal_properties,
            );
            if Isolate::is_execution_terminating(isolate) {
                return;
            }
            let mut i: usize = 0;
            while i < vector::<InternalPropertyMirror, allocator<InternalPropertyMirror>>::size(
                &raw const internal_properties,
            ) {
                {
                    rt::scoped!(unique_ptr<PropertyPreview, default_delete<PropertyPreview>>, property_preview = unique_ptr::<PropertyPreview, default_delete<PropertyPreview>>::new());
                    ValueMirror::dyn_build_property_preview(
                        (*vector::<InternalPropertyMirror, allocator<InternalPropertyMirror>>::index_mut(
                            &raw mut internal_properties,
                            i,
                        ))
                        .value
                        .arrow(),
                        context,
                        &raw const (*vector::<InternalPropertyMirror, allocator<InternalPropertyMirror>>::index_mut(
                            &raw mut internal_properties,
                            i,
                        ))
                        .name,
                        &raw mut property_preview,
                    );
                    if property_preview.to_bool() {
                        VectorPropertyPreview::emplace_back_10::<
                            *mut unique_ptr<PropertyPreview, default_delete<PropertyPreview>>,
                        >(properties.arrow(), &raw mut property_preview);
                    }
                }
                i += 1;
            }
            get_private_properties_for_preview(
                context,
                object_for_preview,
                name_limit,
                &raw mut overflow,
                properties.get(),
            );
            if Isolate::is_execution_terminating(isolate) {
                return;
            }
            rt::scoped!(vector<PropertyMirror, allocator<PropertyMirror>>, mirrors = vector::<PropertyMirror, allocator<PropertyMirror>>::new());
            if get_properties_for_preview(
                context,
                object_for_preview,
                name_limit,
                index_limit,
                &raw mut overflow,
                &raw mut mirrors,
            ) {
                let mut i: usize = 0;
                while i < vector::<PropertyMirror, allocator<PropertyMirror>>::size(&raw const mirrors) {
                    {
                        rt::scoped!(unique_ptr<PropertyPreview, default_delete<PropertyPreview>>, preview = unique_ptr::<PropertyPreview, default_delete<PropertyPreview>>::new());
                        rt::scoped!(unique_ptr<ObjectPreview, default_delete<ObjectPreview>>, value_preview = unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::new());
                        if (*vector::<PropertyMirror, allocator<PropertyMirror>>::index_mut(&raw mut mirrors, i))
                            .value
                            .to_bool()
                        {
                            ValueMirror::dyn_build_property_preview(
                                (*vector::<PropertyMirror, allocator<PropertyMirror>>::index_mut(&raw mut mirrors, i))
                                    .value
                                    .arrow(),
                                context,
                                &raw const (*vector::<PropertyMirror, allocator<PropertyMirror>>::index_mut(
                                    &raw mut mirrors,
                                    i,
                                ))
                                .name,
                                &raw mut preview,
                            );
                            if generate_preview_for_table {
                                let mut table_limit: i32 = 1000;
                                ValueMirror::dyn_build_object_preview(
                                    (*vector::<PropertyMirror, allocator<PropertyMirror>>::index_mut(
                                        &raw mut mirrors,
                                        i,
                                    ))
                                    .value
                                    .arrow(),
                                    context,
                                    false,
                                    &raw mut table_limit,
                                    &raw mut table_limit,
                                    &raw mut value_preview,
                                );
                            }
                        } else {
                            {
                                rt::temp!(t, PropertyPreviewBuilder<0>);
                                rt::temp!(t_2, String16);
                                rt::temp!(t_3, unique_ptr<PropertyPreview, default_delete<PropertyPreview>>);
                                *t.p() = PropertyPreview::create();
                                *t_3.p() = PropertyPreviewBuilder::<6>::build(PropertyPreviewBuilder::<2>::set_type(
                                    PropertyPreviewBuilder::<0>::set_name(
                                        t.live(),
                                        &raw const (*vector::<PropertyMirror, allocator<PropertyMirror>>::index_mut(
                                            &raw mut mirrors,
                                            i,
                                        ))
                                        .name,
                                    ),
                                    {
                                        String16::construct_from_str(t_2.p(), *TYPE_ENUM_ACCESSOR.p());
                                        t_2.live()
                                    },
                                ));
                                unique_ptr::<PropertyPreview, default_delete<PropertyPreview>>::assign_move::<(), (), ()>(
                                    &raw mut preview,
                                    t_3.live(),
                                );
                            }
                        }
                        if value_preview.to_bool() {
                            PropertyPreview::set_value_preview(
                                preview.arrow(),
                                unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::new_move(
                                    &raw mut value_preview,
                                ),
                            );
                        }
                        VectorPropertyPreview::emplace_back_10::<
                            *mut unique_ptr<PropertyPreview, default_delete<PropertyPreview>>,
                        >(properties.arrow(), &raw mut preview);
                    }
                    i += 1;
                }
            }
            if Isolate::is_execution_terminating(isolate) {
                return;
            }
            rt::scoped!(vector<EntryMirror, allocator<EntryMirror>>, entries = vector::<EntryMirror, allocator<EntryMirror>>::new());
            if EntryMirror::get_entries(context, object_for_preview, 5, &raw mut overflow, &raw mut entries) {
                if for_entry {
                    overflow = true;
                } else {
                    unique_ptr::<VectorEntryPreview, default_delete<VectorEntryPreview>>::assign_move_vector(
                        &raw mut entries_preview,
                        &mut rt::scoped(make_unique::<
                            VectorEntryPreview,
                            unique_ptr<VectorEntryPreview, default_delete<VectorEntryPreview>>,
                        >(VectorEntryPreview::new()))
                        .0,
                    );
                    for entry in rt::each(
                        vector::<EntryMirror, allocator<EntryMirror>>::begin_mut(&raw mut entries).__i,
                        vector::<EntryMirror, allocator<EntryMirror>>::end_mut(&raw mut entries).__i,
                    ) {
                        rt::scoped!(unique_ptr<ObjectPreview, default_delete<ObjectPreview>>, value_preview = unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::new());
                        ValueMirror::dyn_build_entry_preview(
                            (*entry).value.arrow(),
                            context,
                            name_limit,
                            index_limit,
                            &raw mut value_preview,
                        );
                        if !value_preview.to_bool() {
                            continue;
                        }
                        rt::scoped!(unique_ptr<ObjectPreview, default_delete<ObjectPreview>>, key_preview = unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::new());
                        if (*entry).key.to_bool() {
                            ValueMirror::dyn_build_entry_preview(
                                (*entry).key.arrow(),
                                context,
                                name_limit,
                                index_limit,
                                &raw mut key_preview,
                            );
                            if !key_preview.to_bool() {
                                continue;
                            }
                        }
                        rt::scoped!(unique_ptr<EntryPreview, default_delete<EntryPreview>>, entry_preview = EntryPreviewBuilder::<2>::build(EntryPreviewBuilder::<0>::set_value(&mut rt::scoped(EntryPreview::create()).0, unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::new_move(&raw mut value_preview))));
                        if key_preview.to_bool() {
                            EntryPreview::set_key(
                                entry_preview.arrow(),
                                unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::new_move(
                                    &raw mut key_preview,
                                ),
                            );
                        }
                        VectorEntryPreview::emplace_back_10::<
                            *mut unique_ptr<EntryPreview, default_delete<EntryPreview>>,
                        >(entries_preview.arrow(), &raw mut entry_preview);
                    }
                }
            }
            if Isolate::is_execution_terminating(isolate) {
                return;
            }
        }
        {
            rt::temp!(t, ObjectPreviewBuilder<0>);
            rt::temp!(t_2, String16);
            rt::temp!(t_3, unique_ptr<ObjectPreview, default_delete<ObjectPreview>>);
            *t.p() = ObjectPreview::create();
            *t_3.p() = ObjectPreviewBuilder::<14>::build(ObjectPreviewBuilder::<6>::set_properties(
                ObjectPreviewBuilder::<2>::set_overflow(
                    ObjectPreviewBuilder::<2>::set_description(
                        ObjectPreviewBuilder::<0>::set_type(t.live(), {
                            String16::construct_from_str(t_2.p(), *REMOTE_OBJECT_TYPE_ENUM_OBJECT.p());
                            t_2.live()
                        }),
                        &raw const (*this).m_description,
                    ),
                    overflow,
                ),
                unique_ptr::<VectorPropertyPreview, default_delete<VectorPropertyPreview>>::new_move(
                    &raw mut properties,
                ),
            ));
            unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::assign_move::<(), (), ()>(result, t_3.live());
        }
        if (*this).m_has_subtype {
            ObjectPreview::set_subtype((*result).arrow(), &raw const (*this).m_subtype);
        }
        if entries_preview.to_bool() {
            ObjectPreview::set_entries(
                (*result).arrow(),
                unique_ptr::<VectorEntryPreview, default_delete<VectorEntryPreview>>::new_move(
                    &raw mut entries_preview,
                ),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectMirrorVtable {
    pub destroy: unsafe fn(*mut ObjectMirror),
    pub delete: unsafe fn(*mut ObjectMirror),
    pub build_remote_object: unsafe fn(
        *mut DispatchResponse,
        *const ObjectMirror,
        usize,
        *const WrapOptions,
        *mut unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    ),
    pub build_property_preview: unsafe fn(
        *const ObjectMirror,
        usize,
        *const String16,
        *mut unique_ptr<PropertyPreview, default_delete<PropertyPreview>>,
    ),
    pub build_object_preview: unsafe fn(
        *const ObjectMirror,
        usize,
        bool,
        *mut i32,
        *mut i32,
        *mut unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    ),
    pub build_entry_preview: unsafe fn(
        *const ObjectMirror,
        usize,
        *mut i32,
        *mut i32,
        *mut unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    ),
    pub v8_value: unsafe fn(*const ObjectMirror, *mut Isolate) -> Local<Value>,
    pub build_deep_serialized_value: unsafe fn(
        *mut DispatchResponse,
        *const ObjectMirror,
        usize,
        i32,
        usize,
        *mut V8SerializationDuplicateTracker,
        *mut unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
    ),
}

pub static OBJECT_MIRROR_VTABLE: rt::Const<(rt::VTable<ObjectMirrorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectMirrorVtable {
        destroy: ObjectMirror::destroy,
        delete: |p0| unsafe {
            ObjectMirror::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        build_remote_object: |p0, p1, p2, p3, p4| unsafe {
            ObjectMirror::build_remote_object(p0, p1, rt::same_bytes(p2), p3, p4)
        },
        build_property_preview: |p0, p1, p2, p3| unsafe {
            ObjectMirror::build_property_preview(p0, rt::same_bytes(p1), p2, p3)
        },
        build_object_preview: |p0, p1, p2, p3, p4, p5| unsafe {
            ObjectMirror::build_object_preview(p0, rt::same_bytes(p1), p2, p3, p4, p5)
        },
        build_entry_preview: |p0, p1, p2, p3, p4| unsafe {
            ObjectMirror::build_entry_preview(p0, rt::same_bytes(p1), p2, p3, p4)
        },
        v8_value: |p0, p1| unsafe { ValueMirrorBase::v8_value(p0 as *const ValueMirrorBase, p1) },
        build_deep_serialized_value: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            ObjectMirror::build_deep_serialized_value(p0, p1, rt::same_bytes(p2), p3, rt::same_bytes(p4), p5, p6)
        },
    },
},));

pub unsafe fn native_getter_callback(info: *const FunctionCallbackInfo<Value>) {
    let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
    let context = Isolate::get_current_context(isolate);
    let mut name = Local::<Value>::new();
    let mut object = Local::<Value>::new();
    {
        rt::object!(throw_js = DisallowJavascriptExecutionScope::construct(isolate, OnFailure::THROW_ON_FAILURE));
        let data = FunctionCallbackInfo::<Value>::data_v2(info).as_value().as_array();
        if !MaybeLocal::<Value>::to_local(
            &Object::get_u32(Local::<Array>::arrow(&raw const data) as *mut Object, context, 0),
            &raw mut name,
        ) {
            return;
        }
        if !MaybeLocal::<Value>::to_local(
            &Object::get_u32(Local::<Array>::arrow(&raw const data) as *mut Object, context, 1),
            &raw mut object,
        ) || !Value::is_object(Local::<Value>::arrow(&raw const object))
        {
            return;
        }
    }
    let mut value = Local::<Value>::new();
    if !MaybeLocal::<Value>::to_local(
        &Object::get(Local::<Object>::arrow(&object.as_()), context, name),
        &raw mut value,
    ) {
        return;
    }
    ReturnValue::<Value>::set_local::<Value>(&mut FunctionCallbackInfo::<Value>::get_return_value(info), value);
}

#[cfg(not(feature = "libv8.so"))]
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
            Some(native_getter_callback),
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

pub unsafe fn native_setter_callback(info: *const FunctionCallbackInfo<Value>) {
    if FunctionCallbackInfo::<Value>::length(info) < 1 {
        return;
    }
    let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
    let context = Isolate::get_current_context(isolate);
    let mut name = Local::<Value>::new();
    let mut object = Local::<Value>::new();
    {
        rt::object!(throw_js = DisallowJavascriptExecutionScope::construct(isolate, OnFailure::THROW_ON_FAILURE));
        let data = FunctionCallbackInfo::<Value>::data_v2(info).as_value().as_array();
        if !MaybeLocal::<Value>::to_local(
            &Object::get_u32(Local::<Array>::arrow(&raw const data) as *mut Object, context, 0),
            &raw mut name,
        ) {
            return;
        }
        if !MaybeLocal::<Value>::to_local(
            &Object::get_u32(Local::<Array>::arrow(&raw const data) as *mut Object, context, 1),
            &raw mut object,
        ) || !Value::is_object(Local::<Value>::arrow(&raw const object))
        {
            return;
        }
    }
    if !Object::set(Local::<Object>::arrow(&object.as_()), context, name, FunctionCallbackInfo::<Value>::index(info, 0))
        .is_nothing()
    {}
}

#[cfg(not(feature = "libv8.so"))]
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
            Some(native_setter_callback),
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

pub unsafe fn does_attribute_have_observable_side_effect_on_get(
    context: Local<Context>,
    object: Local<Object>,
    name: Local<Name>,
) -> bool {
    // TODO(dgozman): we should remove this, annotate more embedder properties as
    // side-effect free, and call all getters which do not produce side effects.
    if !Value::is_string(Local::<Name>::arrow(&raw const name) as *const Value) {
        return false;
    }
    let isolate = Isolate::get_current();
    if {
        rt::temp!(t, String16);
        !String::string_equals(
            Local::<String>::arrow(&name.as_string()),
            to_v8_string(isolate, {
                String16::construct_from_str(t.p(), c"body".as_ptr());
                t.live()
            }),
        )
    } {
        return false;
    }
    rt::object!(try_catch = TryCatch::construct(isolate));
    let mut request = Local::<Value>::new();
    if {
        rt::temp!(t, String16);
        MaybeLocal::<Value>::to_local(
            &Object::get_real_named_property(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
                context,
                Local::<Name>::from_local(to_v8_string(isolate, {
                    String16::construct_from_str(t.p(), c"Request".as_ptr());
                    t.live()
                })),
            ),
            &raw mut request,
        )
    } {
        if Value::is_object(Local::<Value>::arrow(&raw const request))
            && Value::instance_of(Local::<Object>::arrow(&raw const object) as *mut Value, context, request.as_())
                .from_maybe(&false)
        {
            return true;
        }
    }
    if TryCatch::has_caught(try_catch) {
        if TryCatch::has_terminated(try_catch) {
            return true;
        }
        TryCatch::reset(try_catch);
    }
    let mut response = Local::<Value>::new();
    if {
        rt::temp!(t, String16);
        MaybeLocal::<Value>::to_local(
            &Object::get_real_named_property(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
                context,
                Local::<Name>::from_local(to_v8_string(isolate, {
                    String16::construct_from_str(t.p(), c"Response".as_ptr());
                    t.live()
                })),
            ),
            &raw mut response,
        )
    } {
        if Value::is_object(Local::<Value>::arrow(&raw const response))
            && Value::instance_of(Local::<Object>::arrow(&raw const object) as *mut Value, context, response.as_())
                .from_maybe(&false)
        {
            return true;
        }
    }
    TryCatch::has_terminated(try_catch)
}

impl ValueMirror {
    pub unsafe fn destroy(this: *mut Self) { (*this).vptr = rt::table!(VALUE_MIRROR_VTABLE); }

    pub unsafe fn get_properties(
        context: Local<Context>,
        mut object: Local<Object>,
        own_properties: bool,
        accessor_properties_only: bool,
        non_indexed_properties_only: bool,
        accumulator: *mut ValueMirrorPropertyAccumulator,
    ) -> bool {
        let isolate = Isolate::get_current();
        // Don't call into V8 when execution is terminating, since that would clear
        // the pending termination exception (and PropertyIterator::Create() would
        // fail without throwing).
        if Isolate::is_execution_terminating(isolate) {
            return false;
        }
        rt::object!(try_catch = TryCatch::construct(isolate));
        let mut set = Set::make(isolate);
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
        let internal_type = v8_internal_value_type_from(context, Local::<Value>::from_local_object(object));
        if matches!(internal_type, V8InternalValueType::Scope) {
            let mut value = Local::<Value>::new();
            if {
                rt::temp!(t, String16);
                !MaybeLocal::<Value>::to_local(
                    &Object::get(
                        Local::<Object>::arrow(&raw const object),
                        context,
                        Local::<Value>::from_local(to_v8_string(isolate, {
                            String16::construct_from_str(t.p(), c"object".as_ptr());
                            t.live()
                        })),
                    ),
                    &raw mut value,
                ) || !Value::is_object(Local::<Value>::arrow(&raw const value))
            } {
                return false;
            } else {
                object = value.as_();
            }
        }
        if matches!(internal_type, V8InternalValueType::ScopeList | V8InternalValueType::PrivateMethodList) {
            if {
                rt::temp!(t, String16);
                !MaybeLocal::<Set>::to_local(
                    &Set::add(
                        Local::<Set>::arrow(&raw const set),
                        context,
                        Local::<Value>::from_local(to_v8_string(isolate, {
                            String16::construct_from_str(t.p(), c"length".as_ptr());
                            t.live()
                        })),
                    ),
                    &raw mut set,
                )
            } {
                return false;
            }
        }
        rt::scoped!(unique_ptr<PropertyIterator, default_delete<PropertyIterator>>, iterator = PropertyIterator::create(context, object, non_indexed_properties_only));
        if !iterator.to_bool() {
            check!(TryCatch::has_caught(try_catch), c"tryCatch.HasCaught()");
            return false;
        }
        while !DebugPropertyIterator::done(iterator.arrow() as *const DebugPropertyIterator) {
            let is_own = DebugPropertyIterator::is_own(iterator.arrow() as *mut DebugPropertyIterator);
            if !is_own && own_properties {
                break;
            }
            let v8_name = DebugPropertyIterator::name(iterator.arrow() as *const DebugPropertyIterator);
            let result =
                Set::has(Local::<Set>::arrow(&raw const set), context, Local::<Value>::from_local_name(v8_name));
            if result.is_nothing() {
                return false;
            }
            if Maybe::<bool>::from_just(&raw const result) {
                if !DebugPropertyIterator::advance(iterator.arrow() as *mut DebugPropertyIterator).from_maybe(&false) {
                    check!(TryCatch::has_caught(try_catch), c"tryCatch.HasCaught()");
                    return false;
                }
                continue;
            }
            if !MaybeLocal::<Set>::to_local(
                &Set::add(Local::<Set>::arrow(&raw const set), context, Local::<Value>::from_local_name(v8_name)),
                &raw mut set,
            ) {
                return false;
            }
            rt::scoped!(String16, name = String16::new());
            rt::scoped!(unique_ptr<Self, default_delete<Self>>, symbol_mirror = unique_ptr::<Self, default_delete<Self>>::new());
            if Value::is_string(Local::<Name>::arrow(&raw const v8_name) as *const Value) {
                {
                    rt::temp!(t, String16);
                    to_protocol_string(t.p(), isolate, v8_name.as_string());
                    String16::assign_move(&raw mut name, t.live());
                }
            } else {
                let symbol = v8_name.as_symbol();
                {
                    rt::temp!(t, String16);
                    description_for_symbol(t.p(), context, symbol);
                    String16::assign_move(&raw mut name, t.live());
                }
                unique_ptr::<Self, default_delete<Self>>::assign_move::<(), (), ()>(
                    &raw mut symbol_mirror,
                    &mut rt::scoped(Self::create(context, Local::<Value>::from_local_symbol(symbol))).0,
                );
            }
            let mut attributes: PropertyAttribute = 0;
            rt::scoped!(unique_ptr<Self, default_delete<Self>>, value_mirror = unique_ptr::<Self, default_delete<Self>>::new());
            rt::scoped!(unique_ptr<Self, default_delete<Self>>, getter_mirror = unique_ptr::<Self, default_delete<Self>>::new());
            rt::scoped!(unique_ptr<Self, default_delete<Self>>, setter_mirror = unique_ptr::<Self, default_delete<Self>>::new());
            rt::scoped!(unique_ptr<Self, default_delete<Self>>, exception_mirror = unique_ptr::<Self, default_delete<Self>>::new());
            let mut writable = false;
            let mut enumerable = false;
            let mut configurable = false;
            let mut is_accessor_property = false;
            rt::object!(try_catch_attributes = TryCatch::construct(isolate));
            if !Maybe::<u32>::to(
                &DebugPropertyIterator::attributes(iterator.arrow() as *mut DebugPropertyIterator),
                &raw mut attributes,
            ) {
                unique_ptr::<Self, default_delete<Self>>::assign_move::<(), (), ()>(
                    &raw mut exception_mirror,
                    &mut rt::scoped(Self::create(context, TryCatch::exception(try_catch_attributes))).0,
                );
            } else if DebugPropertyIterator::is_native_accessor(iterator.arrow() as *mut DebugPropertyIterator) {
                if DebugPropertyIterator::has_native_getter(iterator.arrow() as *mut DebugPropertyIterator) {
                    unique_ptr::<Self, default_delete<Self>>::assign_move::<(), (), ()>(
                        &raw mut getter_mirror,
                        &mut rt::scoped(create_native_getter(
                            context,
                            Local::<Value>::from_local_object(object),
                            v8_name,
                        ))
                        .0,
                    );
                }
                if DebugPropertyIterator::has_native_setter(iterator.arrow() as *mut DebugPropertyIterator) {
                    unique_ptr::<Self, default_delete<Self>>::assign_move::<(), (), ()>(
                        &raw mut setter_mirror,
                        &mut rt::scoped(create_native_setter(
                            context,
                            Local::<Value>::from_local_object(object),
                            v8_name,
                        ))
                        .0,
                    );
                }
                writable = (attributes & READ_ONLY) as i32 == 0;
                enumerable = (attributes & DONT_ENUM) as i32 == 0;
                configurable = (attributes & DONT_DELETE) as i32 == 0;
                is_accessor_property = getter_mirror.to_bool() || setter_mirror.to_bool();
            } else {
                rt::object!(try_catch_descriptor = TryCatch::construct(isolate));
                let mut descriptor = PropertyDescriptor::new();
                if !Maybe::<PropertyDescriptor>::to_ptr(
                    &DebugPropertyIterator::descriptor(iterator.arrow() as *mut DebugPropertyIterator),
                    &raw mut descriptor,
                ) {
                    unique_ptr::<Self, default_delete<Self>>::assign_move::<(), (), ()>(
                        &raw mut exception_mirror,
                        &mut rt::scoped(Self::create(context, TryCatch::exception(try_catch_descriptor))).0,
                    );
                } else {
                    writable = if descriptor.has_writable() { descriptor.writable() } else { false };
                    enumerable = if descriptor.has_enumerable() { descriptor.enumerable() } else { false };
                    configurable = if descriptor.has_configurable() { descriptor.configurable() } else { false };
                    if !descriptor.value.base.base.is_empty() {
                        unique_ptr::<Self, default_delete<Self>>::assign_move::<(), (), ()>(
                            &raw mut value_mirror,
                            &mut rt::scoped(Self::create(context, descriptor.value)).0,
                        );
                    }
                    let mut getter_function = Local::<Function>::new();
                    if !descriptor.get.base.base.is_empty() {
                        let get = descriptor.get;
                        unique_ptr::<Self, default_delete<Self>>::assign_move::<(), (), ()>(
                            &raw mut getter_mirror,
                            &mut rt::scoped(Self::create(context, get)).0,
                        );
                        if Value::is_function(Local::<Value>::arrow(&raw const get)) {
                            getter_function = get.as_function();
                        }
                    }
                    if !descriptor.set.base.base.is_empty() {
                        unique_ptr::<Self, default_delete<Self>>::assign_move::<(), (), ()>(
                            &raw mut setter_mirror,
                            &mut rt::scoped(Self::create(context, descriptor.set)).0,
                        );
                    }
                    is_accessor_property = getter_mirror.to_bool() || setter_mirror.to_bool();
                    if {
                        rt::temp!(t, String16);
                        String16::construct_from_str(t.p(), c"__proto__".as_ptr());
                        String16::ne(&raw const name, t.live())
                            && !getter_function.base.base.is_empty()
                            && is_builtin_getter(getter_function)
                            && !does_attribute_have_observable_side_effect_on_get(context, object, v8_name)
                    } {
                        rt::object!(try_catch_function = TryCatch::construct(isolate));
                        let mut value = Local::<Value>::new();
                        if MaybeLocal::<Value>::to_local(
                            &Object::get(
                                Local::<Object>::arrow(&raw const object),
                                context,
                                Local::<Value>::from_local_name(v8_name),
                            ),
                            &raw mut value,
                        ) {
                            if Value::is_promise(Local::<Value>::arrow(&raw const value))
                                && matches!(
                                    Promise::state(Local::<Promise>::arrow(&value.as_promise())),
                                    PromiseState::Rejected
                                )
                            {
                                Promise::mark_as_handled(Local::<Promise>::arrow(&value.as_promise()));
                            } else {
                                unique_ptr::<Self, default_delete<Self>>::assign_move::<(), (), ()>(
                                    &raw mut value_mirror,
                                    &mut rt::scoped(Self::create(context, value)).0,
                                );
                                unique_ptr::<Self, default_delete<Self>>::assign_mutrtcvoid(
                                    &raw mut setter_mirror,
                                    std::ptr::null_mut::<rt::c_void>(),
                                );
                                unique_ptr::<Self, default_delete<Self>>::assign_mutrtcvoid(
                                    &raw mut getter_mirror,
                                    std::ptr::null_mut::<rt::c_void>(),
                                );
                            }
                        }
                    }
                }
            }
            // Creating the mirrors can run JavaScript, which might terminate
            // execution. Don't call into V8 anymore in that case, since the next V8
            // API call would clear the pending termination exception.
            if Isolate::is_execution_terminating(isolate) {
                return false;
            }
            if accessor_properties_only && !is_accessor_property {
                continue;
            }
            rt::scoped!(
                PropertyMirror,
                mirror = PropertyMirror {
                    name: String16::new_copy(&raw const name),
                    writable,
                    configurable,
                    enumerable,
                    is_own,
                    is_index: DebugPropertyIterator::is_array_index(iterator.arrow() as *mut DebugPropertyIterator),
                    is_synthetic: is_accessor_property && value_mirror.to_bool(),
                    value: unique_ptr::<Self, default_delete<Self>>::new_move(&raw mut value_mirror),
                    getter: unique_ptr::<Self, default_delete<Self>>::new_move(&raw mut getter_mirror),
                    setter: unique_ptr::<Self, default_delete<Self>>::new_move(&raw mut setter_mirror),
                    symbol: unique_ptr::<Self, default_delete<Self>>::new_move(&raw mut symbol_mirror),
                    exception: unique_ptr::<Self, default_delete<Self>>::new_move(&raw mut exception_mirror)
                }
            );
            if !ValueMirrorPropertyAccumulator::add(
                accumulator,
                &mut rt::scoped(PropertyMirror::new_move(&raw mut mirror)).0,
            ) {
                return true;
            }
            if !DebugPropertyIterator::advance(iterator.arrow() as *mut DebugPropertyIterator).from_maybe(&false) {
                check!(TryCatch::has_caught(try_catch_attributes), c"tryCatchAttributes.HasCaught()");
                return false;
            }
        }
        true
    }

    pub unsafe fn get_internal_properties(
        context: Local<Context>,
        object: Local<Object>,
        mirrors: *mut vector<InternalPropertyMirror, allocator<InternalPropertyMirror>>,
    ) {
        let isolate = Isolate::get_current();
        if Isolate::is_execution_terminating(isolate) {
            return;
        }
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
        rt::object!(try_catch = TryCatch::construct(isolate));
        if Value::is_function(Local::<Object>::arrow(&raw const object) as *const Value) {
            let function = object.as_function();
            rt::scoped!(unique_ptr<LocationMirror, default_delete<LocationMirror>>, location = LocationMirror::create(function));
            if location.to_bool() {
                {
                    rt::temp!(t, InternalPropertyMirror);
                    let v = t.p();
                    String16::construct_from_str(&raw mut (*v).name, c"[[FunctionLocation]]".as_ptr());
                    (*v).value =
                        unique_ptr::<Self, default_delete<Self>>::from_unique_ptr_location_mirror(&raw mut location);
                    vector::<InternalPropertyMirror, allocator<InternalPropertyMirror>>::emplace_back_12::<
                        *mut InternalPropertyMirror,
                    >(mirrors, t.live());
                }
            }
            if Value::is_generator_function(Local::<Function>::arrow(&raw const function) as *const Value) {
                {
                    rt::temp!(t, InternalPropertyMirror);
                    let v = t.p();
                    String16::construct_from_str(&raw mut (*v).name, c"[[IsGenerator]]".as_ptr());
                    (*v).value =
                        Self::create(context, Local::<Value>::from_local_boolean(true_(Isolate::get_current())));
                    vector::<InternalPropertyMirror, allocator<InternalPropertyMirror>>::emplace_back_12::<
                        *mut InternalPropertyMirror,
                    >(mirrors, t.live());
                }
            }
        }
        if Value::is_generator_object(Local::<Object>::arrow(&raw const object) as *const Value) {
            rt::scoped!(unique_ptr<LocationMirror, default_delete<LocationMirror>>, location = LocationMirror::create_for_generator(object));
            if location.to_bool() {
                {
                    rt::temp!(t, InternalPropertyMirror);
                    let v = t.p();
                    String16::construct_from_str(&raw mut (*v).name, c"[[GeneratorLocation]]".as_ptr());
                    (*v).value =
                        unique_ptr::<Self, default_delete<Self>>::from_unique_ptr_location_mirror(&raw mut location);
                    vector::<InternalPropertyMirror, allocator<InternalPropertyMirror>>::emplace_back_12::<
                        *mut InternalPropertyMirror,
                    >(mirrors, t.live());
                }
            }
        }
        if Isolate::is_execution_terminating(isolate) {
            return;
        }
        let debugger = V8InspectorImpl::debugger(get_inspector(isolate) as *mut V8InspectorImpl);
        let mut properties = Local::<Array>::new();
        if MaybeLocal::<Array>::to_local(
            &V8Debugger::internal_properties(debugger, context, Local::<Value>::from_local_object(object)),
            &raw mut properties,
        ) {
            if Isolate::is_execution_terminating(isolate) {
                return;
            }
            let mut i: u32 = 0;
            while i < Array::length(Local::<Array>::arrow(&raw const properties)) {
                'next: {
                    if Isolate::is_execution_terminating(isolate) {
                        return;
                    }
                    let mut name = Local::<Value>::new();
                    if !MaybeLocal::<Value>::to_local(
                        &Object::get_u32(Local::<Array>::arrow(&raw const properties) as *mut Object, context, i),
                        &raw mut name,
                    ) || !Value::is_string(Local::<Value>::arrow(&raw const name))
                    {
                        TryCatch::reset(try_catch);
                        if Isolate::is_execution_terminating(isolate) {
                            return;
                        }
                        break 'next;
                    }
                    if Isolate::is_execution_terminating(isolate) {
                        return;
                    }
                    let mut value = Local::<Value>::new();
                    if !MaybeLocal::<Value>::to_local(
                        &Object::get_u32(Local::<Array>::arrow(&raw const properties) as *mut Object, context, i + 1),
                        &raw mut value,
                    ) {
                        TryCatch::reset(try_catch);
                        if Isolate::is_execution_terminating(isolate) {
                            return;
                        }
                        break 'next;
                    }
                    if Isolate::is_execution_terminating(isolate) {
                        return;
                    }
                    rt::scoped!(unique_ptr<Self, default_delete<Self>>, wrapper = Self::create(context, value));
                    // Creating the mirror can run JavaScript, which might terminate
                    // execution. Don't call into V8 anymore in that case, since the next V8
                    // API call would clear the pending termination exception.
                    if Isolate::is_execution_terminating(isolate) {
                        return;
                    }
                    if wrapper.to_bool() {
                        {
                            rt::temp!(t, InternalPropertyMirror);
                            let v = t.p();
                            to_protocol_string_with_type_check(&raw mut (*v).name, Isolate::get_current(), name);
                            (*v).value = unique_ptr::<Self, default_delete<Self>>::new_move(&raw mut wrapper);
                            vector::<InternalPropertyMirror, allocator<InternalPropertyMirror>>::emplace_back_12::<
                                *mut InternalPropertyMirror,
                            >(mirrors, t.live());
                        }
                    }
                }
                i = i.wrapping_add(2);
            }
        }
    }

    pub unsafe fn get_private_properties(
        ret: *mut vector<PrivatePropertyMirror, allocator<PrivatePropertyMirror>>,
        context: Local<Context>,
        object: Local<Object>,
        accessor_properties_only: bool,
    ) {
        rt::scoped!(vector<PrivatePropertyMirror, allocator<PrivatePropertyMirror>>, mirrors = vector::<PrivatePropertyMirror, allocator<PrivatePropertyMirror>>::new());
        let isolate = Isolate::get_current();
        if Isolate::is_execution_terminating(isolate) {
            *ret = vector::<PrivatePropertyMirror, allocator<PrivatePropertyMirror>>::new_move(&raw mut mirrors);
            return;
        }
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
        rt::object!(try_catch = TryCatch::construct(isolate));
        rt::scoped!(LocalVector<Value>, names = LocalVector::<Value>::new(isolate));
        rt::scoped!(LocalVector<Value>, values = LocalVector::<Value>::new(isolate));
        let filter = private_member_filter::PRIVATE_ACCESSORS | private_member_filter::PRIVATE_FIELDS;
        if !get_private_members(context, object, filter, &raw mut names, &raw mut values) {
            *ret = vector::<PrivatePropertyMirror, allocator<PrivatePropertyMirror>>::new_move(&raw mut mirrors);
            return;
        }
        let len = LocalVector::<Value>::size(&raw const values);
        for i in 0..len {
            let name = *LocalVector::<Value>::index(&raw mut names, i);
            let value = *LocalVector::<Value>::index(&raw mut values, i);
            rt::scoped!(unique_ptr<Self, default_delete<Self>>, value_mirror = unique_ptr::<Self, default_delete<Self>>::new());
            rt::scoped!(unique_ptr<Self, default_delete<Self>>, getter_mirror = unique_ptr::<Self, default_delete<Self>>::new());
            rt::scoped!(unique_ptr<Self, default_delete<Self>>, setter_mirror = unique_ptr::<Self, default_delete<Self>>::new());
            if AccessorPair::is_accessor_pair(value) {
                let accessors = value.as_accessor_pair();
                let getter = AccessorPair::getter(Local::<AccessorPair>::arrow(&raw const accessors));
                let setter = AccessorPair::setter(Local::<AccessorPair>::arrow(&raw const accessors));
                if !Value::is_null(Local::<Value>::arrow(&raw const getter)) {
                    unique_ptr::<Self, default_delete<Self>>::assign_move::<(), (), ()>(
                        &raw mut getter_mirror,
                        &mut rt::scoped(Self::create(context, getter)).0,
                    );
                    if Isolate::is_execution_terminating(isolate) {
                        *ret = vector::<PrivatePropertyMirror, allocator<PrivatePropertyMirror>>::new();
                        return;
                    }
                }
                if !Value::is_null(Local::<Value>::arrow(&raw const setter)) {
                    unique_ptr::<Self, default_delete<Self>>::assign_move::<(), (), ()>(
                        &raw mut setter_mirror,
                        &mut rt::scoped(Self::create(context, setter)).0,
                    );
                    if Isolate::is_execution_terminating(isolate) {
                        *ret = vector::<PrivatePropertyMirror, allocator<PrivatePropertyMirror>>::new();
                        return;
                    }
                }
            } else if accessor_properties_only {
                continue;
            } else {
                unique_ptr::<Self, default_delete<Self>>::assign_move::<(), (), ()>(
                    &raw mut value_mirror,
                    &mut rt::scoped(Self::create(context, value)).0,
                );
                if Isolate::is_execution_terminating(isolate) {
                    *ret = vector::<PrivatePropertyMirror, allocator<PrivatePropertyMirror>>::new();
                    return;
                }
            }
            // Creating the mirrors can run JavaScript, which might terminate
            // execution. Don't call into V8 anymore in that case, since the next V8
            // API call would clear the pending termination exception.
            if Isolate::is_execution_terminating(isolate) {
                *ret = vector::<PrivatePropertyMirror, allocator<PrivatePropertyMirror>>::new();
                return;
            }
            {
                rt::temp!(t, PrivatePropertyMirror);
                let v = t.p();
                to_protocol_string_with_type_check(&raw mut (*v).name, Isolate::get_current(), name);
                (*v).value = unique_ptr::<Self, default_delete<Self>>::new_move(&raw mut value_mirror);
                (*v).getter = unique_ptr::<Self, default_delete<Self>>::new_move(&raw mut getter_mirror);
                (*v).setter = unique_ptr::<Self, default_delete<Self>>::new_move(&raw mut setter_mirror);
                vector::<PrivatePropertyMirror, allocator<PrivatePropertyMirror>>::emplace_back_12::<
                    *mut PrivatePropertyMirror,
                >(&raw mut mirrors, t.live());
            }
        }
        *ret = vector::<PrivatePropertyMirror, allocator<PrivatePropertyMirror>>::new_move(&raw mut mirrors);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn client_mirror(
    context: Local<Context>,
    value: Local<Object>,
    subtype: *const String16,
) -> unique_ptr<ValueMirror, default_delete<ValueMirror>> {
    rt::scoped!(unique_ptr<StringBuffer, default_delete<StringBuffer>>, description_for_value_subtype = V8InspectorClient::dyn_description_for_value_subtype(client_for(context), context, Local::<Value>::from_local_object(value)));
    if description_for_value_subtype.to_bool() {
        return {
            let mut t = rt::room!(StringView);
            rt::temp!(t_2, String16);
            rt::temp!(t_3, unique_ptr<ObjectMirror, default_delete<ObjectMirror>>);
            to_string16(t_2.p(), {
                t = StringBuffer::string(description_for_value_subtype.arrow());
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

#[cfg(not(feature = "libv8.so"))]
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
        rt::scoped!(unique_ptr<StringBuffer, default_delete<StringBuffer>>, client_subtype = V8InspectorClient::dyn_value_subtype(client_for(context), Local::<Value>::from_local_object(object)));
        if client_subtype.to_bool() {
            rt::object!(String16, subtype = to_string16(&StringBuffer::string(client_subtype.arrow())));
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

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/inspector/value_mirror.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
