// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/value-mirror.cc, src/inspector/value-mirror.h

use crate::experimental::fuzztests::modules_fuzztest::{Destroy, New};
use crate::experimental::redline::base::json_parser::ConstructCopy;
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
use crate::include::v8_inspector::{
    StringBuffer, StringBufferVtable, StringView, V8InspectorClient, V8InspectorClientVtable,
};
use crate::include::v8_isolate::{DisallowJavascriptExecutionScope, Isolate, OnFailure};
use crate::include::v8_local_handle::{HandleScope, Local, LocalVector, MaybeLocal};
use crate::include::v8_maybe::Maybe;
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
    UniquePtrDictionaryValue, UniquePtrEntryPreview, UniquePtrEntryPreviewUniquePtrVector, UniquePtrFundamentalValue,
    UniquePtrListValue, UniquePtrLocationMirror, UniquePtrObjectMirror, UniquePtrObjectPreview,
    UniquePtrPrimitiveValueMirror, UniquePtrPropertyIterator, UniquePtrPropertyPreview,
    UniquePtrPropertyPreviewUniquePtrVector, UniquePtrRemoteObject_2, UniquePtrStringBuffer, UniquePtrStringValue,
    UniquePtrValue, UniquePtrValueMirror, allocator, default_delete, make_unique, make_unique_with_args_array,
    make_unique_with_args_local_ref, make_unique_with_args_object_i8, make_unique_with_args_object_str, shared_ptr,
};
use crate::lib::optional::{OptionalMoveBaseString16, OptionalStorageBaseString16, optional_2};
use crate::lib::string::basic_string;
use crate::lib::vector::{
    VectorEntryMirror, VectorEntryPreview, VectorInternalPropertyMirror, VectorPrivatePropertyMirror,
    VectorPropertyMirror, VectorPropertyPreview, VectorString16Allocator,
};
use crate::src::api::api::LINE_OFFSET_NOT_FOUND;
use crate::src::base::logging::{check, unreachable};
use crate::src::base::macros::bit_cast;
use crate::src::copies::lib::algorithm::find_string16;
use crate::src::copies::lib::math::signbit_f64;
use crate::src::copies::lib::memory::{
    make_unique_object_mirror, make_unique_object_mirror_string16, make_unique_primitive_value_mirror,
};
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrivatePropertyMirror {
    pub name: String16,
    pub value: UniquePtrValueMirror,
    pub getter: UniquePtrValueMirror,
    pub setter: UniquePtrValueMirror,
}

impl PrivatePropertyMirror {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        String16::construct_move(&raw mut (*this).name, &raw mut (*p1).name);
        (*this).value = UniquePtrValueMirror::new_move(&raw mut (*p1).value);
        (*this).getter = UniquePtrValueMirror::new_move(&raw mut (*p1).getter);
        (*this).setter = UniquePtrValueMirror::new_move(&raw mut (*p1).setter);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrValueMirror::destroy::<(), (), ()>(&raw mut (*this).setter);
        UniquePtrValueMirror::destroy::<(), (), ()>(&raw mut (*this).getter);
        UniquePtrValueMirror::destroy::<(), (), ()>(&raw mut (*this).value);
        String16::destroy(&raw mut (*this).name);
    }
}

impl ConstructCopy<*mut PrivatePropertyMirror, 0, (), (), (), (), (), (), (), (), (), (), 0> for PrivatePropertyMirror {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { PrivatePropertyMirror::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for PrivatePropertyMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { PrivatePropertyMirror::destroy(this) }
}

impl rt::Destroy for PrivatePropertyMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut PrivatePropertyMirror) { PrivatePropertyMirror::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalPropertyMirror {
    pub name: String16,
    pub value: UniquePtrValueMirror,
}

impl InternalPropertyMirror {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        String16::construct_move(&raw mut (*this).name, &raw mut (*p1).name);
        (*this).value = UniquePtrValueMirror::new_move(&raw mut (*p1).value);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrValueMirror::destroy::<(), (), ()>(&raw mut (*this).value);
        String16::destroy(&raw mut (*this).name);
    }
}

impl ConstructCopy<*mut InternalPropertyMirror, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for InternalPropertyMirror
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { InternalPropertyMirror::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for InternalPropertyMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { InternalPropertyMirror::destroy(this) }
}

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
    pub value: UniquePtrValueMirror,
    pub getter: UniquePtrValueMirror,
    pub setter: UniquePtrValueMirror,
    pub symbol: UniquePtrValueMirror,
    pub exception: UniquePtrValueMirror,
}

impl PropertyMirror {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        String16::construct_move(&raw mut (*this).name, &raw mut (*p1).name);
        (*this).writable = (*p1).writable;
        (*this).configurable = (*p1).configurable;
        (*this).enumerable = (*p1).enumerable;
        (*this).is_own = (*p1).is_own;
        (*this).is_index = (*p1).is_index;
        (*this).is_synthetic = (*p1).is_synthetic;
        (*this).value = UniquePtrValueMirror::new_move(&raw mut (*p1).value);
        (*this).getter = UniquePtrValueMirror::new_move(&raw mut (*p1).getter);
        (*this).setter = UniquePtrValueMirror::new_move(&raw mut (*p1).setter);
        (*this).symbol = UniquePtrValueMirror::new_move(&raw mut (*p1).symbol);
        (*this).exception = UniquePtrValueMirror::new_move(&raw mut (*p1).exception);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrValueMirror::destroy::<(), (), ()>(&raw mut (*this).exception);
        UniquePtrValueMirror::destroy::<(), (), ()>(&raw mut (*this).symbol);
        UniquePtrValueMirror::destroy::<(), (), ()>(&raw mut (*this).setter);
        UniquePtrValueMirror::destroy::<(), (), ()>(&raw mut (*this).getter);
        UniquePtrValueMirror::destroy::<(), (), ()>(&raw mut (*this).value);
        String16::destroy(&raw mut (*this).name);
    }
}

impl ConstructCopy<*mut PropertyMirror, 0, (), (), (), (), (), (), (), (), (), (), 0> for PropertyMirror {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { PropertyMirror::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for PropertyMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { PropertyMirror::destroy(this) }
}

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
    pub unsafe fn new() -> Self { Self { vptr: &raw const VALUE_MIRROR_VTABLE.0.0.slots as *const rt::Table } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMirrorPropertyAccumulator {
    pub vptr: *const rt::Table,
}

impl ValueMirrorPropertyAccumulator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMirrorPropertyAccumulatorVtable {
    pub destroy: unsafe fn(*mut ValueMirrorPropertyAccumulator),
    pub delete: unsafe fn(*mut ValueMirrorPropertyAccumulator),
    pub add: unsafe fn(*mut ValueMirrorPropertyAccumulator, *mut PropertyMirror) -> bool,
}

impl ValueMirror {
    #[inline]
    pub unsafe fn build_property_preview(
        this: *const Self,
        context: Local<Context>,
        name: *const String16,
        p3: *mut UniquePtrPropertyPreview,
    ) {
    }

    #[inline]
    pub unsafe fn build_object_preview(
        this: *const Self,
        context: Local<Context>,
        generate_preview_for_table: bool,
        name_limit: *mut i32,
        index_limit: *mut i32,
        p5: *mut UniquePtrObjectPreview,
    ) {
    }

    #[inline]
    pub unsafe fn build_entry_preview(
        this: *const Self,
        context: Local<Context>,
        name_limit: *mut i32,
        index_limit: *mut i32,
        p4: *mut UniquePtrObjectPreview,
    ) {
    }
}

impl ValueMirrorPropertyAccumulator {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const VALUE_MIRROR_PROPERTY_ACCUMULATOR_VTABLE.0.0.slots as *const rt::Table }
    }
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
    pub build_remote_object:
        unsafe fn(*mut DispatchResponse, *const ValueMirror, usize, *const WrapOptions, *mut UniquePtrRemoteObject_2),
    pub build_property_preview: unsafe fn(*const ValueMirror, usize, *const String16, *mut UniquePtrPropertyPreview),
    pub build_object_preview:
        unsafe fn(*const ValueMirror, usize, bool, *mut i32, *mut i32, *mut UniquePtrObjectPreview),
    pub build_entry_preview: unsafe fn(*const ValueMirror, usize, *mut i32, *mut i32, *mut UniquePtrObjectPreview),
    pub v8_value: unsafe fn(*const ValueMirror, *mut Isolate) -> Local<Value>,
    pub build_deep_serialized_value: unsafe fn(
        *mut DispatchResponse,
        *const ValueMirror,
        usize,
        i32,
        usize,
        *mut V8SerializationDuplicateTracker,
        *mut UniquePtrDictionaryValue,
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

pub const MAX_ARRAY_LENGTH: u32 = 10_000_000;

pub const MAX_PROTOCOL_DEPTH: i32 = 1000;

pub unsafe fn object_too_large_error(ret: *mut DispatchResponse) {
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"Object is too large to be returned by value".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        DispatchResponse::server_error(ret, t.live());
    }
}

pub unsafe fn array_to_protocol_value_impl(
    ret: *mut DispatchResponse,
    context: Local<Context>,
    array: Local<Array>,
    max_depth: i32,
    budget: *mut ProtocolValueBudget,
    result: *mut UniquePtrListValue,
) {
    let isolate = Isolate::get_current();
    let _handles = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(UniquePtrListValue, inspector_array = ListValue::create());
    let length = Array::length(Local::<Array>::arrow(&raw const array));
    if length > MAX_ARRAY_LENGTH {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(
                t.p(),
                c"Array length exceeds maximum limit".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            DispatchResponse::server_error(ret, t.live());
        }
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
        rt::scoped!(UniquePtrValue, element = UniquePtrValue::new());
        to_protocol_value_impl(ret, context, value, max_depth.wrapping_sub(1), budget, &raw mut element);
        let _response = rt::guard(ret);
        if !DispatchResponse::is_success(ret) {
            core::mem::forget(_response);
            return;
        }
        ListValue::push_value(inspector_array.arrow(), UniquePtrValue::new_move(&raw mut element));
    }
    UniquePtrListValue::assign_move::<(), ()>(result, &raw mut inspector_array);
    DispatchResponse::success(ret);
}

pub unsafe fn object_to_protocol_value_impl(
    ret: *mut DispatchResponse,
    context: Local<Context>,
    object: Local<Object>,
    max_depth: i32,
    budget: *mut ProtocolValueBudget,
    result: *mut UniquePtrDictionaryValue,
) {
    let isolate = Isolate::get_current();
    let _handles = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(UniquePtrDictionaryValue, json_object = DictionaryValue::create());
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
        rt::scoped!(UniquePtrValue, property_value = UniquePtrValue::new());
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
                UniquePtrValue::new_move(&raw mut property_value),
            );
        }
    }
    UniquePtrDictionaryValue::assign_move::<(), ()>(result, &raw mut json_object);
    DispatchResponse::success(ret);
}

pub unsafe fn to_protocol_value(double_value: f64) -> UniquePtrFundamentalValue {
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
    result: *mut UniquePtrValue,
) {
    if max_depth <= 0 {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(
                t.p(),
                c"Object reference chain is too long".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            DispatchResponse::server_error(ret, t.live());
        }
        return;
    }
    if Value::is_null(Local::<Value>::arrow(&raw const value))
        || Value::is_undefined(Local::<Value>::arrow(&raw const value))
    {
        UniquePtrValue::assign_move::<(), ()>(result, &mut rt::scoped(Protocol::Value::null()).0);
        DispatchResponse::success(ret);
        return;
    }
    if Value::is_boolean(Local::<Value>::arrow(&raw const value)) {
        UniquePtrValue::assign::<FundamentalValue, default_delete<FundamentalValue>>(
            result,
            &mut rt::scoped(FundamentalValue::create(Boolean::value(Local::<Boolean>::arrow(&value.as_boolean())))).0,
        );
        DispatchResponse::success(ret);
        return;
    }
    if Value::is_number(Local::<Value>::arrow(&raw const value)) {
        let double_value = Number::value(Local::<Number>::arrow(&value.as_number()));
        UniquePtrValue::assign::<FundamentalValue, default_delete<FundamentalValue>>(
            result,
            &mut rt::scoped(to_protocol_value(double_value)).0,
        );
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
            rt::temp!(t_2, UniquePtrStringValue);
            to_protocol_string(t.p(), Isolate::get_current(), string);
            *t_2.p() = StringValue::create(t.live());
            UniquePtrValue::assign::<StringValue, default_delete<StringValue>>(result, t_2.live());
        }
        DispatchResponse::success(ret);
        return;
    }
    if Value::is_array(Local::<Value>::arrow(&raw const value)) {
        let array = value.as_array();
        rt::scoped!(UniquePtrListValue, list_result = UniquePtrListValue::new());
        array_to_protocol_value_impl(ret, context, array, max_depth, budget, &raw mut list_result);
        let _response = rt::guard(ret);
        UniquePtrValue::assign::<ListValue, default_delete<ListValue>>(result, &raw mut list_result);
        core::mem::forget(_response);
        return;
    }
    if Value::is_object(Local::<Value>::arrow(&raw const value)) {
        let object = value.as_();
        rt::scoped!(UniquePtrDictionaryValue, dict_result = UniquePtrDictionaryValue::new());
        object_to_protocol_value_impl(ret, context, object, max_depth, budget, &raw mut dict_result);
        let _response = rt::guard(ret);
        UniquePtrValue::assign::<DictionaryValue, default_delete<DictionaryValue>>(result, &raw mut dict_result);
        core::mem::forget(_response);
        return;
    }
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"Object couldn't be returned by value".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        DispatchResponse::server_error(ret, t.live());
    }
}

pub unsafe fn array_to_protocol_value(
    ret: *mut DispatchResponse,
    context: Local<Context>,
    array: Local<Array>,
    max_depth: i32,
    result: *mut UniquePtrListValue,
) {
    let mut budget = ProtocolValueBudget::new();
    array_to_protocol_value_impl(ret, context, array, max_depth, &raw mut budget, result);
}

pub unsafe fn object_to_protocol_value(
    ret: *mut DispatchResponse,
    context: Local<Context>,
    object: Local<Object>,
    max_depth: i32,
    result: *mut UniquePtrDictionaryValue,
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
    result: *mut UniquePtrValue,
) {
    to_protocol_value_impl(ret, context, value, max_depth, budget, result);
}

pub unsafe fn to_protocol_value_context_i32(
    ret: *mut DispatchResponse,
    context: Local<Context>,
    value: Local<Value>,
    max_depth: i32,
    result: *mut UniquePtrValue,
) {
    let mut budget = ProtocolValueBudget::new();
    to_protocol_value_context_i32_protocol_value_budget(ret, context, value, max_depth, &raw mut budget, result);
}

pub unsafe fn to_protocol_value_context(
    ret: *mut DispatchResponse,
    context: Local<Context>,
    value: Local<Value>,
    result: *mut UniquePtrValue,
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
        String16::construct_copy(ret, value);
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
                    String16::construct_with_characters(t_2.p(), &raw const ellipsis, 1);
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
        String16::construct(ret);
        return;
    }
    rt::scoped!(optional_2<String16, OptionalMoveBaseString16>, stack = optional_2::<String16, OptionalMoveBaseString16>::new());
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
                optional_2::<String16, OptionalMoveBaseString16>::assign_v::<*mut String16>(&raw mut stack, t.live());
            }
        }
    }
    if TryCatch::has_terminated(try_catch) {
        String16::construct(ret);
        return;
    }
    rt::scoped!(optional_2<String16, OptionalMoveBaseString16>, message = optional_2::<String16, OptionalMoveBaseString16>::new());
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
            optional_2::<String16, OptionalMoveBaseString16>::assign_v_ref_2(&raw mut message, msg);
        }
    }
    if TryCatch::has_terminated(try_catch) {
        String16::construct(ret);
        return;
    }
    String16::construct_copy(ret, name);
    let _description = rt::guard(ret);
    if OptionalStorageBaseString16::has_value_2(&raw const message.base.base.base.base.base)
        && String16::length(optional_2::<String16, OptionalMoveBaseString16>::arrow_mut_2(&raw mut message)) > 0
    {
        {
            rt::temp!(t, String16);
            add(t.p(), c": ".as_ptr(), optional_2::<String16, OptionalMoveBaseString16>::deref_mut(&raw mut message));
            String16::add_assign(ret, t.live());
        }
    }
    if OptionalStorageBaseString16::has_value_2(&raw const stack.base.base.base.base.base)
        && String16::length(optional_2::<String16, OptionalMoveBaseString16>::arrow_mut_2(&raw mut stack)) > 0
    {
        String16::add_assign(ret, optional_2::<String16, OptionalMoveBaseString16>::deref_mut(&raw mut stack));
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
        String16::construct(ret);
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
        String16::construct_copy(t.p(), class_name);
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
    rt::object!(key = String16::construct());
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
        rt::scoped!(UniquePtrValueMirror, wrapper = ValueMirror::create(context, tmp));
        if wrapper.to_bool() {
            rt::scoped!(UniquePtrObjectPreview, preview = UniquePtrObjectPreview::new());
            let mut limit: i32 = 5;
            let object_2 = wrapper.arrow() as *const ValueMirror;
            ((**(object_2 as *const *const ValueMirrorVtable)).build_entry_preview)(
                object_2,
                rt::same_bytes(context),
                &raw mut limit,
                &raw mut limit,
                &raw mut preview,
            );
            if preview.to_bool() {
                {
                    rt::temp!(t, String16);
                    rt::temp!(t_2, String16);
                    ObjectPreview::get_description(t_2.p(), preview.arrow(), {
                        String16::construct(t.p());
                        t.live()
                    });
                    String16::assign_move(key, t_2.live());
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
                                String16::construct_copy(t.p(), key);
                                t.live()
                            },
                            b'"' as i8,
                        );
                        String16::assign_move(key, t_2.live());
                    }
                }
            }
        }
    }
    // Describing the key can terminate execution (e.g. when a side-effect check
    // fails). Don't call into V8 again in that case, since the next V8 API call
    // would clear the pending termination exception.
    rt::object!(value = String16::construct());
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
        rt::scoped!(UniquePtrValueMirror, wrapper = ValueMirror::create(context, tmp));
        if wrapper.to_bool() {
            rt::scoped!(UniquePtrObjectPreview, preview = UniquePtrObjectPreview::new());
            let mut limit: i32 = 5;
            let object_2 = wrapper.arrow() as *const ValueMirror;
            ((**(object_2 as *const *const ValueMirrorVtable)).build_entry_preview)(
                object_2,
                rt::same_bytes(context),
                &raw mut limit,
                &raw mut limit,
                &raw mut preview,
            );
            if preview.to_bool() {
                {
                    rt::temp!(t, String16);
                    rt::temp!(t_2, String16);
                    ObjectPreview::get_description(t_2.p(), preview.arrow(), {
                        String16::construct(t.p());
                        t.live()
                    });
                    String16::assign_move(value, t_2.live());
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
                                String16::construct_copy(t.p(), value);
                                t.live()
                            },
                            b'"' as i8,
                        );
                        String16::assign_move(value, t_2.live());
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
        if String16::length(key) != 0 {
            String16::add(
                t_4.p(),
                {
                    String16::add(
                        t_3.p(),
                        {
                            add(t.p(), c"{".as_ptr(), key);
                            t.live()
                        },
                        {
                            String16::construct_from_str(t_2.p(), c" => ".as_ptr());
                            t_2.live()
                        },
                    );
                    t_3.live()
                },
                value,
            );
            String16::add(ret, t_4.live(), {
                String16::construct_from_str(t_5.p(), c"}".as_ptr());
                t_5.live()
            });
        } else {
            String16::construct_copy(ret, value);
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
        String16::construct(ret);
        return;
    }
    if !Value::is_function(Local::<Value>::arrow(&raw const value)) {
        String16::construct(ret);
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
        (*this).base.vptr = &raw const VALUE_MIRROR_BASE_VTABLE.0.0.slots as *const rt::Table;
        Global::<Value>::destroy(&raw mut (*this).m_value);
        ValueMirror::destroy(this as *mut ValueMirror);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, value: Local<Value>) -> Self {
        let mut this = Self { base: ValueMirror::new(), m_value: Global::<Value>::with_isolate(isolate, value) };
        this.base.vptr = &raw const VALUE_MIRROR_BASE_VTABLE.0.0.slots as *const rt::Table;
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
        *mut UniquePtrRemoteObject_2,
    ),
    pub build_property_preview:
        unsafe fn(*const ValueMirrorBase, usize, *const String16, *mut UniquePtrPropertyPreview),
    pub build_object_preview:
        unsafe fn(*const ValueMirrorBase, usize, bool, *mut i32, *mut i32, *mut UniquePtrObjectPreview),
    pub build_entry_preview: unsafe fn(*const ValueMirrorBase, usize, *mut i32, *mut i32, *mut UniquePtrObjectPreview),
    pub v8_value: unsafe fn(*const ValueMirrorBase, *mut Isolate) -> Local<Value>,
    pub build_deep_serialized_value: unsafe fn(
        *mut DispatchResponse,
        *const ValueMirrorBase,
        usize,
        i32,
        usize,
        *mut V8SerializationDuplicateTracker,
        *mut UniquePtrDictionaryValue,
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
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        String16::destroy(&raw mut (*this).m_subtype);
        String16::destroy(&raw mut (*this).m_type);
        ValueMirrorBase::destroy(this as *mut ValueMirrorBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, value: Local<Primitive>, type_: *const String16) {
        *(this as *mut ValueMirrorBase) = ValueMirrorBase::new(isolate, Local::<Value>::from_local_primitive(value));
        (*this).base.base.vptr = &raw const PRIMITIVE_VALUE_MIRROR_VTABLE.0.0.slots as *const rt::Table;
        String16::construct_copy(&raw mut (*this).m_type, type_);
        String16::construct(&raw mut (*this).m_subtype);
    }

    #[inline]
    pub unsafe fn build_remote_object(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local<Context>,
        wrap_options: *const WrapOptions,
        result: *mut UniquePtrRemoteObject_2,
    ) {
        rt::scoped!(UniquePtrValue, protocol_value = UniquePtrValue::new());
        let value = ValueMirrorBase::v8_value(this as *const ValueMirrorBase, Isolate::get_current());
        {
            rt::temp!(t, DispatchResponse);
            to_protocol_value_context(t.p(), context, value, &raw mut protocol_value);
            t.live();
        }
        UniquePtrRemoteObject_2::assign_move::<(), ()>(
            result,
            &mut rt::scoped(RemoteObjectBuilder::<2>::build(RemoteObjectBuilder::<2>::set_value(
                RemoteObjectBuilder::<0>::set_type(
                    &mut rt::scoped(RemoteObject::create()).0,
                    &raw const (*this).m_type,
                ),
                UniquePtrValue::new_move(&raw mut protocol_value),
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
        preview: *mut UniquePtrObjectPreview,
    ) {
        let value = ValueMirrorBase::v8_value(this as *const ValueMirrorBase, Isolate::get_current());
        {
            rt::temp!(t, ObjectPreviewBuilder<0>);
            rt::temp!(t_2, String16);
            rt::temp!(t_3, UniquePtrObjectPreview);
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
                make_unique::<VectorPropertyPreview>(VectorPropertyPreview::new()),
            ));
            UniquePtrObjectPreview::assign_move::<(), ()>(preview, t_3.live());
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
        preview: *mut UniquePtrPropertyPreview,
    ) {
        let value = ValueMirrorBase::v8_value(this as *const ValueMirrorBase, Isolate::get_current());
        {
            rt::temp!(t, PropertyPreviewBuilder<0>);
            rt::temp!(t_2, String16);
            rt::temp!(t_3, String16);
            rt::temp!(t_4, UniquePtrPropertyPreview);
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
            UniquePtrPropertyPreview::assign_move::<(), ()>(preview, t_4.live());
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
        result: *mut UniquePtrDictionaryValue,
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
        *mut UniquePtrRemoteObject_2,
    ),
    pub build_property_preview:
        unsafe fn(*const PrimitiveValueMirror, usize, *const String16, *mut UniquePtrPropertyPreview),
    pub build_object_preview:
        unsafe fn(*const PrimitiveValueMirror, usize, bool, *mut i32, *mut i32, *mut UniquePtrObjectPreview),
    pub build_entry_preview:
        unsafe fn(*const PrimitiveValueMirror, usize, *mut i32, *mut i32, *mut UniquePtrObjectPreview),
    pub v8_value: unsafe fn(*const PrimitiveValueMirror, *mut Isolate) -> Local<Value>,
    pub build_deep_serialized_value: unsafe fn(
        *mut DispatchResponse,
        *const PrimitiveValueMirror,
        usize,
        i32,
        usize,
        *mut V8SerializationDuplicateTracker,
        *mut UniquePtrDictionaryValue,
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
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ValueMirrorBase::destroy(this as *mut ValueMirrorBase); }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, value: Local<Number>) -> Self {
        let mut this = Self { base: ValueMirrorBase::new(isolate, Local::<Value>::from_local_number(value)) };
        this.base.base.vptr = &raw const NUMBER_MIRROR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn build_remote_object(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local<Context>,
        wrap_options: *const WrapOptions,
        result: *mut UniquePtrRemoteObject_2,
    ) {
        let value = ValueMirrorBase::v8_value(this as *const ValueMirrorBase, Isolate::get_current()).as_number();
        let mut unserializable = false;
        rt::object!(String16, description_value = description_for_number(value, &raw mut unserializable));
        {
            rt::temp!(t, RemoteObjectBuilder<0>);
            rt::temp!(t_2, String16);
            rt::temp!(t_3, UniquePtrRemoteObject_2);
            *t.p() = RemoteObject::create();
            *t_3.p() = RemoteObjectBuilder::<2>::build(RemoteObjectBuilder::<2>::set_description(
                RemoteObjectBuilder::<0>::set_type(t.live(), {
                    String16::construct_from_str(t_2.p(), *REMOTE_OBJECT_TYPE_ENUM_NUMBER.p());
                    t_2.live()
                }),
                description_value,
            ));
            UniquePtrRemoteObject_2::assign_move::<(), ()>(result, t_3.live());
        }
        if unserializable {
            RemoteObject::set_unserializable_value((*result).arrow(), description_value);
        } else {
            RemoteObject::set_value(
                (*result).arrow(),
                UniquePtrValue::from_unique_ptr::<UniquePtrFundamentalValue, FundamentalValue>(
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
        result: *mut UniquePtrPropertyPreview,
    ) {
        let value = ValueMirrorBase::v8_value(this as *const ValueMirrorBase, Isolate::get_current()).as_number();
        let mut unserializable = false;
        {
            rt::temp!(t, PropertyPreviewBuilder<0>);
            rt::temp!(t_3, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_4, UniquePtrPropertyPreview);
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
            UniquePtrPropertyPreview::assign_move::<(), ()>(result, t_4.live());
        }
    }

    #[inline]
    pub unsafe fn build_entry_preview(
        this: *const Self,
        context: Local<Context>,
        name_limit: *mut i32,
        index_limit: *mut i32,
        preview: *mut UniquePtrObjectPreview,
    ) {
        let value = ValueMirrorBase::v8_value(this as *const ValueMirrorBase, Isolate::get_current()).as_number();
        let mut unserializable = false;
        {
            rt::temp!(t, ObjectPreviewBuilder<0>);
            rt::temp!(t_3, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_4, UniquePtrObjectPreview);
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
                make_unique::<VectorPropertyPreview>(VectorPropertyPreview::new()),
            ));
            UniquePtrObjectPreview::assign_move::<(), ()>(preview, t_4.live());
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
        result: *mut UniquePtrDictionaryValue,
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
    pub build_remote_object:
        unsafe fn(*mut DispatchResponse, *const NumberMirror, usize, *const WrapOptions, *mut UniquePtrRemoteObject_2),
    pub build_property_preview: unsafe fn(*const NumberMirror, usize, *const String16, *mut UniquePtrPropertyPreview),
    pub build_object_preview:
        unsafe fn(*const NumberMirror, usize, bool, *mut i32, *mut i32, *mut UniquePtrObjectPreview),
    pub build_entry_preview: unsafe fn(*const NumberMirror, usize, *mut i32, *mut i32, *mut UniquePtrObjectPreview),
    pub v8_value: unsafe fn(*const NumberMirror, *mut Isolate) -> Local<Value>,
    pub build_deep_serialized_value: unsafe fn(
        *mut DispatchResponse,
        *const NumberMirror,
        usize,
        i32,
        usize,
        *mut V8SerializationDuplicateTracker,
        *mut UniquePtrDictionaryValue,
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
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ValueMirrorBase::destroy(this as *mut ValueMirrorBase); }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, value: Local<BigInt>) -> Self {
        let mut this = Self { base: ValueMirrorBase::new(isolate, Local::<Value>::from_local_bigint(value)) };
        this.base.base.vptr = &raw const BIGINT_MIRROR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn build_remote_object(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local<Context>,
        wrap_options: *const WrapOptions,
        result: *mut UniquePtrRemoteObject_2,
    ) {
        let value = ValueMirrorBase::v8_value(this as *const ValueMirrorBase, Isolate::get_current()).as_bigint();
        rt::object!(String16, description = description_for_bigint(context, value));
        {
            rt::temp!(t, RemoteObjectBuilder<0>);
            rt::temp!(t_3, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_4, UniquePtrRemoteObject_2);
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
            UniquePtrRemoteObject_2::assign_move::<(), ()>(result, t_4.live());
        }
        DispatchResponse::success(ret);
    }

    #[inline]
    pub unsafe fn build_property_preview(
        this: *const Self,
        context: Local<Context>,
        name: *const String16,
        preview: *mut UniquePtrPropertyPreview,
    ) {
        let value = ValueMirrorBase::v8_value(this as *const ValueMirrorBase, Isolate::get_current()).as_bigint();
        {
            rt::temp!(t, PropertyPreviewBuilder<0>);
            rt::temp!(t_4, String16);
            rt::temp!(t_3, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_5, UniquePtrPropertyPreview);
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
            UniquePtrPropertyPreview::assign_move::<(), ()>(preview, t_5.live());
        }
    }

    #[inline]
    pub unsafe fn build_entry_preview(
        this: *const Self,
        context: Local<Context>,
        name_limit: *mut i32,
        index_limit: *mut i32,
        preview: *mut UniquePtrObjectPreview,
    ) {
        let value = ValueMirrorBase::v8_value(this as *const ValueMirrorBase, Isolate::get_current()).as_bigint();
        {
            rt::temp!(t, ObjectPreviewBuilder<0>);
            rt::temp!(t_4, String16);
            rt::temp!(t_3, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_5, UniquePtrObjectPreview);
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
                make_unique::<VectorPropertyPreview>(VectorPropertyPreview::new()),
            ));
            UniquePtrObjectPreview::assign_move::<(), ()>(preview, t_5.live());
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
        result: *mut UniquePtrDictionaryValue,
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
    pub build_remote_object:
        unsafe fn(*mut DispatchResponse, *const BigIntMirror, usize, *const WrapOptions, *mut UniquePtrRemoteObject_2),
    pub build_property_preview: unsafe fn(*const BigIntMirror, usize, *const String16, *mut UniquePtrPropertyPreview),
    pub build_object_preview:
        unsafe fn(*const BigIntMirror, usize, bool, *mut i32, *mut i32, *mut UniquePtrObjectPreview),
    pub build_entry_preview: unsafe fn(*const BigIntMirror, usize, *mut i32, *mut i32, *mut UniquePtrObjectPreview),
    pub v8_value: unsafe fn(*const BigIntMirror, *mut Isolate) -> Local<Value>,
    pub build_deep_serialized_value: unsafe fn(
        *mut DispatchResponse,
        *const BigIntMirror,
        usize,
        i32,
        usize,
        *mut V8SerializationDuplicateTracker,
        *mut UniquePtrDictionaryValue,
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
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ValueMirrorBase::destroy(this as *mut ValueMirrorBase); }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, value: Local<Symbol>) -> Self {
        let mut this = Self { base: ValueMirrorBase::new(isolate, Local::<Value>::from_local_symbol(value)) };
        this.base.base.vptr = &raw const SYMBOL_MIRROR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn build_remote_object(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local<Context>,
        wrap_options: *const WrapOptions,
        result: *mut UniquePtrRemoteObject_2,
    ) {
        if matches!((*wrap_options).mode, WrapMode::Json) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Object couldn't be returned by value".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        let value = ValueMirrorBase::v8_value(this as *const ValueMirrorBase, Isolate::get_current()).as_symbol();
        {
            rt::temp!(t, RemoteObjectBuilder<0>);
            rt::temp!(t_2, String16);
            rt::temp!(t_3, String16);
            rt::temp!(t_4, UniquePtrRemoteObject_2);
            *t.p() = RemoteObject::create();
            *t_4.p() = RemoteObjectBuilder::<2>::build(RemoteObjectBuilder::<2>::set_description(
                RemoteObjectBuilder::<0>::set_type(t.live(), {
                    String16::construct_from_str(t_2.p(), *REMOTE_OBJECT_TYPE_ENUM_SYMBOL.p());
                    t_2.live()
                }),
                {
                    description_for_symbol(t_3.p(), context, value);
                    t_3.live()
                },
            ));
            UniquePtrRemoteObject_2::assign_move::<(), ()>(result, t_4.live());
        }
        DispatchResponse::success(ret);
    }

    #[inline]
    pub unsafe fn build_property_preview(
        this: *const Self,
        context: Local<Context>,
        name: *const String16,
        preview: *mut UniquePtrPropertyPreview,
    ) {
        let value = ValueMirrorBase::v8_value(this as *const ValueMirrorBase, Isolate::get_current()).as_symbol();
        {
            rt::temp!(t, PropertyPreviewBuilder<0>);
            rt::temp!(t_4, String16);
            rt::temp!(t_3, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_5, UniquePtrPropertyPreview);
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
            UniquePtrPropertyPreview::assign_move::<(), ()>(preview, t_5.live());
        }
    }

    #[inline]
    pub unsafe fn build_entry_preview(
        this: *const Self,
        context: Local<Context>,
        name_limit: *mut i32,
        index_limit: *mut i32,
        preview: *mut UniquePtrObjectPreview,
    ) {
        let value = ValueMirrorBase::v8_value(this as *const ValueMirrorBase, Isolate::get_current()).as_symbol();
        {
            rt::temp!(t, ObjectPreviewBuilder<0>);
            rt::temp!(t_3, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_4, UniquePtrObjectPreview);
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
                make_unique::<VectorPropertyPreview>(VectorPropertyPreview::new()),
            ));
            UniquePtrObjectPreview::assign_move::<(), ()>(preview, t_4.live());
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
        result: *mut UniquePtrDictionaryValue,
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
    pub build_remote_object:
        unsafe fn(*mut DispatchResponse, *const SymbolMirror, usize, *const WrapOptions, *mut UniquePtrRemoteObject_2),
    pub build_property_preview: unsafe fn(*const SymbolMirror, usize, *const String16, *mut UniquePtrPropertyPreview),
    pub build_object_preview:
        unsafe fn(*const SymbolMirror, usize, bool, *mut i32, *mut i32, *mut UniquePtrObjectPreview),
    pub build_entry_preview: unsafe fn(*const SymbolMirror, usize, *mut i32, *mut i32, *mut UniquePtrObjectPreview),
    pub v8_value: unsafe fn(*const SymbolMirror, *mut Isolate) -> Local<Value>,
    pub build_deep_serialized_value: unsafe fn(
        *mut DispatchResponse,
        *const SymbolMirror,
        usize,
        i32,
        usize,
        *mut V8SerializationDuplicateTracker,
        *mut UniquePtrDictionaryValue,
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
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ValueMirrorBase::destroy(this as *mut ValueMirrorBase); }

    #[inline]
    pub unsafe fn create(function: Local<Function>) -> UniquePtrLocationMirror {
        Self::create_object(
            Local::<Object>::from_local_function(function),
            Function::script_id(Local::<Function>::arrow(&raw const function)),
            Function::get_script_line_number(Local::<Function>::arrow(&raw const function)),
            Function::get_script_column_number(Local::<Function>::arrow(&raw const function)),
        )
    }

    #[inline]
    pub unsafe fn create_for_generator(value: Local<Object>) -> UniquePtrLocationMirror {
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
            return UniquePtrLocationMirror::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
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
        result: *mut UniquePtrRemoteObject_2,
    ) {
        rt::scoped!(UniquePtrDictionaryValue, location = DictionaryValue::create());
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
            rt::temp!(t_5, UniquePtrRemoteObject_2);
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
                UniquePtrValue::from_unique_ptr::<UniquePtrDictionaryValue, DictionaryValue>(&raw mut location),
            ));
            UniquePtrRemoteObject_2::assign_move::<(), ()>(result, t_5.live());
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
        result: *mut UniquePtrDictionaryValue,
    ) {
        let mut is_known = false;
        let value = ValueMirrorBase::v8_value(this as *const ValueMirrorBase, Isolate::get_current());
        UniquePtrDictionaryValue::assign_move::<(), ()>(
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
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"exception during deep serialization".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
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
    ) -> UniquePtrLocationMirror {
        if script_id == UnboundScript::NO_SCRIPT_ID {
            return UniquePtrLocationMirror::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        if line_number == *LINE_OFFSET_NOT_FOUND.p() || column_number == *LINE_OFFSET_NOT_FOUND.p() {
            return UniquePtrLocationMirror::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        UniquePtrLocationMirror::with_p(rt::new_at(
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
        this.base.base.vptr = &raw const LOCATION_MIRROR_VTABLE.0.0.slots as *const rt::Table;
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
        *mut UniquePtrRemoteObject_2,
    ),
    pub build_property_preview: unsafe fn(*const LocationMirror, usize, *const String16, *mut UniquePtrPropertyPreview),
    pub build_object_preview:
        unsafe fn(*const LocationMirror, usize, bool, *mut i32, *mut i32, *mut UniquePtrObjectPreview),
    pub build_entry_preview: unsafe fn(*const LocationMirror, usize, *mut i32, *mut i32, *mut UniquePtrObjectPreview),
    pub v8_value: unsafe fn(*const LocationMirror, *mut Isolate) -> Local<Value>,
    pub build_deep_serialized_value: unsafe fn(
        *mut DispatchResponse,
        *const LocationMirror,
        usize,
        i32,
        usize,
        *mut V8SerializationDuplicateTracker,
        *mut UniquePtrDictionaryValue,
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
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ValueMirrorBase::destroy(this as *mut ValueMirrorBase); }

    #[inline]
    pub unsafe fn new(value: Local<Function>) -> Self {
        let mut this =
            Self { base: ValueMirrorBase::new(Isolate::get_current(), Local::<Value>::from_local_function(value)) };
        this.base.base.vptr = &raw const FUNCTION_MIRROR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn build_remote_object(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local<Context>,
        wrap_options: *const WrapOptions,
        result: *mut UniquePtrRemoteObject_2,
    ) {
        let value = ValueMirrorBase::v8_value(this as *const ValueMirrorBase, Isolate::get_current()).as_function();
        // TODO(alph): drop this functionality.
        if matches!((*wrap_options).mode, WrapMode::Json) {
            rt::scoped!(UniquePtrValue, protocol_value = UniquePtrValue::new());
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
                rt::temp!(t_3, UniquePtrRemoteObject_2);
                *t.p() = RemoteObject::create();
                *t_3.p() = RemoteObjectBuilder::<2>::build(RemoteObjectBuilder::<2>::set_value(
                    RemoteObjectBuilder::<0>::set_type(t.live(), {
                        String16::construct_from_str(t_2.p(), *REMOTE_OBJECT_TYPE_ENUM_FUNCTION.p());
                        t_2.live()
                    }),
                    UniquePtrValue::new_move(&raw mut protocol_value),
                ));
                UniquePtrRemoteObject_2::assign_move::<(), ()>(result, t_3.live());
            }
        } else {
            {
                rt::temp!(t, RemoteObjectBuilder<0>);
                rt::temp!(t_2, String16);
                rt::temp!(t_3, String16);
                rt::temp!(t_4, String16);
                rt::temp!(t_5, UniquePtrRemoteObject_2);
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
                UniquePtrRemoteObject_2::assign_move::<(), ()>(result, t_5.live());
            }
        }
        DispatchResponse::success(ret);
    }

    #[inline]
    pub unsafe fn build_property_preview(
        this: *const Self,
        context: Local<Context>,
        name: *const String16,
        result: *mut UniquePtrPropertyPreview,
    ) {
        {
            rt::temp!(t, PropertyPreviewBuilder<0>);
            rt::temp!(t_3, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_4, UniquePtrPropertyPreview);
            *t.p() = PropertyPreview::create();
            *t_4.p() = PropertyPreviewBuilder::<6>::build(PropertyPreviewBuilder::<6>::set_value(
                PropertyPreviewBuilder::<2>::set_type(PropertyPreviewBuilder::<0>::set_name(t.live(), name), {
                    String16::construct_from_str(t_3.p(), *REMOTE_OBJECT_TYPE_ENUM_FUNCTION.p());
                    t_3.live()
                }),
                {
                    String16::construct(t_2.p());
                    t_2.live()
                },
            ));
            UniquePtrPropertyPreview::assign_move::<(), ()>(result, t_4.live());
        }
    }

    #[inline]
    pub unsafe fn build_entry_preview(
        this: *const Self,
        context: Local<Context>,
        name_limit: *mut i32,
        index_limit: *mut i32,
        preview: *mut UniquePtrObjectPreview,
    ) {
        let value = ValueMirrorBase::v8_value(this as *const ValueMirrorBase, Isolate::get_current()).as_function();
        {
            rt::temp!(t, ObjectPreviewBuilder<0>);
            rt::temp!(t_3, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_4, UniquePtrObjectPreview);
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
                make_unique::<VectorPropertyPreview>(VectorPropertyPreview::new()),
            ));
            UniquePtrObjectPreview::assign_move::<(), ()>(preview, t_4.live());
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
        result: *mut UniquePtrDictionaryValue,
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
        *mut UniquePtrRemoteObject_2,
    ),
    pub build_property_preview: unsafe fn(*const FunctionMirror, usize, *const String16, *mut UniquePtrPropertyPreview),
    pub build_object_preview:
        unsafe fn(*const FunctionMirror, usize, bool, *mut i32, *mut i32, *mut UniquePtrObjectPreview),
    pub build_entry_preview: unsafe fn(*const FunctionMirror, usize, *mut i32, *mut i32, *mut UniquePtrObjectPreview),
    pub v8_value: unsafe fn(*const FunctionMirror, *mut Isolate) -> Local<Value>,
    pub build_deep_serialized_value: unsafe fn(
        *mut DispatchResponse,
        *const FunctionMirror,
        usize,
        i32,
        usize,
        *mut V8SerializationDuplicateTracker,
        *mut UniquePtrDictionaryValue,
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
    pub key: UniquePtrValueMirror,
    pub value: UniquePtrValueMirror,
}

impl EntryMirror {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            key: UniquePtrValueMirror::new_move(&raw mut (*p1).key),
            value: UniquePtrValueMirror::new_move(&raw mut (*p1).value),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrValueMirror::destroy::<(), (), ()>(&raw mut (*this).value);
        UniquePtrValueMirror::destroy::<(), (), ()>(&raw mut (*this).key);
    }
}

impl New<*mut EntryMirror, false, (), (), (), false> for EntryMirror {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { EntryMirror::new_move(p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for EntryMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { EntryMirror::destroy(this) }
}

impl EntryMirror {
    #[inline]
    pub unsafe fn get_entries(
        context: Local<Context>,
        object: Local<Object>,
        limit: usize,
        overflow: *mut bool,
        mirrors: *mut VectorEntryMirror,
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
                rt::scoped!(UniquePtrValueMirror, key_mirror = UniquePtrValueMirror::new());
                if is_key_value
                    && MaybeLocal::<Value>::to_local(
                        &Object::get_u32(Local::<Array>::arrow(&raw const entries) as *mut Object, context, i),
                        &raw mut tmp,
                    )
                {
                    UniquePtrValueMirror::assign_move::<(), ()>(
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
                rt::scoped!(UniquePtrValueMirror, value_mirror = UniquePtrValueMirror::new());
                if MaybeLocal::<Value>::to_local(
                    &Object::get_u32(
                        Local::<Array>::arrow(&raw const entries) as *mut Object,
                        context,
                        if is_key_value { i + 1 } else { i },
                    ),
                    &raw mut tmp,
                ) {
                    UniquePtrValueMirror::assign_move::<(), ()>(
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
                if VectorEntryMirror::size(mirrors) == limit {
                    *overflow = true;
                    return true;
                }
                VectorEntryMirror::emplace_back_move_2(
                    mirrors,
                    &mut rt::scoped(Self {
                        key: UniquePtrValueMirror::new_move(&raw mut key_mirror),
                        value: UniquePtrValueMirror::new_move(&raw mut value_mirror),
                    })
                    .0,
                );
            }
            i = i.wrapping_add(if is_key_value { 2i32 } else { 1i32 } as u32);
        }
        !VectorEntryMirror::empty(mirrors)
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
    pub m_blocklist: VectorString16Allocator,
    pub m_skip_index: i32,
    pub m_name_limit: *mut i32,
    pub m_index_limit: *mut i32,
    pub m_overflow: *mut bool,
    pub m_mirrors: *mut VectorPropertyMirror,
}

impl PreviewPropertyAccumulator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const PREVIEW_PROPERTY_ACCUMULATOR_VTABLE.0.0.slots as *const rt::Table;
        VectorString16Allocator::destroy_2(&raw mut (*this).m_blocklist);
        ValueMirrorPropertyAccumulator::destroy(this as *mut ValueMirrorPropertyAccumulator);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        blocklist: *const VectorString16Allocator,
        skip_index: i32,
        name_limit: *mut i32,
        index_limit: *mut i32,
        overflow: *mut bool,
        mirrors: *mut VectorPropertyMirror,
    ) {
        *(this as *mut ValueMirrorPropertyAccumulator) = ValueMirrorPropertyAccumulator::new();
        (*this).base.vptr = &raw const PREVIEW_PROPERTY_ACCUMULATOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).m_isolate = isolate;
        VectorString16Allocator::construct_copy_vector_3(&raw mut (*this).m_blocklist, blocklist);
        (*this).m_skip_index = skip_index;
        (*this).m_name_limit = name_limit;
        (*this).m_index_limit = index_limit;
        (*this).m_overflow = overflow;
        (*this).m_mirrors = mirrors;
    }

    #[inline]
    pub unsafe fn add(this: *mut Self, mirror: *mut PropertyMirror) -> bool {
        if (*mirror).exception.to_bool() {
            return true;
        }
        if (!(*mirror).getter.to_bool()
            || !Value::is_function(Local::<Value>::arrow(&{
                let object = (*mirror).getter.arrow() as *const ValueMirror;
                ValueMirrorBase::v8_value(object as *const ValueMirrorBase, (*this).m_isolate)
            })))
            && !(*mirror).value.to_bool()
        {
            return true;
        }
        if !(*mirror).is_own && !(*mirror).is_synthetic {
            return true;
        }
        if !eq_wrap_iter::<String16>(
            find_string16(
                VectorString16Allocator::begin(&raw mut (*this).m_blocklist),
                VectorString16Allocator::end(&raw mut (*this).m_blocklist),
                &raw const (*mirror).name,
            ),
            VectorString16Allocator::end(&raw mut (*this).m_blocklist),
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
        VectorPropertyMirror::push_back_move_move_3((*this).m_mirrors, mirror);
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

pub unsafe fn get_properties_for_preview(
    context: Local<Context>,
    object: Local<Object>,
    name_limit: *mut i32,
    index_limit: *mut i32,
    overflow: *mut bool,
    properties: *mut VectorPropertyMirror,
) -> bool {
    rt::scoped!(VectorString16Allocator, blocklist = VectorString16Allocator::new());
    let mut length: usize = 0;
    if is_array_like(context, object, &raw mut length)
        || Value::is_string_object(Local::<Object>::arrow(&raw const object) as *const Value)
    {
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"length".as_ptr());
            VectorString16Allocator::push_back_move_move_3(&raw mut blocklist, t.live());
        }
    } else if WasmValueObject::is_wasm_value_object(Local::<Value>::from_local_object(object)) {
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"type".as_ptr());
            VectorString16Allocator::push_back_move_move_3(&raw mut blocklist, t.live());
        }
    } else {
        let object_2 = client_for(context);
        rt::scoped!(
            UniquePtrStringBuffer,
            client_subtype = ((**(object_2 as *const *const V8InspectorClientVtable)).value_subtype)(
                object_2,
                rt::same_bytes(Local::<Value>::from_local_object(object))
            )
        );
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
                VectorString16Allocator::push_back_move_move_3(&raw mut blocklist, t.live());
            }
        }
    }
    if Value::is_array_buffer(Local::<Object>::arrow(&raw const object) as *const Value)
        || Value::is_shared_array_buffer(Local::<Object>::arrow(&raw const object) as *const Value)
    {
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"[[Int8Array]]".as_ptr());
            VectorString16Allocator::push_back_move_move_3(&raw mut blocklist, t.live());
        }
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"[[Uint8Array]]".as_ptr());
            VectorString16Allocator::push_back_move_move_3(&raw mut blocklist, t.live());
        }
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"[[Int16Array]]".as_ptr());
            VectorString16Allocator::push_back_move_move_3(&raw mut blocklist, t.live());
        }
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"[[Int32Array]]".as_ptr());
            VectorString16Allocator::push_back_move_move_3(&raw mut blocklist, t.live());
        }
    }
    {
        rt::temp!(t, String16);
        String16::construct_from_str(t.p(), c"constructor".as_ptr());
        VectorString16Allocator::push_back_move_move_3(&raw mut blocklist, t.live());
    }
    let skip_index: i32 = if Value::is_string_object(Local::<Object>::arrow(&raw const object) as *const Value) {
        String::length(Local::<String>::arrow(&StringObject::value_of(Local::<StringObject>::arrow(
            &object.as_string_object(),
        ))))
        .wrapping_add(1)
    } else {
        -1
    };
    rt::object!(
        accumulator = PreviewPropertyAccumulator::construct(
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
        accumulator as *mut ValueMirrorPropertyAccumulator,
    )
}

pub unsafe fn get_internal_properties_for_preview(
    context: Local<Context>,
    object: Local<Object>,
    name_limit: *mut i32,
    overflow: *mut bool,
    properties: *mut VectorInternalPropertyMirror,
) {
    rt::scoped!(VectorInternalPropertyMirror, mirrors = VectorInternalPropertyMirror::new());
    ValueMirror::get_internal_properties(context, object, &raw mut mirrors);
    rt::scoped!(VectorString16Allocator, allowlist = VectorString16Allocator::new());
    if Value::is_boolean_object(Local::<Object>::arrow(&raw const object) as *const Value)
        || Value::is_number_object(Local::<Object>::arrow(&raw const object) as *const Value)
        || Value::is_string_object(Local::<Object>::arrow(&raw const object) as *const Value)
        || Value::is_symbol_object(Local::<Object>::arrow(&raw const object) as *const Value)
        || Value::is_bigint_object(Local::<Object>::arrow(&raw const object) as *const Value)
    {
        VectorString16Allocator::emplace_back_i8_array::<19>(&raw mut allowlist, rt::literal(b"[[PrimitiveValue]]\0"));
    } else if Value::is_promise(Local::<Object>::arrow(&raw const object) as *const Value) {
        VectorString16Allocator::emplace_back_i8_array::<17>(&raw mut allowlist, rt::literal(b"[[PromiseState]]\0"));
        VectorString16Allocator::emplace_back_i8_array::<18>(&raw mut allowlist, rt::literal(b"[[PromiseResult]]\0"));
    } else if Value::is_generator_object(Local::<Object>::arrow(&raw const object) as *const Value) {
        VectorString16Allocator::emplace_back_i8_array::<19>(&raw mut allowlist, rt::literal(b"[[GeneratorState]]\0"));
    } else if Value::is_weak_ref(Local::<Object>::arrow(&raw const object) as *const Value) {
        VectorString16Allocator::emplace_back_i8_array::<18>(&raw mut allowlist, rt::literal(b"[[WeakRefTarget]]\0"));
    } else if Value::is_module_namespace_object(Local::<Object>::arrow(&raw const object) as *const Value) {
        // Having it in the preview lets the front-end tell an unevaluated namespace
        // from an evaluated one without a second round trip.
        VectorString16Allocator::emplace_back_i8_array::<17>(&raw mut allowlist, rt::literal(b"[[ModuleStatus]]\0"));
    }
    for mirror in rt::each(
        VectorInternalPropertyMirror::begin(&raw mut mirrors).__i,
        VectorInternalPropertyMirror::end(&raw mut mirrors).__i,
    ) {
        if eq_wrap_iter::<String16>(
            find_string16(
                VectorString16Allocator::begin(&raw mut allowlist),
                VectorString16Allocator::end(&raw mut allowlist),
                &raw const (*mirror).name,
            ),
            VectorString16Allocator::end(&raw mut allowlist),
        ) {
            continue;
        }
        if *name_limit == 0 {
            *overflow = true;
            return;
        }
        *name_limit = (*name_limit).wrapping_sub(1);
        VectorInternalPropertyMirror::push_back_move_move_3(properties, mirror);
    }
}

pub unsafe fn get_private_properties_for_preview(
    context: Local<Context>,
    object: Local<Object>,
    name_limit: *mut i32,
    overflow: *mut bool,
    private_properties: *mut VectorPropertyPreview,
) {
    rt::object!(
        VectorPrivatePropertyMirror,
        mirrors = ValueMirror::get_private_properties(context, object, /* accessPropertiesOnly */ false)
    );
    for mirror in
        rt::each(VectorPrivatePropertyMirror::begin(mirrors).__i, VectorPrivatePropertyMirror::end(mirrors).__i)
    {
        rt::scoped!(UniquePtrPropertyPreview, property_preview = UniquePtrPropertyPreview::new());
        if (*mirror).value.to_bool() {
            let object_2 = (*mirror).value.arrow() as *const ValueMirror;
            ((**(object_2 as *const *const ValueMirrorVtable)).build_property_preview)(
                object_2,
                rt::same_bytes(context),
                &raw const (*mirror).name,
                &raw mut property_preview,
            );
        } else {
            {
                rt::temp!(t, PropertyPreviewBuilder<0>);
                rt::temp!(t_2, String16);
                rt::temp!(t_3, UniquePtrPropertyPreview);
                *t.p() = PropertyPreview::create();
                *t_3.p() = PropertyPreviewBuilder::<6>::build(PropertyPreviewBuilder::<2>::set_type(
                    PropertyPreviewBuilder::<0>::set_name(t.live(), &raw const (*mirror).name),
                    {
                        String16::construct_from_str(t_2.p(), *TYPE_ENUM_ACCESSOR.p());
                        t_2.live()
                    },
                ));
                UniquePtrPropertyPreview::assign_move::<(), ()>(&raw mut property_preview, t_3.live());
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
        VectorPropertyPreview::emplace_back_13::<*mut UniquePtrPropertyPreview>(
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
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        String16::destroy(&raw mut (*this).m_subtype);
        String16::destroy(&raw mut (*this).m_description);
        ValueMirrorBase::destroy(this as *mut ValueMirrorBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: Local<Object>, description: *const String16) {
        *(this as *mut ValueMirrorBase) =
            ValueMirrorBase::new(Isolate::get_current(), Local::<Value>::from_local_object(value));
        (*this).base.base.vptr = &raw const OBJECT_MIRROR_VTABLE.0.0.slots as *const rt::Table;
        String16::construct_copy(&raw mut (*this).m_description, description);
        (*this).m_has_subtype = false;
        String16::construct(&raw mut (*this).m_subtype);
    }

    #[inline]
    pub unsafe fn construct_with_description(
        this: *mut Self,
        value: Local<Object>,
        subtype: *const String16,
        description: *const String16,
    ) {
        *(this as *mut ValueMirrorBase) =
            ValueMirrorBase::new(Isolate::get_current(), Local::<Value>::from_local_object(value));
        (*this).base.base.vptr = &raw const OBJECT_MIRROR_VTABLE.0.0.slots as *const rt::Table;
        String16::construct_copy(&raw mut (*this).m_description, description);
        (*this).m_has_subtype = true;
        String16::construct_copy(&raw mut (*this).m_subtype, subtype);
    }

    #[inline]
    pub unsafe fn build_remote_object(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local<Context>,
        wrap_options: *const WrapOptions,
        result: *mut UniquePtrRemoteObject_2,
    ) {
        let isolate = Isolate::get_current();
        if Isolate::is_execution_terminating(isolate) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Execution was terminated".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        let value = ValueMirrorBase::v8_value(this as *const ValueMirrorBase, isolate).as_();
        if matches!((*wrap_options).mode, WrapMode::Json) {
            rt::scoped!(UniquePtrValue, protocol_value = UniquePtrValue::new());
            to_protocol_value_context(ret, context, Local::<Value>::from_local_object(value), &raw mut protocol_value);
            let _response = rt::guard(ret);
            if !DispatchResponse::is_success(ret) {
                core::mem::forget(_response);
                return;
            }
            {
                rt::temp!(t, RemoteObjectBuilder<0>);
                rt::temp!(t_2, String16);
                rt::temp!(t_3, UniquePtrRemoteObject_2);
                *t.p() = RemoteObject::create();
                *t_3.p() = RemoteObjectBuilder::<2>::build(RemoteObjectBuilder::<2>::set_value(
                    RemoteObjectBuilder::<0>::set_type(t.live(), {
                        String16::construct_from_str(t_2.p(), *REMOTE_OBJECT_TYPE_ENUM_OBJECT.p());
                        t_2.live()
                    }),
                    UniquePtrValue::new_move(&raw mut protocol_value),
                ));
                UniquePtrRemoteObject_2::assign_move::<(), ()>(result, t_3.live());
            }
        } else {
            {
                rt::temp!(t, RemoteObjectBuilder<0>);
                rt::temp!(t_2, String16);
                rt::temp!(t_3, String16);
                rt::temp!(t_4, UniquePtrRemoteObject_2);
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
                UniquePtrRemoteObject_2::assign_move::<(), ()>(result, t_4.live());
            }
            if (*this).m_has_subtype {
                RemoteObject::set_subtype((*result).arrow(), &raw const (*this).m_subtype);
            }
            if matches!((*wrap_options).mode, WrapMode::Preview) {
                rt::scoped!(UniquePtrObjectPreview, preview_value = UniquePtrObjectPreview::new());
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
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::server_error(ret, t.live());
                    }
                    return;
                }
                RemoteObject::set_preview((*result).arrow(), UniquePtrObjectPreview::new_move(&raw mut preview_value));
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
        result: *mut UniquePtrObjectPreview,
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
        result: *mut UniquePtrObjectPreview,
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
        result: *mut UniquePtrPropertyPreview,
    ) {
        {
            rt::temp!(t, PropertyPreviewBuilder<0>);
            rt::temp!(t_4, String16);
            rt::temp!(t_3, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_5, UniquePtrPropertyPreview);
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
            UniquePtrPropertyPreview::assign_move::<(), ()>(result, t_5.live());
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
        result: *mut UniquePtrDictionaryValue,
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
        result: *mut UniquePtrObjectPreview,
    ) {
        // Building the preview can run JavaScript (e.g. getters on Error objects),
        // which might terminate execution. Don't call into V8 anymore in that case,
        // since the next V8 API call would clear the pending termination exception.
        let isolate = Isolate::get_current();
        if Isolate::is_execution_terminating(isolate) {
            return;
        }
        rt::scoped!(
            UniquePtrPropertyPreviewUniquePtrVector,
            properties = make_unique::<VectorPropertyPreview>(VectorPropertyPreview::new())
        );
        rt::scoped!(
            UniquePtrEntryPreviewUniquePtrVector,
            entries_preview = UniquePtrEntryPreviewUniquePtrVector::new()
        );
        let mut overflow = false;
        let mut value = ValueMirrorBase::v8_value(this as *const ValueMirrorBase, isolate);
        while Value::is_proxy(Local::<Value>::arrow(&raw const value)) {
            value = Proxy::get_target(Local::<Proxy>::arrow(&value.as_proxy()));
        }
        if Value::is_object(Local::<Value>::arrow(&raw const value))
            && !Value::is_proxy(Local::<Value>::arrow(&raw const value))
        {
            let object_for_preview = value.as_();
            rt::scoped!(VectorInternalPropertyMirror, internal_properties = VectorInternalPropertyMirror::new());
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
            while i < VectorInternalPropertyMirror::size(&raw const internal_properties) {
                {
                    rt::scoped!(UniquePtrPropertyPreview, property_preview = UniquePtrPropertyPreview::new());
                    let object = (*VectorInternalPropertyMirror::index(&raw mut internal_properties, i)).value.arrow()
                        as *const ValueMirror;
                    ((**(object as *const *const ValueMirrorVtable)).build_property_preview)(
                        object,
                        rt::same_bytes(context),
                        &raw const (*VectorInternalPropertyMirror::index(&raw mut internal_properties, i)).name,
                        &raw mut property_preview,
                    );
                    if property_preview.to_bool() {
                        VectorPropertyPreview::emplace_back_13::<*mut UniquePtrPropertyPreview>(
                            properties.arrow(),
                            &raw mut property_preview,
                        );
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
            rt::scoped!(VectorPropertyMirror, mirrors = VectorPropertyMirror::new());
            if get_properties_for_preview(
                context,
                object_for_preview,
                name_limit,
                index_limit,
                &raw mut overflow,
                &raw mut mirrors,
            ) {
                let mut i: usize = 0;
                while i < VectorPropertyMirror::size(&raw const mirrors) {
                    {
                        rt::scoped!(UniquePtrPropertyPreview, preview = UniquePtrPropertyPreview::new());
                        rt::scoped!(UniquePtrObjectPreview, value_preview = UniquePtrObjectPreview::new());
                        if (*VectorPropertyMirror::index(&raw mut mirrors, i)).value.to_bool() {
                            let object =
                                (*VectorPropertyMirror::index(&raw mut mirrors, i)).value.arrow() as *const ValueMirror;
                            ((**(object as *const *const ValueMirrorVtable)).build_property_preview)(
                                object,
                                rt::same_bytes(context),
                                &raw const (*VectorPropertyMirror::index(&raw mut mirrors, i)).name,
                                &raw mut preview,
                            );
                            if generate_preview_for_table {
                                let mut table_limit: i32 = 1000;
                                let object_2 = (*VectorPropertyMirror::index(&raw mut mirrors, i)).value.arrow()
                                    as *const ValueMirror;
                                ((**(object_2 as *const *const ValueMirrorVtable)).build_object_preview)(
                                    object_2,
                                    rt::same_bytes(context),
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
                                rt::temp!(t_3, UniquePtrPropertyPreview);
                                *t.p() = PropertyPreview::create();
                                *t_3.p() = PropertyPreviewBuilder::<6>::build(PropertyPreviewBuilder::<2>::set_type(
                                    PropertyPreviewBuilder::<0>::set_name(
                                        t.live(),
                                        &raw const (*VectorPropertyMirror::index(&raw mut mirrors, i)).name,
                                    ),
                                    {
                                        String16::construct_from_str(t_2.p(), *TYPE_ENUM_ACCESSOR.p());
                                        t_2.live()
                                    },
                                ));
                                UniquePtrPropertyPreview::assign_move::<(), ()>(&raw mut preview, t_3.live());
                            }
                        }
                        if value_preview.to_bool() {
                            PropertyPreview::set_value_preview(
                                preview.arrow(),
                                UniquePtrObjectPreview::new_move(&raw mut value_preview),
                            );
                        }
                        VectorPropertyPreview::emplace_back_13::<*mut UniquePtrPropertyPreview>(
                            properties.arrow(),
                            &raw mut preview,
                        );
                    }
                    i += 1;
                }
            }
            if Isolate::is_execution_terminating(isolate) {
                return;
            }
            rt::scoped!(VectorEntryMirror, entries = VectorEntryMirror::new());
            if EntryMirror::get_entries(context, object_for_preview, 5, &raw mut overflow, &raw mut entries) {
                if for_entry {
                    overflow = true;
                } else {
                    UniquePtrEntryPreviewUniquePtrVector::assign_move_vector_unique_ptr_move(
                        &raw mut entries_preview,
                        &mut rt::scoped(make_unique::<VectorEntryPreview>(VectorEntryPreview::new())).0,
                    );
                    for entry in rt::each(
                        VectorEntryMirror::begin(&raw mut entries).__i,
                        VectorEntryMirror::end(&raw mut entries).__i,
                    ) {
                        rt::scoped!(UniquePtrObjectPreview, value_preview = UniquePtrObjectPreview::new());
                        let object = (*entry).value.arrow() as *const ValueMirror;
                        ((**(object as *const *const ValueMirrorVtable)).build_entry_preview)(
                            object,
                            rt::same_bytes(context),
                            name_limit,
                            index_limit,
                            &raw mut value_preview,
                        );
                        if !value_preview.to_bool() {
                            continue;
                        }
                        rt::scoped!(UniquePtrObjectPreview, key_preview = UniquePtrObjectPreview::new());
                        if (*entry).key.to_bool() {
                            let object_2 = (*entry).key.arrow() as *const ValueMirror;
                            ((**(object_2 as *const *const ValueMirrorVtable)).build_entry_preview)(
                                object_2,
                                rt::same_bytes(context),
                                name_limit,
                                index_limit,
                                &raw mut key_preview,
                            );
                            if !key_preview.to_bool() {
                                continue;
                            }
                        }
                        rt::scoped!(
                            UniquePtrEntryPreview,
                            entry_preview = EntryPreviewBuilder::<2>::build(EntryPreviewBuilder::<0>::set_value(
                                &mut rt::scoped(EntryPreview::create()).0,
                                UniquePtrObjectPreview::new_move(&raw mut value_preview)
                            ))
                        );
                        if key_preview.to_bool() {
                            EntryPreview::set_key(
                                entry_preview.arrow(),
                                UniquePtrObjectPreview::new_move(&raw mut key_preview),
                            );
                        }
                        VectorEntryPreview::emplace_back_13::<*mut UniquePtrEntryPreview>(
                            entries_preview.arrow(),
                            &raw mut entry_preview,
                        );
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
            rt::temp!(t_3, UniquePtrObjectPreview);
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
                UniquePtrPropertyPreviewUniquePtrVector::new_move(&raw mut properties),
            ));
            UniquePtrObjectPreview::assign_move::<(), ()>(result, t_3.live());
        }
        if (*this).m_has_subtype {
            ObjectPreview::set_subtype((*result).arrow(), &raw const (*this).m_subtype);
        }
        if entries_preview.to_bool() {
            ObjectPreview::set_entries(
                (*result).arrow(),
                UniquePtrEntryPreviewUniquePtrVector::new_move(&raw mut entries_preview),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectMirrorVtable {
    pub destroy: unsafe fn(*mut ObjectMirror),
    pub delete: unsafe fn(*mut ObjectMirror),
    pub build_remote_object:
        unsafe fn(*mut DispatchResponse, *const ObjectMirror, usize, *const WrapOptions, *mut UniquePtrRemoteObject_2),
    pub build_property_preview: unsafe fn(*const ObjectMirror, usize, *const String16, *mut UniquePtrPropertyPreview),
    pub build_object_preview:
        unsafe fn(*const ObjectMirror, usize, bool, *mut i32, *mut i32, *mut UniquePtrObjectPreview),
    pub build_entry_preview: unsafe fn(*const ObjectMirror, usize, *mut i32, *mut i32, *mut UniquePtrObjectPreview),
    pub v8_value: unsafe fn(*const ObjectMirror, *mut Isolate) -> Local<Value>,
    pub build_deep_serialized_value: unsafe fn(
        *mut DispatchResponse,
        *const ObjectMirror,
        usize,
        i32,
        usize,
        *mut V8SerializationDuplicateTracker,
        *mut UniquePtrDictionaryValue,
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

pub unsafe fn create_native_getter(
    context: Local<Context>,
    object: Local<Value>,
    name: Local<Name>,
) -> UniquePtrValueMirror {
    let isolate = Isolate::get_current();
    rt::object!(try_catch = TryCatch::construct(isolate));
    let data = Array::make(isolate, 2);
    if create_data_property_array(context, data, 0, Local::<Value>::from_local_name(name)).is_nothing() {
        return UniquePtrValueMirror::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    if create_data_property_array(context, data, 1, object).is_nothing() {
        return UniquePtrValueMirror::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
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
        return UniquePtrValueMirror::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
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

pub unsafe fn create_native_setter(
    context: Local<Context>,
    object: Local<Value>,
    name: Local<Name>,
) -> UniquePtrValueMirror {
    let isolate = Isolate::get_current();
    rt::object!(try_catch = TryCatch::construct(isolate));
    let data = Array::make(isolate, 2);
    if create_data_property_array(context, data, 0, Local::<Value>::from_local_name(name)).is_nothing() {
        return UniquePtrValueMirror::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    if create_data_property_array(context, data, 1, object).is_nothing() {
        return UniquePtrValueMirror::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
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
        return UniquePtrValueMirror::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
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
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const VALUE_MIRROR_VTABLE.0.0.slots as *const rt::Table;
    }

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
        rt::scoped!(
            UniquePtrPropertyIterator,
            iterator = PropertyIterator::create(context, object, non_indexed_properties_only)
        );
        if !iterator.to_bool() {
            check!(TryCatch::has_caught(try_catch), c"tryCatch.HasCaught()");
            return false;
        }
        while !{
            let object_2 = iterator.arrow() as *const PropertyIterator;
            DebugPropertyIterator::done(object_2 as *const DebugPropertyIterator)
        } {
            let object_2 = iterator.arrow();
            let is_own: bool = DebugPropertyIterator::is_own(object_2 as *mut DebugPropertyIterator);
            if !is_own && own_properties {
                break;
            }
            let object_3 = iterator.arrow() as *const PropertyIterator;
            let v8_name: Local<Name> = DebugPropertyIterator::name(object_3 as *const DebugPropertyIterator);
            let result =
                Set::has(Local::<Set>::arrow(&raw const set), context, Local::<Value>::from_local_name(v8_name));
            if result.is_nothing() {
                return false;
            }
            if Maybe::<bool>::from_just(&raw const result) {
                let object_4 = iterator.arrow();
                if !DebugPropertyIterator::advance(object_4 as *mut DebugPropertyIterator).from_maybe(&false) {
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
            rt::object!(name = String16::construct());
            rt::scoped!(UniquePtrValueMirror, symbol_mirror = UniquePtrValueMirror::new());
            if Value::is_string(Local::<Name>::arrow(&raw const v8_name) as *const Value) {
                {
                    rt::temp!(t, String16);
                    to_protocol_string(t.p(), isolate, v8_name.as_string());
                    String16::assign_move(name, t.live());
                }
            } else {
                let symbol = v8_name.as_symbol();
                {
                    rt::temp!(t, String16);
                    description_for_symbol(t.p(), context, symbol);
                    String16::assign_move(name, t.live());
                }
                UniquePtrValueMirror::assign_move::<(), ()>(
                    &raw mut symbol_mirror,
                    &mut rt::scoped(Self::create(context, Local::<Value>::from_local_symbol(symbol))).0,
                );
            }
            let mut attributes: PropertyAttribute = 0;
            rt::scoped!(UniquePtrValueMirror, value_mirror = UniquePtrValueMirror::new());
            rt::scoped!(UniquePtrValueMirror, getter_mirror = UniquePtrValueMirror::new());
            rt::scoped!(UniquePtrValueMirror, setter_mirror = UniquePtrValueMirror::new());
            rt::scoped!(UniquePtrValueMirror, exception_mirror = UniquePtrValueMirror::new());
            let mut writable = false;
            let mut enumerable = false;
            let mut configurable = false;
            let mut is_accessor_property = false;
            rt::object!(try_catch_attributes = TryCatch::construct(isolate));
            let object_4 = iterator.arrow();
            if !Maybe::<u32>::to(
                &DebugPropertyIterator::attributes(object_4 as *mut DebugPropertyIterator),
                &raw mut attributes,
            ) {
                UniquePtrValueMirror::assign_move::<(), ()>(
                    &raw mut exception_mirror,
                    &mut rt::scoped(Self::create(context, TryCatch::exception(try_catch_attributes))).0,
                );
            } else {
                let object_5 = iterator.arrow();
                if DebugPropertyIterator::is_native_accessor(object_5 as *mut DebugPropertyIterator) {
                    let object_6 = iterator.arrow();
                    if DebugPropertyIterator::has_native_getter(object_6 as *mut DebugPropertyIterator) {
                        UniquePtrValueMirror::assign_move::<(), ()>(
                            &raw mut getter_mirror,
                            &mut rt::scoped(create_native_getter(
                                context,
                                Local::<Value>::from_local_object(object),
                                v8_name,
                            ))
                            .0,
                        );
                    }
                    let object_7 = iterator.arrow();
                    if DebugPropertyIterator::has_native_setter(object_7 as *mut DebugPropertyIterator) {
                        UniquePtrValueMirror::assign_move::<(), ()>(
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
                    let object_6 = iterator.arrow();
                    if !Maybe::<PropertyDescriptor>::to_ptr_2(
                        &DebugPropertyIterator::descriptor(object_6 as *mut DebugPropertyIterator),
                        &raw mut descriptor,
                    ) {
                        UniquePtrValueMirror::assign_move::<(), ()>(
                            &raw mut exception_mirror,
                            &mut rt::scoped(Self::create(context, TryCatch::exception(try_catch_descriptor))).0,
                        );
                    } else {
                        writable = if descriptor.has_writable() { descriptor.writable() } else { false };
                        enumerable = if descriptor.has_enumerable() { descriptor.enumerable() } else { false };
                        configurable = if descriptor.has_configurable() { descriptor.configurable() } else { false };
                        if !descriptor.value.base.base.is_empty() {
                            UniquePtrValueMirror::assign_move::<(), ()>(
                                &raw mut value_mirror,
                                &mut rt::scoped(Self::create(context, descriptor.value)).0,
                            );
                        }
                        let mut getter_function = Local::<Function>::new();
                        if !descriptor.get.base.base.is_empty() {
                            let get = descriptor.get;
                            UniquePtrValueMirror::assign_move::<(), ()>(
                                &raw mut getter_mirror,
                                &mut rt::scoped(Self::create(context, get)).0,
                            );
                            if Value::is_function(Local::<Value>::arrow(&raw const get)) {
                                getter_function = get.as_function();
                            }
                        }
                        if !descriptor.set.base.base.is_empty() {
                            UniquePtrValueMirror::assign_move::<(), ()>(
                                &raw mut setter_mirror,
                                &mut rt::scoped(Self::create(context, descriptor.set)).0,
                            );
                        }
                        is_accessor_property = getter_mirror.to_bool() || setter_mirror.to_bool();
                        if {
                            rt::temp!(t, String16);
                            String16::construct_from_str(t.p(), c"__proto__".as_ptr());
                            String16::ne(name, t.live())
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
                                    UniquePtrValueMirror::assign_move::<(), ()>(
                                        &raw mut value_mirror,
                                        &mut rt::scoped(Self::create(context, value)).0,
                                    );
                                    UniquePtrValueMirror::assign_mutrtcvoid(
                                        &raw mut setter_mirror,
                                        std::ptr::null_mut::<rt::c_void>(),
                                    );
                                    UniquePtrValueMirror::assign_mutrtcvoid(
                                        &raw mut getter_mirror,
                                        std::ptr::null_mut::<rt::c_void>(),
                                    );
                                }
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
            let mut mirror = rt::room!(PropertyMirror);
            String16::construct_copy(&raw mut mirror.name, name);
            mirror.writable = writable;
            mirror.configurable = configurable;
            mirror.enumerable = enumerable;
            mirror.is_own = is_own;
            let object_5 = iterator.arrow();
            mirror.is_index = DebugPropertyIterator::is_array_index(object_5 as *mut DebugPropertyIterator);
            mirror.is_synthetic = is_accessor_property && value_mirror.to_bool();
            mirror.value = UniquePtrValueMirror::new_move(&raw mut value_mirror);
            mirror.getter = UniquePtrValueMirror::new_move(&raw mut getter_mirror);
            mirror.setter = UniquePtrValueMirror::new_move(&raw mut setter_mirror);
            mirror.symbol = UniquePtrValueMirror::new_move(&raw mut symbol_mirror);
            mirror.exception = UniquePtrValueMirror::new_move(&raw mut exception_mirror);
            let _mirror = rt::guard(&raw mut mirror);
            if {
                rt::temp!(t, PropertyMirror);
                !((**(accumulator as *const *const ValueMirrorPropertyAccumulatorVtable)).add)(accumulator, {
                    PropertyMirror::construct_move(t.p(), &raw mut mirror);
                    t.live()
                })
            } {
                return true;
            }
            let object_6 = iterator.arrow();
            if !DebugPropertyIterator::advance(object_6 as *mut DebugPropertyIterator).from_maybe(&false) {
                check!(TryCatch::has_caught(try_catch_attributes), c"tryCatchAttributes.HasCaught()");
                return false;
            }
        }
        true
    }

    pub unsafe fn get_internal_properties(
        context: Local<Context>,
        object: Local<Object>,
        mirrors: *mut VectorInternalPropertyMirror,
    ) {
        let isolate = Isolate::get_current();
        if Isolate::is_execution_terminating(isolate) {
            return;
        }
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
        rt::object!(try_catch = TryCatch::construct(isolate));
        if Value::is_function(Local::<Object>::arrow(&raw const object) as *const Value) {
            let function = object.as_function();
            rt::scoped!(UniquePtrLocationMirror, location = LocationMirror::create(function));
            if location.to_bool() {
                {
                    rt::temp!(t, InternalPropertyMirror);
                    let v = t.p();
                    String16::construct_from_str(&raw mut (*v).name, c"[[FunctionLocation]]".as_ptr());
                    (*v).value = UniquePtrValueMirror::from_unique_ptr_location_mirror(&raw mut location);
                    VectorInternalPropertyMirror::emplace_back_5::<*mut InternalPropertyMirror>(mirrors, t.live());
                }
            }
            if Value::is_generator_function(Local::<Function>::arrow(&raw const function) as *const Value) {
                {
                    rt::temp!(t, InternalPropertyMirror);
                    let v = t.p();
                    String16::construct_from_str(&raw mut (*v).name, c"[[IsGenerator]]".as_ptr());
                    (*v).value =
                        Self::create(context, Local::<Value>::from_local_boolean(true_(Isolate::get_current())));
                    VectorInternalPropertyMirror::emplace_back_5::<*mut InternalPropertyMirror>(mirrors, t.live());
                }
            }
        }
        if Value::is_generator_object(Local::<Object>::arrow(&raw const object) as *const Value) {
            rt::scoped!(UniquePtrLocationMirror, location = LocationMirror::create_for_generator(object));
            if location.to_bool() {
                {
                    rt::temp!(t, InternalPropertyMirror);
                    let v = t.p();
                    String16::construct_from_str(&raw mut (*v).name, c"[[GeneratorLocation]]".as_ptr());
                    (*v).value = UniquePtrValueMirror::from_unique_ptr_location_mirror(&raw mut location);
                    VectorInternalPropertyMirror::emplace_back_5::<*mut InternalPropertyMirror>(mirrors, t.live());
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
                    rt::scoped!(UniquePtrValueMirror, wrapper = Self::create(context, value));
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
                            (*v).value = UniquePtrValueMirror::new_move(&raw mut wrapper);
                            VectorInternalPropertyMirror::emplace_back_5::<*mut InternalPropertyMirror>(
                                mirrors,
                                t.live(),
                            );
                        }
                    }
                }
                i = i.wrapping_add(2);
            }
        }
    }

    pub unsafe fn get_private_properties(
        ret: *mut VectorPrivatePropertyMirror,
        context: Local<Context>,
        object: Local<Object>,
        accessor_properties_only: bool,
    ) {
        rt::scoped!(VectorPrivatePropertyMirror, mirrors = VectorPrivatePropertyMirror::new());
        let isolate = Isolate::get_current();
        if Isolate::is_execution_terminating(isolate) {
            *ret = VectorPrivatePropertyMirror::new_move(&raw mut mirrors);
            return;
        }
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
        rt::object!(try_catch = TryCatch::construct(isolate));
        rt::scoped!(LocalVector<Value>, names = LocalVector::<Value>::new(isolate));
        rt::scoped!(LocalVector<Value>, values = LocalVector::<Value>::new(isolate));
        let filter = private_member_filter::PRIVATE_ACCESSORS | private_member_filter::PRIVATE_FIELDS;
        if !get_private_members(context, object, filter, &raw mut names, &raw mut values) {
            *ret = VectorPrivatePropertyMirror::new_move(&raw mut mirrors);
            return;
        }
        let len = LocalVector::<Value>::size(&raw const values);
        for i in 0..len {
            let name = *LocalVector::<Value>::index(&raw mut names, i);
            let value = *LocalVector::<Value>::index(&raw mut values, i);
            rt::scoped!(UniquePtrValueMirror, value_mirror = UniquePtrValueMirror::new());
            rt::scoped!(UniquePtrValueMirror, getter_mirror = UniquePtrValueMirror::new());
            rt::scoped!(UniquePtrValueMirror, setter_mirror = UniquePtrValueMirror::new());
            if AccessorPair::is_accessor_pair(value) {
                let accessors = value.as_accessor_pair();
                let getter = AccessorPair::getter(Local::<AccessorPair>::arrow(&raw const accessors));
                let setter = AccessorPair::setter(Local::<AccessorPair>::arrow(&raw const accessors));
                if !Value::is_null(Local::<Value>::arrow(&raw const getter)) {
                    UniquePtrValueMirror::assign_move::<(), ()>(
                        &raw mut getter_mirror,
                        &mut rt::scoped(Self::create(context, getter)).0,
                    );
                    if Isolate::is_execution_terminating(isolate) {
                        *ret = VectorPrivatePropertyMirror::new();
                        return;
                    }
                }
                if !Value::is_null(Local::<Value>::arrow(&raw const setter)) {
                    UniquePtrValueMirror::assign_move::<(), ()>(
                        &raw mut setter_mirror,
                        &mut rt::scoped(Self::create(context, setter)).0,
                    );
                    if Isolate::is_execution_terminating(isolate) {
                        *ret = VectorPrivatePropertyMirror::new();
                        return;
                    }
                }
            } else if accessor_properties_only {
                continue;
            } else {
                UniquePtrValueMirror::assign_move::<(), ()>(
                    &raw mut value_mirror,
                    &mut rt::scoped(Self::create(context, value)).0,
                );
                if Isolate::is_execution_terminating(isolate) {
                    *ret = VectorPrivatePropertyMirror::new();
                    return;
                }
            }
            // Creating the mirrors can run JavaScript, which might terminate
            // execution. Don't call into V8 anymore in that case, since the next V8
            // API call would clear the pending termination exception.
            if Isolate::is_execution_terminating(isolate) {
                *ret = VectorPrivatePropertyMirror::new();
                return;
            }
            {
                rt::temp!(t, PrivatePropertyMirror);
                let v = t.p();
                to_protocol_string_with_type_check(&raw mut (*v).name, Isolate::get_current(), name);
                (*v).value = UniquePtrValueMirror::new_move(&raw mut value_mirror);
                (*v).getter = UniquePtrValueMirror::new_move(&raw mut getter_mirror);
                (*v).setter = UniquePtrValueMirror::new_move(&raw mut setter_mirror);
                VectorPrivatePropertyMirror::emplace_back_5::<*mut PrivatePropertyMirror>(&raw mut mirrors, t.live());
            }
        }
        *ret = VectorPrivatePropertyMirror::new_move(&raw mut mirrors);
    }
}

pub unsafe fn client_mirror(
    context: Local<Context>,
    value: Local<Object>,
    subtype: *const String16,
) -> UniquePtrValueMirror {
    let object = client_for(context);
    rt::scoped!(
        UniquePtrStringBuffer,
        description_for_value_subtype = ((**(object as *const *const V8InspectorClientVtable))
            .description_for_value_subtype)(
            object,
            rt::same_bytes(context),
            rt::same_bytes(Local::<Value>::from_local_object(value))
        )
    );
    if description_for_value_subtype.to_bool() {
        return {
            let mut t = rt::room!(StringView);
            rt::temp!(t_2, String16);
            rt::temp!(t_3, UniquePtrObjectMirror);
            to_string16(t_2.p(), {
                let object_2 = description_for_value_subtype.arrow() as *const StringBuffer;
                t = ((**(object_2 as *const *const StringBufferVtable)).string)(object_2);
                &raw const t
            });
            let p = t_2.live();
            *t_3.p() = make_unique_object_mirror_string16(value, subtype, p);
            UniquePtrValueMirror::from_unique_ptr::<UniquePtrObjectMirror, ObjectMirror>(t_3.live())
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
            return UniquePtrValueMirror::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        return UniquePtrValueMirror::from_unique_ptr::<UniquePtrObjectMirror, ObjectMirror>(
            &mut rt::scoped(make_unique_with_args_object_str(value, *SUBTYPE_ENUM_ERROR.p(), description)).0,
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
                    rt::temp!(t_3, UniquePtrObjectMirror);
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
                    UniquePtrValueMirror::from_unique_ptr::<UniquePtrObjectMirror, ObjectMirror>(t_3.live())
                };
            }
        }
        if TryCatch::has_terminated(try_catch) || Isolate::is_execution_terminating(isolate) {
            return UniquePtrValueMirror::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
    }
    {
        rt::temp!(t, String16);
        rt::temp!(t_2, UniquePtrObjectMirror);
        description_for_object(t.p(), Isolate::get_current(), value);
        let p = t.live();
        *t_2.p() = make_unique_object_mirror(value, p);
        UniquePtrValueMirror::from_unique_ptr::<UniquePtrObjectMirror, ObjectMirror>(t_2.live())
    }
}

impl ValueMirror {
    pub unsafe fn create(context: Local<Context>, value: Local<Value>) -> UniquePtrValueMirror {
        let isolate = Isolate::get_current();
        if Value::is_null(Local::<Value>::arrow(&raw const value)) {
            return UniquePtrValueMirror::from_unique_ptr::<UniquePtrPrimitiveValueMirror, PrimitiveValueMirror>(
                &mut rt::scoped(make_unique_primitive_value_mirror(
                    isolate,
                    value.as_primitive(),
                    *REMOTE_OBJECT_TYPE_ENUM_OBJECT.p(),
                ))
                .0,
            );
        }
        if Value::is_boolean(Local::<Value>::arrow(&raw const value)) {
            return UniquePtrValueMirror::from_unique_ptr::<UniquePtrPrimitiveValueMirror, PrimitiveValueMirror>(
                &mut rt::scoped(make_unique_primitive_value_mirror(
                    isolate,
                    value.as_primitive(),
                    *REMOTE_OBJECT_TYPE_ENUM_BOOLEAN.p(),
                ))
                .0,
            );
        }
        if Value::is_number(Local::<Value>::arrow(&raw const value)) {
            return UniquePtrValueMirror::from_unique_ptr_number_mirror(
                &mut rt::scoped(make_unique::<NumberMirror>(NumberMirror::new(isolate, value.as_number()))).0,
            );
        }
        if Value::is_string(Local::<Value>::arrow(&raw const value)) {
            return UniquePtrValueMirror::from_unique_ptr::<UniquePtrPrimitiveValueMirror, PrimitiveValueMirror>(
                &mut rt::scoped(make_unique_primitive_value_mirror(
                    isolate,
                    value.as_primitive(),
                    *REMOTE_OBJECT_TYPE_ENUM_STRING.p(),
                ))
                .0,
            );
        }
        if Value::is_bigint(Local::<Value>::arrow(&raw const value)) {
            return UniquePtrValueMirror::from_unique_ptr_bigint_mirror(
                &mut rt::scoped(make_unique::<BigIntMirror>(BigIntMirror::new(isolate, value.as_bigint()))).0,
            );
        }
        if Value::is_symbol(Local::<Value>::arrow(&raw const value)) {
            return UniquePtrValueMirror::from_unique_ptr_symbol_mirror(
                &mut rt::scoped(make_unique::<SymbolMirror>(SymbolMirror::new(isolate, value.as_symbol()))).0,
            );
        }
        if Value::is_undefined(Local::<Value>::arrow(&raw const value)) {
            return UniquePtrValueMirror::from_unique_ptr::<UniquePtrPrimitiveValueMirror, PrimitiveValueMirror>(
                &mut rt::scoped(make_unique_primitive_value_mirror(
                    isolate,
                    value.as_primitive(),
                    *REMOTE_OBJECT_TYPE_ENUM_UNDEFINED.p(),
                ))
                .0,
            );
        }
        if !Value::is_object(Local::<Value>::arrow(&raw const value)) {
            return UniquePtrValueMirror::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let object = value.as_();
        let object_2 = client_for(context);
        rt::scoped!(
            UniquePtrStringBuffer,
            client_subtype = ((**(object_2 as *const *const V8InspectorClientVtable)).value_subtype)(
                object_2,
                rt::same_bytes(Local::<Value>::from_local_object(object))
            )
        );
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
                rt::temp!(t_2, UniquePtrObjectMirror);
                description_for_object(t.p(), isolate, object);
                let a = t.live();
                *t_2.p() = make_unique_with_args_object_str(object, *SUBTYPE_ENUM_DEFERREDMODULE.p(), a);
                UniquePtrValueMirror::from_unique_ptr::<UniquePtrObjectMirror, ObjectMirror>(t_2.live())
            };
        }
        if Value::is_regexp(Local::<Object>::arrow(&raw const object) as *const Value) {
            let regexp = object.as_regexp();
            return {
                rt::temp!(t, String16);
                rt::temp!(t_2, UniquePtrObjectMirror);
                description_for_regexp(t.p(), isolate, regexp);
                let a = t.live();
                *t_2.p() = make_unique_with_args_local_ref::<RegExp>(regexp, *SUBTYPE_ENUM_REGEXP.p(), a);
                UniquePtrValueMirror::from_unique_ptr::<UniquePtrObjectMirror, ObjectMirror>(t_2.live())
            };
        }
        if Value::is_proxy(Local::<Object>::arrow(&raw const object) as *const Value) {
            let proxy = object.as_proxy();
            return {
                rt::temp!(t, String16);
                rt::temp!(t_2, UniquePtrObjectMirror);
                description_for_proxy(t.p(), isolate, proxy);
                let a = t.live();
                *t_2.p() = make_unique_with_args_local_ref::<Proxy>(proxy, *SUBTYPE_ENUM_PROXY.p(), a);
                UniquePtrValueMirror::from_unique_ptr::<UniquePtrObjectMirror, ObjectMirror>(t_2.live())
            };
        }
        if Value::is_function(Local::<Object>::arrow(&raw const object) as *const Value) {
            let function = object.as_function();
            return UniquePtrValueMirror::from_unique_ptr_function_mirror(
                &mut rt::scoped(make_unique::<FunctionMirror>(FunctionMirror::new(function))).0,
            );
        }
        if Value::is_date(Local::<Object>::arrow(&raw const object) as *const Value) {
            let date = object.as_date();
            return {
                rt::temp!(t, String16);
                rt::temp!(t_2, UniquePtrObjectMirror);
                description_for_date(t.p(), context, date);
                let a = t.live();
                *t_2.p() = make_unique_with_args_local_ref::<Date>(date, *SUBTYPE_ENUM_DATE.p(), a);
                UniquePtrValueMirror::from_unique_ptr::<UniquePtrObjectMirror, ObjectMirror>(t_2.live())
            };
        }
        if Value::is_promise(Local::<Object>::arrow(&raw const object) as *const Value) {
            let promise = object.as_promise();
            return {
                rt::temp!(t, String16);
                rt::temp!(t_2, UniquePtrObjectMirror);
                description_for_object(t.p(), isolate, Local::<Object>::from_local_promise(promise));
                let a = t.live();
                *t_2.p() = make_unique_with_args_local_ref::<Promise>(promise, *SUBTYPE_ENUM_PROMISE.p(), a);
                UniquePtrValueMirror::from_unique_ptr::<UniquePtrObjectMirror, ObjectMirror>(t_2.live())
            };
        }
        if Value::is_native_error(Local::<Object>::arrow(&raw const object) as *const Value) {
            rt::object!(String16, description = description_for_error(context, object));
            if Isolate::is_execution_terminating(isolate) {
                return UniquePtrValueMirror::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
            return UniquePtrValueMirror::from_unique_ptr::<UniquePtrObjectMirror, ObjectMirror>(
                &mut rt::scoped(make_unique_with_args_object_str(object, *SUBTYPE_ENUM_ERROR.p(), description)).0,
            );
        }
        if Value::is_map(Local::<Object>::arrow(&raw const object) as *const Value) {
            let map = object.as_map();
            return {
                rt::temp!(t, String16);
                rt::temp!(t_2, UniquePtrObjectMirror);
                description_for_collection(
                    t.p(),
                    isolate,
                    Local::<Object>::from_local_map(map),
                    Map::size(Local::<Map>::arrow(&raw const map)),
                );
                let a = t.live();
                *t_2.p() = make_unique_with_args_local_ref::<Map>(map, *SUBTYPE_ENUM_MAP.p(), a);
                UniquePtrValueMirror::from_unique_ptr::<UniquePtrObjectMirror, ObjectMirror>(t_2.live())
            };
        }
        if Value::is_set(Local::<Object>::arrow(&raw const object) as *const Value) {
            let set = object.as_set();
            return {
                rt::temp!(t, String16);
                rt::temp!(t_2, UniquePtrObjectMirror);
                description_for_collection(
                    t.p(),
                    isolate,
                    Local::<Object>::from_local_set(set),
                    Set::size(Local::<Set>::arrow(&raw const set)),
                );
                let a = t.live();
                *t_2.p() = make_unique_with_args_local_ref::<Set>(set, *SUBTYPE_ENUM_SET.p(), a);
                UniquePtrValueMirror::from_unique_ptr::<UniquePtrObjectMirror, ObjectMirror>(t_2.live())
            };
        }
        if Value::is_weak_map(Local::<Object>::arrow(&raw const object) as *const Value) {
            return {
                rt::temp!(t, String16);
                rt::temp!(t_2, UniquePtrObjectMirror);
                description_for_object(t.p(), isolate, object);
                let a = t.live();
                *t_2.p() = make_unique_with_args_object_str(object, *SUBTYPE_ENUM_WEAKMAP.p(), a);
                UniquePtrValueMirror::from_unique_ptr::<UniquePtrObjectMirror, ObjectMirror>(t_2.live())
            };
        }
        if Value::is_weak_set(Local::<Object>::arrow(&raw const object) as *const Value) {
            return {
                rt::temp!(t, String16);
                rt::temp!(t_2, UniquePtrObjectMirror);
                description_for_object(t.p(), isolate, object);
                let a = t.live();
                *t_2.p() = make_unique_with_args_object_str(object, *SUBTYPE_ENUM_WEAKSET.p(), a);
                UniquePtrValueMirror::from_unique_ptr::<UniquePtrObjectMirror, ObjectMirror>(t_2.live())
            };
        }
        if Value::is_map_iterator(Local::<Object>::arrow(&raw const object) as *const Value)
            || Value::is_set_iterator(Local::<Object>::arrow(&raw const object) as *const Value)
        {
            return {
                rt::temp!(t, String16);
                rt::temp!(t_2, UniquePtrObjectMirror);
                description_for_object(t.p(), isolate, object);
                let a = t.live();
                *t_2.p() = make_unique_with_args_object_str(object, *SUBTYPE_ENUM_ITERATOR.p(), a);
                UniquePtrValueMirror::from_unique_ptr::<UniquePtrObjectMirror, ObjectMirror>(t_2.live())
            };
        }
        if Value::is_generator_object(Local::<Object>::arrow(&raw const object) as *const Value) {
            return {
                rt::temp!(t, String16);
                rt::temp!(t_2, UniquePtrObjectMirror);
                description_for_object(t.p(), isolate, object);
                let a = t.live();
                *t_2.p() = make_unique_with_args_object_str(object, *SUBTYPE_ENUM_GENERATOR.p(), a);
                UniquePtrValueMirror::from_unique_ptr::<UniquePtrObjectMirror, ObjectMirror>(t_2.live())
            };
        }
        if Value::is_typed_array(Local::<Object>::arrow(&raw const object) as *const Value) {
            let array = object.as_typed_array();
            return {
                rt::temp!(t, String16);
                rt::temp!(t_2, UniquePtrObjectMirror);
                description_for_collection(
                    t.p(),
                    isolate,
                    Local::<Object>::from_local_typed_array(array),
                    TypedArray::length(Local::<TypedArray>::arrow(&raw const array)),
                );
                let a = t.live();
                *t_2.p() = make_unique_with_args_local_ref::<TypedArray>(array, *SUBTYPE_ENUM_TYPEDARRAY.p(), a);
                UniquePtrValueMirror::from_unique_ptr::<UniquePtrObjectMirror, ObjectMirror>(t_2.live())
            };
        }
        if Value::is_array_buffer(Local::<Object>::arrow(&raw const object) as *const Value) {
            let buffer = object.as_array_buffer();
            return {
                rt::temp!(t, String16);
                rt::temp!(t_2, UniquePtrObjectMirror);
                description_for_collection(
                    t.p(),
                    isolate,
                    Local::<Object>::from_local_array_buffer(buffer),
                    ArrayBufferBase::byte_length(
                        Local::<ArrayBuffer>::arrow(&raw const buffer) as *const ArrayBufferBase
                    ),
                );
                let a = t.live();
                *t_2.p() = make_unique_with_args_local_ref::<ArrayBuffer>(buffer, *SUBTYPE_ENUM_ARRAYBUFFER.p(), a);
                UniquePtrValueMirror::from_unique_ptr::<UniquePtrObjectMirror, ObjectMirror>(t_2.live())
            };
        }
        if Value::is_shared_array_buffer(Local::<Object>::arrow(&raw const object) as *const Value) {
            let buffer = object.as_shared_array_buffer();
            return {
                rt::temp!(t, String16);
                rt::temp!(t_2, UniquePtrObjectMirror);
                description_for_collection(
                    t.p(),
                    isolate,
                    Local::<Object>::from_local_shared_array_buffer(buffer),
                    ArrayBufferBase::byte_length(
                        Local::<SharedArrayBuffer>::arrow(&raw const buffer) as *const ArrayBufferBase
                    ),
                );
                let a = t.live();
                *t_2.p() =
                    make_unique_with_args_local_ref::<SharedArrayBuffer>(buffer, *SUBTYPE_ENUM_ARRAYBUFFER.p(), a);
                UniquePtrValueMirror::from_unique_ptr::<UniquePtrObjectMirror, ObjectMirror>(t_2.live())
            };
        }
        if Value::is_data_view(Local::<Object>::arrow(&raw const object) as *const Value) {
            let view = object.as_data_view();
            return {
                rt::temp!(t, String16);
                rt::temp!(t_2, UniquePtrObjectMirror);
                description_for_collection(
                    t.p(),
                    isolate,
                    Local::<Object>::from_local_data_view(view),
                    ArrayBufferView::byte_length(Local::<DataView>::arrow(&raw const view) as *mut ArrayBufferView),
                );
                let a = t.live();
                *t_2.p() = make_unique_with_args_local_ref::<DataView>(view, *SUBTYPE_ENUM_DATAVIEW.p(), a);
                UniquePtrValueMirror::from_unique_ptr::<UniquePtrObjectMirror, ObjectMirror>(t_2.live())
            };
        }
        if Value::is_wasm_memory_object(Local::<Object>::arrow(&raw const object) as *const Value) {
            let memory = object.as_wasm_memory_object();
            return {
                let mut t = rt::room!(Local<ArrayBufferBase>);
                rt::temp!(t_2, String16);
                rt::temp!(t_3, UniquePtrObjectMirror);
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
                    make_unique_with_args_local_ref::<WasmMemoryObject>(memory, *SUBTYPE_ENUM_WEBASSEMBLYMEMORY.p(), a);
                UniquePtrValueMirror::from_unique_ptr::<UniquePtrObjectMirror, ObjectMirror>(t_3.live())
            };
        }
        if WasmValueObject::is_wasm_value_object(Local::<Value>::from_local_object(object)) {
            let value_object = object.as_wasm_value_object();
            return {
                rt::temp!(t, String16);
                rt::temp!(t_2, UniquePtrObjectMirror);
                description_for_wasm_value_object(t.p(), context, value_object);
                let a = t.live();
                *t_2.p() =
                    make_unique_with_args_local_ref::<WasmValueObject>(value_object, *SUBTYPE_ENUM_WASMVALUE.p(), a);
                UniquePtrValueMirror::from_unique_ptr::<UniquePtrObjectMirror, ObjectMirror>(t_2.live())
            };
        }
        if !Value::is_object(Local::<Value>::arrow(&raw const value)) {
            return UniquePtrValueMirror::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let internal_type = v8_internal_value_type_from(context, Local::<Value>::from_local_object(object));
        if matches!(internal_type, V8InternalValueType::ScopeList) {
            let array = value.as_array();
            return {
                rt::temp!(t, String16);
                rt::temp!(t_2, UniquePtrObjectMirror);
                let a = rt::literal(b"internal#scopeList\0");
                description_for_scope_list(t.p(), array);
                let a_2 = t.live();
                *t_2.p() = make_unique_with_args_array::<19>(array, a, a_2);
                UniquePtrValueMirror::from_unique_ptr::<UniquePtrObjectMirror, ObjectMirror>(t_2.live())
            };
        }
        if matches!(internal_type, V8InternalValueType::PrivateMethodList) {
            let array = object.as_array();
            return {
                rt::temp!(t, String16);
                rt::temp!(t_2, UniquePtrObjectMirror);
                let a = rt::literal(b"internal#privateMethodList\0");
                description_for_private_method_list(t.p(), array);
                let a_2 = t.live();
                *t_2.p() = make_unique_with_args_array::<27>(array, a, a_2);
                UniquePtrValueMirror::from_unique_ptr::<UniquePtrObjectMirror, ObjectMirror>(t_2.live())
            };
        }
        if matches!(internal_type, V8InternalValueType::Entry) {
            rt::object!(String16, description = description_for_entry(context, object));
            if Isolate::is_execution_terminating(isolate) {
                return UniquePtrValueMirror::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
            return UniquePtrValueMirror::from_unique_ptr::<UniquePtrObjectMirror, ObjectMirror>(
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
                return UniquePtrValueMirror::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
            return UniquePtrValueMirror::from_unique_ptr::<UniquePtrObjectMirror, ObjectMirror>(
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
                return UniquePtrValueMirror::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
            return UniquePtrValueMirror::from_unique_ptr::<UniquePtrObjectMirror, ObjectMirror>(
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
                rt::temp!(t_2, UniquePtrObjectMirror);
                description_for_collection(t.p(), isolate, object, length);
                let a = t.live();
                *t_2.p() = make_unique_with_args_object_str(object, *SUBTYPE_ENUM_ARRAY.p(), a);
                UniquePtrValueMirror::from_unique_ptr::<UniquePtrObjectMirror, ObjectMirror>(t_2.live())
            };
        }
        if Isolate::is_execution_terminating(isolate) {
            return UniquePtrValueMirror::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        {
            rt::temp!(t, String16);
            rt::temp!(t_2, UniquePtrObjectMirror);
            description_for_object(t.p(), isolate, object);
            let p = t.live();
            *t_2.p() = make_unique_object_mirror(object, p);
            UniquePtrValueMirror::from_unique_ptr::<UniquePtrObjectMirror, ObjectMirror>(t_2.live())
        }
    }
}
