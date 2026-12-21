// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/value-mirror.cc, src/inspector/value-mirror.h

use crate::gen_::src::inspector::protocol::Protocol;
use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, FundamentalValue, ListValue, StringValue};
use crate::gen_::src::inspector::protocol::Runtime::{
    EntryPreview, ObjectPreview, ObjectPreviewBuilder, PropertyPreview, PropertyPreviewBuilder,
    REMOTE_OBJECT_TYPE_ENUM_BIGINT, REMOTE_OBJECT_TYPE_ENUM_BOOLEAN, REMOTE_OBJECT_TYPE_ENUM_FUNCTION,
    REMOTE_OBJECT_TYPE_ENUM_NUMBER, REMOTE_OBJECT_TYPE_ENUM_OBJECT, REMOTE_OBJECT_TYPE_ENUM_STRING,
    REMOTE_OBJECT_TYPE_ENUM_SYMBOL, REMOTE_OBJECT_TYPE_ENUM_UNDEFINED, RemoteObject, RemoteObjectBuilder,
    SUBTYPE_ENUM_ARRAY, SUBTYPE_ENUM_ARRAYBUFFER, SUBTYPE_ENUM_DATAVIEW, SUBTYPE_ENUM_DATE,
    SUBTYPE_ENUM_DEFERREDMODULE, SUBTYPE_ENUM_ERROR, SUBTYPE_ENUM_GENERATOR, SUBTYPE_ENUM_ITERATOR, SUBTYPE_ENUM_MAP,
    SUBTYPE_ENUM_NULL, SUBTYPE_ENUM_PROMISE, SUBTYPE_ENUM_PROXY, SUBTYPE_ENUM_REGEXP, SUBTYPE_ENUM_SET,
    SUBTYPE_ENUM_TYPEDARRAY, SUBTYPE_ENUM_WASMVALUE, SUBTYPE_ENUM_WEAKMAP, SUBTYPE_ENUM_WEAKSET,
    SUBTYPE_ENUM_WEBASSEMBLYMEMORY, TYPE_ENUM_ACCESSOR, TYPE_ENUM_OBJECT,
};
use crate::include::v8_container::{Array, Set};
use crate::include::v8_context::Context;
use crate::include::v8_date::Date;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_inspector::{StringBuffer, StringView, V8InspectorClient};
use crate::include::v8_isolate::{DisallowJavascriptExecutionScope, Isolate, OnFailure};
use crate::include::v8_local_handle::{HandleScope, Local, LocalVector, MaybeLocal};
use crate::include::v8_maybe::{Maybe, NewWithZone};
use crate::include::v8_microtask_queue::{MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_object::{DONT_DELETE, DONT_ENUM, Object, PropertyAttribute, READ_ONLY, SideEffectType};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_primitive::{BigInt, Name, Number, Primitive, String, Symbol, true_};
use crate::include::v8_promise::PromiseState;
use crate::include::v8_proxy::Proxy;
use crate::include::v8_regexp::RegExp;
use crate::include::v8_script::UnboundScript;
use crate::include::v8_template::ConstructorBehavior;
use crate::include::v8_value::Value;
use crate::lib::algorithm::find_ptr_wrap_iter;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::math::{isinf_f64, isnan_f64};
use crate::lib::memory::{
    allocator, default_delete, make_unique, make_unique_with_args_array, make_unique_with_args_local,
    make_unique_with_args_object_i8, make_unique_with_args_object_str, shared_ptr, unique_ptr,
};
use crate::lib::optional::{OptionalString16, __optional_destruct_base, __optional_storage_base};
use crate::lib::string::string;
use crate::lib::vector::{VectorEntryPreview, VectorPropertyPreview, vector};
use crate::src::base::logging::{check, unreachable};
use crate::src::base::macros::bit_cast;
use crate::src::copies::lib::math::signbit_f64;
use crate::src::copies::lib::memory::make_unique_with_args_primitive_value_mirror;
use crate::src::debug::debug_interface::{
    AccessorPair, GeneratorObject, PropertyDescriptor, PropertyIterator, Script, SideEffectCheckScope, WasmValueObject,
    get_bigint_description, get_date_description, get_function_description, get_inspector, get_private_members,
    is_builtin_or_api_function, private_member_filter,
};
use crate::src::debug::debug_property_iterator::DebugPropertyIterator;
use crate::src::inspector::inspected_context::{InspectedContext, V8InternalValueType};
use crate::src::inspector::string_16::{String16, String16Builder, add};
use crate::src::inspector::string_util::{
    to_protocol_string, to_protocol_string_truncated, to_protocol_string_with_type_check, to_string16, to_v8_string,
};
use crate::src::inspector::v8_debugger::{WrapMode, WrapOptions};
use crate::src::inspector::v8_deep_serializer::V8DeepSerializer;
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_serialization_duplicate_tracker::{ProtocolValueBudget, V8SerializationDuplicateTracker};
use crate::src::inspector::v8_value_utils::create_data_property_array;
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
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
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            name: String16::new_move(other.name.p()),
            value: unique_ptr::new_move(other.value.p()),
            getter: unique_ptr::new_move(other.getter.p()),
            setter: unique_ptr::new_move(other.setter.p()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.setter.destroy::<(), (), (), ()>();
        self.getter.destroy::<(), (), (), ()>();
        self.value.destroy::<(), (), (), ()>();
        self.name.destroy();
    }
}

rt::forward!(PrivatePropertyMirror as NewWithZone<Ptr<PrivatePropertyMirror>, false, (), (), (), false>: new(other: Ptr<PrivatePropertyMirror>) -> Self = Self::new_move);

impl rt::Destroy for PrivatePropertyMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut PrivatePropertyMirror) { PrivatePropertyMirror::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalPropertyMirror {
    pub name: String16,
    pub value: unique_ptr<ValueMirror, default_delete<ValueMirror>>,
}

impl InternalPropertyMirror {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { name: String16::new_move(other.name.p()), value: unique_ptr::new_move(other.value.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.value.destroy::<(), (), (), ()>();
        self.name.destroy();
    }
}

rt::forward!(InternalPropertyMirror as NewWithZone<Ptr<InternalPropertyMirror>, false, (), (), (), false>: new(other: Ptr<InternalPropertyMirror>) -> Self = Self::new_move);

impl rt::Destroy for InternalPropertyMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut InternalPropertyMirror) { InternalPropertyMirror::destroy(&*this) }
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
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            name: String16::new_move(other.name.p()),
            writable: other.writable,
            configurable: other.configurable,
            enumerable: other.enumerable,
            is_own: other.is_own,
            is_index: other.is_index,
            is_synthetic: other.is_synthetic,
            value: unique_ptr::new_move(other.value.p()),
            getter: unique_ptr::new_move(other.getter.p()),
            setter: unique_ptr::new_move(other.setter.p()),
            symbol: unique_ptr::new_move(other.symbol.p()),
            exception: unique_ptr::new_move(other.exception.p()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.exception.destroy::<(), (), (), ()>();
        self.symbol.destroy::<(), (), (), ()>();
        self.setter.destroy::<(), (), (), ()>();
        self.getter.destroy::<(), (), (), ()>();
        self.value.destroy::<(), (), (), ()>();
        self.name.destroy();
    }
}

rt::forward!(PropertyMirror as NewWithZone<Ptr<PropertyMirror>, false, (), (), (), false>: new(other: Ptr<PropertyMirror>) -> Self = Self::new_move);

impl rt::Destroy for PropertyMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut PropertyMirror) { PropertyMirror::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMirror {
    pub vptr: Ptr<rt::Table>,
}

impl ValueMirror {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(VALUE_MIRROR_VTABLE)) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMirrorPropertyAccumulator {
    pub vptr: Ptr<rt::Table>,
}

impl ValueMirrorPropertyAccumulator {
    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline(always)]
    pub unsafe fn add(&self, mirror: Ptr<PropertyMirror>) -> bool {
        ((*self.p().cast::<Ptr<ValueMirrorPropertyAccumulatorVtable>>()).add)(self.p().raw(), mirror.raw())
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
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ValueMirrorVtable>>()).delete)(self.p().raw()) }

    #[inline(always)]
    pub unsafe fn build_remote_object(
        &self,
        ret: Ptr<DispatchResponse>,
        context: Local<Context>,
        wrap_options: Ptr<WrapOptions>,
        result: Ptr<unique_ptr<RemoteObject, default_delete<RemoteObject>>>,
    ) {
        ((*self.p().cast::<Ptr<ValueMirrorVtable>>()).build_remote_object)(
            ret.raw(),
            self.p().raw(),
            rt::same_bytes(context),
            wrap_options.raw(),
            result.raw(),
        )
    }

    #[inline(always)]
    pub unsafe fn dyn_build_property_preview(
        &self,
        context: Local<Context>,
        name: Ptr<String16>,
        p3: Ptr<unique_ptr<PropertyPreview, default_delete<PropertyPreview>>>,
    ) {
        ((*self.p().cast::<Ptr<ValueMirrorVtable>>()).build_property_preview)(
            self.p().raw(),
            rt::same_bytes(context),
            name.raw(),
            p3.raw(),
        )
    }

    #[inline]
    pub unsafe fn build_property_preview(
        &self,
        context: Local<Context>,
        name: Ptr<String16>,
        p3: Ptr<unique_ptr<PropertyPreview, default_delete<PropertyPreview>>>,
    ) {
    }

    #[inline(always)]
    pub unsafe fn dyn_build_object_preview(
        &self,
        context: Local<Context>,
        generate_preview_for_table: bool,
        name_limit: Ptr<i32>,
        index_limit: Ptr<i32>,
        p5: Ptr<unique_ptr<ObjectPreview, default_delete<ObjectPreview>>>,
    ) {
        ((*self.p().cast::<Ptr<ValueMirrorVtable>>()).build_object_preview)(
            self.p().raw(),
            rt::same_bytes(context),
            generate_preview_for_table,
            name_limit.raw(),
            index_limit.raw(),
            p5.raw(),
        )
    }

    #[inline]
    pub unsafe fn build_object_preview(
        &self,
        context: Local<Context>,
        generate_preview_for_table: bool,
        name_limit: Ptr<i32>,
        index_limit: Ptr<i32>,
        p5: Ptr<unique_ptr<ObjectPreview, default_delete<ObjectPreview>>>,
    ) {
    }

    #[inline(always)]
    pub unsafe fn dyn_build_entry_preview(
        &self,
        context: Local<Context>,
        name_limit: Ptr<i32>,
        index_limit: Ptr<i32>,
        p4: Ptr<unique_ptr<ObjectPreview, default_delete<ObjectPreview>>>,
    ) {
        ((*self.p().cast::<Ptr<ValueMirrorVtable>>()).build_entry_preview)(
            self.p().raw(),
            rt::same_bytes(context),
            name_limit.raw(),
            index_limit.raw(),
            p4.raw(),
        )
    }

    #[inline]
    pub unsafe fn build_entry_preview(
        &self,
        context: Local<Context>,
        name_limit: Ptr<i32>,
        index_limit: Ptr<i32>,
        p4: Ptr<unique_ptr<ObjectPreview, default_delete<ObjectPreview>>>,
    ) {
    }

    /// https://goo.gle/browser-automation-deepserialization
    #[inline(always)]
    pub unsafe fn build_deep_serialized_value(
        &self,
        ret: Ptr<DispatchResponse>,
        context: Local<Context>,
        max_depth: i32,
        additional_parameters: Local<Object>,
        duplicate_tracker: Ptr<V8SerializationDuplicateTracker>,
        result: Ptr<unique_ptr<DictionaryValue, default_delete<DictionaryValue>>>,
    ) {
        ((*self.p().cast::<Ptr<ValueMirrorVtable>>()).build_deep_serialized_value)(
            ret.raw(),
            self.p().raw(),
            rt::same_bytes(context),
            max_depth,
            rt::same_bytes(additional_parameters),
            duplicate_tracker.raw(),
            result.raw(),
        )
    }
}

impl ValueMirrorPropertyAccumulator {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(VALUE_MIRROR_PROPERTY_ACCUMULATOR_VTABLE)) } }
}

pub static VALUE_MIRROR_PROPERTY_ACCUMULATOR_VTABLE: rt::Const<(rt::VTable<ValueMirrorPropertyAccumulatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ValueMirrorPropertyAccumulatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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
    type_info: ptr::null(),
    slots: ValueMirrorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        build_remote_object: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        build_property_preview: |p0, p1, p2, p3| unsafe {
            (*p0).build_property_preview(rt::same_bytes(p1), Ptr::new(p2), Ptr::new(p3))
        },
        build_object_preview: |p0, p1, p2, p3, p4, p5| unsafe {
            (*p0).build_object_preview(rt::same_bytes(p1), p2, Ptr::new(p3), Ptr::new(p4), Ptr::new(p5))
        },
        build_entry_preview: |p0, p1, p2, p3, p4| unsafe {
            (*p0).build_entry_preview(rt::same_bytes(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4))
        },
        v8_value: |p0, p1| rt::pure_virtual(),
        build_deep_serialized_value: |p0, p1, p2, p3, p4, p5, p6| rt::pure_virtual(),
    },
},));

pub const MAX_ARRAY_LENGTH: u32 = 10_000_000;

pub const MAX_PROTOCOL_DEPTH: i32 = 1000;

pub unsafe fn object_too_large_error(ret: Ptr<DispatchResponse>) {
    DispatchResponse::server_error(
        ret,
        Ptr::to(
            &mut rt::scoped(string::with_value(
                c"Object is too large to be returned by value".p(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ),
    );
}

pub unsafe fn array_to_protocol_value_impl(
    ret: Ptr<DispatchResponse>,
    context: Local<Context>,
    array: Local<Array>,
    max_depth: i32,
    budget: Ptr<ProtocolValueBudget>,
    result: Ptr<unique_ptr<ListValue, default_delete<ListValue>>>,
) {
    let isolate = Isolate::get_current();
    let _handles = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(unique_ptr<ListValue, default_delete<ListValue>>, inspector_array = ListValue::create());
    let length = array.length();
    if length > MAX_ARRAY_LENGTH {
        DispatchResponse::server_error(
            ret,
            Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"Array length exceeds maximum limit".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ),
        );
        return;
    }
    // Take all the elements from the budget upfront, so that we fail early
    // (before serializing any of the elements) if they don't fit.
    if !budget.take_values(length) {
        object_too_large_error(ret);
        return;
    }
    inspector_array.reserve(length as usize);
    for i in 0..length {
        let _loop_handles = rt::scoped(HandleScope::new(isolate));
        let mut value = Local::<Value>::new();
        if !array.get_u32(context, i).to_local(value.p()) {
            DispatchResponse::internal_error(ret);
            return;
        }
        rt::scoped!(unique_ptr<Protocol::Value, default_delete<Protocol::Value>>, element = unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::new());
        to_protocol_value_impl(ret, context, value, max_depth.wrapping_sub(1), budget, element.p());
        let _response = rt::guard(ret);
        if !ret.is_success() {
            core::mem::forget(_response);
            return;
        }
        inspector_array.push_value(unique_ptr::new_move(element.p()));
    }
    result.assign_move::<(), (), ()>(inspector_array.p());
    DispatchResponse::success(ret);
}

pub unsafe fn object_to_protocol_value_impl(
    ret: Ptr<DispatchResponse>,
    context: Local<Context>,
    object: Local<Object>,
    max_depth: i32,
    budget: Ptr<ProtocolValueBudget>,
    result: Ptr<unique_ptr<DictionaryValue, default_delete<DictionaryValue>>>,
) {
    let isolate = Isolate::get_current();
    let _handles = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(unique_ptr<DictionaryValue, default_delete<DictionaryValue>>, json_object = DictionaryValue::create());
    let mut property_names = Local::<Array>::new();
    if !object.get_own_property_names(context).to_local(property_names.p()) {
        DispatchResponse::internal_error(ret);
        return;
    }
    let length = property_names.length();
    if !budget.take_values(length) {
        object_too_large_error(ret);
        return;
    }
    for i in 0..length {
        let _loop_handles = rt::scoped(HandleScope::new(isolate));
        let mut name = Local::<Value>::new();
        if !property_names.get_u32(context, i).to_local(name.p()) {
            DispatchResponse::internal_error(ret);
            return;
        }
        if name.is_string() {
            let has_real_named_property = object.has_real_named_property(context, Local::from_local(name.as_string()));
            // Don't access properties with interceptors.
            if has_real_named_property.is_nothing() {
                DispatchResponse::internal_error(ret);
                return;
            }
            if !has_real_named_property.from_just() {
                continue;
            }
        }
        let mut property_name = Local::<String>::new();
        if !name.to_string(context).to_local(property_name.p()) {
            DispatchResponse::internal_error(ret);
            return;
        }
        let mut property = Local::<Value>::new();
        if !object.get(context, name).to_local(property.p()) {
            DispatchResponse::internal_error(ret);
            return;
        }
        if property.is_undefined() {
            continue;
        }
        if !budget.take_characters(property_name) {
            object_too_large_error(ret);
            return;
        }
        rt::scoped!(unique_ptr<Protocol::Value, default_delete<Protocol::Value>>, property_value = unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::new());
        to_protocol_value_impl(ret, context, property, max_depth.wrapping_sub(1), budget, property_value.p());
        let _response = rt::guard(ret);
        if !ret.is_success() {
            core::mem::forget(_response);
            return;
        }
        rt::temp!(t, String16);
        json_object.set_value(
            {
                to_protocol_string(t.p(), Isolate::get_current(), property_name);
                t.live()
            },
            unique_ptr::new_move(property_value.p()),
        );
    }
    result.assign_move::<(), (), ()>(json_object.p());
    DispatchResponse::success(ret);
}

pub unsafe fn to_protocol_value(double_value: f64) -> unique_ptr<FundamentalValue, default_delete<FundamentalValue>> {
    if double_value >= i32::MIN as f64
        && double_value <= i32::MAX as f64
        && bit_cast::<isize, _>(double_value.p()) != bit_cast::<isize, f64>(Ptr::to(&mut -0.0))
    {
        let int_value: i32 = rt::f64_to_i32(double_value);
        if int_value as f64 == double_value {
            return FundamentalValue::create_i32(int_value);
        }
    }
    FundamentalValue::create_f64(double_value)
}

pub unsafe fn to_protocol_value_impl(
    ret: Ptr<DispatchResponse>,
    context: Local<Context>,
    value: Local<Value>,
    max_depth: i32,
    budget: Ptr<ProtocolValueBudget>,
    result: Ptr<unique_ptr<Protocol::Value, default_delete<Protocol::Value>>>,
) {
    if max_depth <= 0 {
        DispatchResponse::server_error(
            ret,
            Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"Object reference chain is too long".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ),
        );
        return;
    }
    if (*value.arrow()).is_null() || value.is_undefined() {
        result.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(Protocol::Value::null()).0));
        DispatchResponse::success(ret);
        return;
    }
    if value.is_boolean() {
        result.assign(Ptr::to(&mut rt::scoped(FundamentalValue::create(value.as_boolean().value())).0));
        DispatchResponse::success(ret);
        return;
    }
    if value.is_number() {
        let double_value = value.as_number().value();
        result.assign(Ptr::to(&mut rt::scoped(to_protocol_value(double_value)).0));
        DispatchResponse::success(ret);
        return;
    }
    if value.is_string() {
        let string = value.as_string();
        if !budget.take_characters(string) {
            object_too_large_error(ret);
            return;
        }
        {
            rt::object!(String16, t = to_protocol_string(Isolate::get_current(), string));
            rt::scoped!(unique_ptr<StringValue, default_delete<StringValue>>, t_2 = StringValue::create(t));
            result.assign(t_2.p());
        }
        DispatchResponse::success(ret);
        return;
    }
    if value.is_array() {
        let array = value.as_array_();
        rt::scoped!(unique_ptr<ListValue, default_delete<ListValue>>, list_result = unique_ptr::<ListValue, default_delete<ListValue>>::new());
        array_to_protocol_value_impl(ret, context, array, max_depth, budget, list_result.p());
        let _response = rt::guard(ret);
        result.assign(list_result.p());
        core::mem::forget(_response);
        return;
    }
    if value.is_object() {
        let object = value.as_();
        rt::scoped!(unique_ptr<DictionaryValue, default_delete<DictionaryValue>>, dict_result = unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::new());
        object_to_protocol_value_impl(ret, context, object, max_depth, budget, dict_result.p());
        let _response = rt::guard(ret);
        result.assign(dict_result.p());
        core::mem::forget(_response);
        return;
    }
    DispatchResponse::server_error(
        ret,
        Ptr::to(
            &mut rt::scoped(string::with_value(
                c"Object couldn't be returned by value".p(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ),
    );
}

pub unsafe fn array_to_protocol_value(
    ret: Ptr<DispatchResponse>,
    context: Local<Context>,
    array: Local<Array>,
    max_depth: i32,
    result: Ptr<unique_ptr<ListValue, default_delete<ListValue>>>,
) {
    let mut budget = ProtocolValueBudget::new();
    array_to_protocol_value_impl(ret, context, array, max_depth, budget.p(), result);
}

pub unsafe fn object_to_protocol_value(
    ret: Ptr<DispatchResponse>,
    context: Local<Context>,
    object: Local<Object>,
    max_depth: i32,
    result: Ptr<unique_ptr<DictionaryValue, default_delete<DictionaryValue>>>,
) {
    let mut budget = ProtocolValueBudget::new();
    object_to_protocol_value_impl(ret, context, object, max_depth, budget.p(), result);
}

pub unsafe fn to_protocol_value_context_i32_protocol_value_budget(
    ret: Ptr<DispatchResponse>,
    context: Local<Context>,
    value: Local<Value>,
    max_depth: i32,
    budget: Ptr<ProtocolValueBudget>,
    result: Ptr<unique_ptr<Protocol::Value, default_delete<Protocol::Value>>>,
) {
    to_protocol_value_impl(ret, context, value, max_depth, budget, result);
}

pub unsafe fn to_protocol_value_context_i32(
    ret: Ptr<DispatchResponse>,
    context: Local<Context>,
    value: Local<Value>,
    max_depth: i32,
    result: Ptr<unique_ptr<Protocol::Value, default_delete<Protocol::Value>>>,
) {
    let mut budget = ProtocolValueBudget::new();
    to_protocol_value_context_i32_protocol_value_budget(ret, context, value, max_depth, budget.p(), result);
}

pub unsafe fn to_protocol_value_context(
    ret: Ptr<DispatchResponse>,
    context: Local<Context>,
    value: Local<Value>,
    result: Ptr<unique_ptr<Protocol::Value, default_delete<Protocol::Value>>>,
) {
    if value.is_undefined() {
        DispatchResponse::success(ret);
        return;
    }
    to_protocol_value_context_i32(ret, context, value, MAX_PROTOCOL_DEPTH, result);
}

/// WebAssembly memory is organized in pages of size 64KiB.
pub const WASM_PAGE_SIZE: usize = 64 * 1024;

pub unsafe fn client_for(context: Local<Context>) -> Ptr<V8InspectorClient> {
    get_inspector(Isolate::get_current()).cast::<V8InspectorImpl>().client()
}

pub unsafe fn v8_internal_value_type_from(context: Local<Context>, value: Local<Value>) -> V8InternalValueType {
    if !value.is_object() {
        return V8InternalValueType::None;
    }
    let inspector = get_inspector(Isolate::get_current()).cast::<V8InspectorImpl>();
    let context_id = InspectedContext::context_id_with_context(context);
    rt::scoped!(shared_ptr<InspectedContext>, inspected_context = inspector.get_context(context_id));
    if !inspected_context.to_bool() {
        return V8InternalValueType::None;
    }
    inspected_context.get_internal_type(value.as_())
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AbbreviateMode {
    Middle,
    End,
}

pub unsafe fn abbreviate_string(ret: Ptr<String16>, value: Ptr<String16>, mode: AbbreviateMode) {
    let max_length: usize = 100;
    if value.length() <= max_length {
        *ret.m() = String16::new_copy(value);
        return;
    }
    let mut ellipsis: u16 = 0x2026;
    if matches!(mode, AbbreviateMode::Middle) {
        {
            rt::object!(String16, t = value.substring(0, max_length / 2));
            rt::object!(t_2 = String16::construct_with_size(ellipsis.p(), 1));
            rt::object!(
                String16,
                t_3 = value.substring(
                    value.length().wrapping_sub(max_length / 2).wrapping_add(1),
                    (2147483647u32 * 2 + 1) as usize
                )
            );
            String16::concat_string16(ret, t, t_2, t_3);
        }
        return;
    }
    rt::object!(String16, t = value.substring(0, max_length - 1));
    String16::concat_u16(ret, t, ellipsis);
}

pub const MAX_CONSTRUCTOR_NAME_LENGTH: usize = 1000;

pub unsafe fn constructor_name_for_object(ret: Ptr<String16>, isolate: Ptr<Isolate>, object: Local<Object>) {
    to_protocol_string_truncated(ret, isolate, object.get_constructor_name(), MAX_CONSTRUCTOR_NAME_LENGTH);
}

pub unsafe fn description_for_symbol(ret: Ptr<String16>, context: Local<Context>, symbol: Local<Symbol>) {
    let isolate = Isolate::get_current();
    rt::object!(String16, t = to_protocol_string_with_type_check(isolate, symbol.description(isolate)));
    String16::concat::<Ptr<i8>, Ptr<i8>>(ret, c"Symbol(".p(), t, c")".p());
}

pub unsafe fn description_for_bigint(ret: Ptr<String16>, context: Local<Context>, value: Local<BigInt>) {
    let isolate = Isolate::get_current();
    let description = get_bigint_description(isolate, value);
    to_protocol_string(ret, isolate, description);
}

pub unsafe fn description_for_primitive_type(ret: Ptr<String16>, context: Local<Context>, value: Local<Value>) {
    if value.is_undefined() {
        ret.construct_from_str(*REMOTE_OBJECT_TYPE_ENUM_UNDEFINED.p());
        return;
    }
    if (*value.arrow()).is_null() {
        ret.construct_from_str(*SUBTYPE_ENUM_NULL.p());
        return;
    }
    if value.is_boolean() {
        ret.construct_from_str(if value.as_boolean().value() { c"true".p() } else { c"false".p() });
        return;
    }
    if value.is_string() {
        to_protocol_string(ret, Isolate::get_current(), value.as_string());
        return;
    }
    unreachable!()
}

pub unsafe fn description_for_regexp(ret: Ptr<String16>, isolate: Ptr<Isolate>, value: Local<RegExp>) {
    rt::object!(description = String16Builder::construct());
    description.append_i8(b'/' as i8);
    {
        rt::object!(String16, t = to_protocol_string(isolate, value.get_source()));
        description.append(t);
    }
    description.append_i8(b'/' as i8);
    let flags = value.get_flags();
    if (flags & RegExp::HAS_INDICES) as i32 != 0 {
        description.append_i8(b'd' as i8);
    }
    if (flags & RegExp::GLOBAL) as i32 != 0 {
        description.append_i8(b'g' as i8);
    }
    if (flags & RegExp::IGNORE_CASE) as i32 != 0 {
        description.append_i8(b'i' as i8);
    }
    if (flags & RegExp::LINEAR) as i32 != 0 {
        description.append_i8(b'l' as i8);
    }
    if (flags & RegExp::MULTILINE) as i32 != 0 {
        description.append_i8(b'm' as i8);
    }
    if (flags & RegExp::DOT_ALL) as i32 != 0 {
        description.append_i8(b's' as i8);
    }
    if (flags & RegExp::UNICODE) as i32 != 0 {
        description.append_i8(b'u' as i8);
    }
    if (flags & RegExp::UNICODE_SETS) as i32 != 0 {
        description.append_i8(b'v' as i8);
    }
    if (flags & RegExp::STICKY) as i32 != 0 {
        description.append_i8(b'y' as i8);
    }
    description.to_string(ret);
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
    if !object.get_own_property_descriptor(context, Local::from_local(name)).to_local(descriptor.p()) {
        return MaybeLocal::new();
    }
    if !descriptor.is_object() {
        return object.get(context, Local::from_local(name));
    }
    let descriptor_object = descriptor.as_();
    let has_get: Maybe<bool> = {
        rt::temp!(t, String16);
        descriptor_object.has_own_property(
            context,
            Local::from_local(to_v8_string(isolate, {
                t.p().construct_from_str(c"get".p());
                t.live()
            })),
        )
    };
    if has_get.is_nothing() {
        return MaybeLocal::new();
    }
    if !has_get.from_just() {
        return object.get(context, Local::from_local(name));
    }
    if SideEffectCheckScope::is_active(isolate) {
        return MaybeLocal::new();
    }
    let mut get_descriptor = Local::<Value>::new();
    if {
        rt::temp!(t, String16);
        !descriptor_object
            .get(
                context,
                Local::from_local(to_v8_string(isolate, {
                    t.p().construct_from_str(c"get".p());
                    t.live()
                })),
            )
            .to_local(get_descriptor.p())
    } {
        return MaybeLocal::new();
    }
    if !get_descriptor.is_function() || !is_builtin_getter(get_descriptor.as_function()) {
        return MaybeLocal::new();
    }
    object.get(context, Local::from_local(name))
}

/// Build a description from an exception using the following pattern:
///   * The first line is "<name || constructor name>: <message property>". We
///     use the constructor name if the "name" property is "Error". Most custom
///     Error subclasses don't overwrite the "name" property.
///   * The rest is the content of the "stack" property but only with the actual
///     stack trace part.
pub unsafe fn description_for_error(ret: Ptr<String16>, context: Local<Context>, object: Local<Object>) {
    let isolate = Isolate::get_current();
    rt::object!(try_catch = TryCatch::construct(isolate));
    rt::object!(String16, name = constructor_name_for_object(isolate, object));
    let mut name_value = Local::<Value>::new();
    if {
        rt::object!(t = String16::construct_from_str(c"name".p()));
        get_error_property(context, object, to_v8_string(isolate, t)).to_local(name_value.p()) && name_value.is_string()
    } {
        let name_string = name_value.as_string();
        if name_string.length() > 0 && {
            rt::temp!(t, String16);
            !name_string.string_equals(to_v8_string(isolate, {
                t.p().construct_from_str(c"Error".p());
                t.live()
            }))
        } {
            rt::object!(String16, t = to_protocol_string(isolate, name_string));
            name.assign_move(t);
        }
    }
    if try_catch.has_terminated() {
        *ret.m() = String16::new();
        return;
    }
    rt::scoped!(OptionalString16, stack = OptionalString16::new());
    let mut stack_value = Local::<Value>::new();
    if {
        rt::object!(t = String16::construct_from_str(c"stack".p()));
        get_error_property(context, object, to_v8_string(isolate, t)).to_local(stack_value.p())
            && stack_value.is_string()
    } {
        rt::object!(String16, stack_string = to_protocol_string(isolate, stack_value.as_string()));
        let pos: usize = {
            rt::object!(t = String16::construct_from_str(c"\n    at ".p()));
            stack_string.find(t, 0)
        };
        if pos != String16::NOT_FOUND {
            rt::object!(String16, t = stack_string.substring(pos, (2147483647u32 * 2 + 1) as usize));
            stack.assign_value_string16(t);
        }
    }
    if try_catch.has_terminated() {
        *ret.m() = String16::new();
        return;
    }
    rt::scoped!(OptionalString16, message = OptionalString16::new());
    let mut message_value = Local::<Value>::new();
    if {
        rt::object!(t = String16::construct_from_str(c"message".p()));
        get_error_property(context, object, to_v8_string(isolate, t)).to_local(message_value.p())
            && message_value.is_string()
    } {
        rt::object!(String16, msg = to_protocol_string_with_type_check(isolate, message_value));
        if !msg.is_empty() {
            message.assign_value(msg);
        }
    }
    if try_catch.has_terminated() {
        *ret.m() = String16::new();
        return;
    }
    *ret.m() = String16::new_copy(name);
    let _description = rt::guard(ret);
    if __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(&message.base)
        && message.arrow_mut_2().length() > 0
    {
        rt::object!(String16, t = add(c": ".p(), message.deref_mut()));
        ret.add_assign(t);
    }
    if __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(&stack.base)
        && stack.arrow_mut_2().length() > 0
    {
        ret.add_assign(stack.deref_mut());
    }
    core::mem::forget(_description);
}

pub unsafe fn description_for_object(ret: Ptr<String16>, isolate: Ptr<Isolate>, object: Local<Object>) {
    constructor_name_for_object(ret, isolate, object);
}

pub unsafe fn description_for_proxy(ret: Ptr<String16>, isolate: Ptr<Isolate>, proxy: Local<Proxy>) {
    let target = proxy.get_target();
    if target.is_object() {
        {
            rt::object!(String16, t = description_for_object(isolate, target.as_()));
            String16::concat::<Ptr<i8>, Ptr<i8>>(ret, c"Proxy(".p(), t, c")".p());
        }
        return;
    }
    ret.construct_from_str(c"Proxy".p());
}

pub unsafe fn description_for_date(ret: Ptr<String16>, context: Local<Context>, date: Local<Date>) {
    let isolate = Isolate::get_current();
    let description = get_date_description(date);
    to_protocol_string(ret, isolate, description);
}

pub unsafe fn description_for_scope_list(ret: Ptr<String16>, list: Local<Array>) {
    rt::object!(t = String16::from_integer_usize(list.length() as usize));
    String16::concat::<Ptr<i8>, _>(ret, c"Scopes[".p(), t, b']' as i8);
}

pub unsafe fn description_for_scope(ret: Ptr<String16>, context: Local<Context>, object: Local<Object>) {
    let isolate = Isolate::get_current();
    let mut value = Local::<Value>::new();
    if {
        rt::temp!(t, String16);
        !object
            .get_real_named_property(
                context,
                Local::from_local(to_v8_string(isolate, {
                    t.p().construct_from_str(c"description".p());
                    t.live()
                })),
            )
            .to_local(value.p())
    } {
        *ret.m() = String16::new();
        return;
    }
    to_protocol_string_with_type_check(ret, isolate, value);
}

pub unsafe fn description_for_collection(
    ret: Ptr<String16>,
    isolate: Ptr<Isolate>,
    object: Local<Object>,
    length: usize,
) {
    rt::object!(String16, class_name = constructor_name_for_object(isolate, object));
    rt::scoped!(String16, t = String16::new_copy(class_name));
    rt::object!(t_2 = String16::from_integer_usize(length));
    String16::concat_i8(ret, t.p(), b'(' as i8, t_2, b')' as i8);
}

pub unsafe fn description_for_wasm_value_object(
    ret: Ptr<String16>,
    context: Local<Context>,
    object: Local<WasmValueObject>,
) {
    let isolate = Isolate::get_current();
    to_protocol_string(ret, isolate, object.type_());
}

pub unsafe fn description_for_entry(ret: Ptr<String16>, context: Local<Context>, object: Local<Object>) {
    let isolate = Isolate::get_current();
    // Inspector clients can modify the "key" and "value" of entry wrappers, so
    // they might form a cycle, either directly or indirectly (e.g. via properties
    // of other objects). To avoid unbounded recursion between
    // descriptionForEntry() and ValueMirror::create(), break cycles by describing
    // already-active entry wrappers like regular objects instead.
    let mut entry = *ACTIVE_ENTRIES.p();
    while !entry.is_null() {
        if entry.object.strict_equals(Local::from_local_object(object)) {
            description_for_object(ret, isolate, object);
            return;
        }
        entry = entry.previous;
    }
    let current_entry = ActiveEntry { object, previous: *ACTIVE_ENTRIES.p() };
    *ACTIVE_ENTRIES.p().m() = current_entry.p();
    rt::scoped!(String16, key = String16::new());
    let mut tmp = Local::<Value>::new();
    if {
        rt::temp!(t, String16);
        object
            .get_real_named_property(
                context,
                Local::from_local(to_v8_string(isolate, {
                    t.p().construct_from_str(c"key".p());
                    t.live()
                })),
            )
            .to_local(tmp.p())
    } {
        rt::scoped!(unique_ptr<ValueMirror, default_delete<ValueMirror>>, wrapper = ValueMirror::create(context, tmp));
        if wrapper.to_bool() {
            rt::scoped!(unique_ptr<ObjectPreview, default_delete<ObjectPreview>>, preview = unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::new());
            let mut limit: i32 = 5;
            wrapper.dyn_build_entry_preview(context, limit.p(), limit.p(), preview.p());
            if preview.to_bool() {
                {
                    rt::temp!(t, String16);
                    rt::object!(
                        String16,
                        t_2 = preview.get_description({
                            *t.p().m() = String16::new();
                            t.live()
                        })
                    );
                    key.assign_move(t_2);
                }
                if {
                    rt::object!(String16, t = preview.get_type());
                    rt::temp!(t_2, String16);
                    (*t).eq({
                        t_2.p().construct_from_str(*REMOTE_OBJECT_TYPE_ENUM_STRING.p());
                        t_2.live()
                    })
                } {
                    rt::scoped!(String16, t = String16::new_copy(key.p()));
                    rt::object!(String16, t_2 = String16::concat::<i8, i8>(b'"' as i8, t.p(), b'"' as i8));
                    key.assign_move(t_2);
                }
            }
        }
    }
    // Describing the key can terminate execution (e.g. when a side-effect check
    // fails). Don't call into V8 again in that case, since the next V8 API call
    // would clear the pending termination exception.
    rt::scoped!(String16, value = String16::new());
    if !isolate.is_execution_terminating() && {
        rt::temp!(t, String16);
        object
            .get_real_named_property(
                context,
                Local::from_local(to_v8_string(isolate, {
                    t.p().construct_from_str(c"value".p());
                    t.live()
                })),
            )
            .to_local(tmp.p())
    } {
        rt::scoped!(unique_ptr<ValueMirror, default_delete<ValueMirror>>, wrapper = ValueMirror::create(context, tmp));
        if wrapper.to_bool() {
            rt::scoped!(unique_ptr<ObjectPreview, default_delete<ObjectPreview>>, preview = unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::new());
            let mut limit: i32 = 5;
            wrapper.dyn_build_entry_preview(context, limit.p(), limit.p(), preview.p());
            if preview.to_bool() {
                {
                    rt::temp!(t, String16);
                    rt::object!(
                        String16,
                        t_2 = preview.get_description({
                            *t.p().m() = String16::new();
                            t.live()
                        })
                    );
                    value.assign_move(t_2);
                }
                if {
                    rt::object!(String16, t = preview.get_type());
                    rt::temp!(t_2, String16);
                    (*t).eq({
                        t_2.p().construct_from_str(*REMOTE_OBJECT_TYPE_ENUM_STRING.p());
                        t_2.live()
                    })
                } {
                    rt::scoped!(String16, t = String16::new_copy(value.p()));
                    rt::object!(String16, t_2 = String16::concat::<i8, i8>(b'"' as i8, t.p(), b'"' as i8));
                    value.assign_move(t_2);
                }
            }
        }
    }
    *ACTIVE_ENTRIES.p().m() = current_entry.previous;
    if key.length() != 0 {
        rt::object!(String16, t = add(c"{".p(), key.p()));
        rt::temp!(t_2, String16);
        rt::object!(
            String16,
            t_3 = (*t).add({
                t_2.p().construct_from_str(c" => ".p());
                t_2.live()
            })
        );
        rt::object!(String16, t_4 = (*t_3).add(value.p()));
        rt::temp!(t_5, String16);
        (*t_4).add(ret, {
            t_5.p().construct_from_str(c"}".p());
            t_5.live()
        });
    } else {
        *ret.m() = String16::new_copy(value.p());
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
    pub previous: Ptr<ActiveEntry>,
}

rt::thread_local! { pub static ACTIVE_ENTRIES: Ptr<ActiveEntry>; }

pub unsafe fn description_for_function(ret: Ptr<String16>, value: Local<Function>) {
    let isolate = Isolate::get_current();
    let description = get_function_description(value);
    to_protocol_string(ret, isolate, description);
}

pub unsafe fn description_for_private_method_list(ret: Ptr<String16>, list: Local<Array>) {
    rt::object!(t = String16::from_integer_usize(list.length() as usize));
    String16::concat::<Ptr<i8>, _>(ret, c"PrivateMethods[".p(), t, b']' as i8);
}

pub unsafe fn description_for_private_method(ret: Ptr<String16>, context: Local<Context>, object: Local<Object>) {
    let isolate = Isolate::get_current();
    let mut value = Local::<Value>::new();
    if {
        rt::temp!(t, String16);
        !object
            .get_real_named_property(
                context,
                Local::from_local(to_v8_string(isolate, {
                    t.p().construct_from_str(c"value".p());
                    t.live()
                })),
            )
            .to_local(value.p())
    } {
        *ret.m() = String16::new();
        return;
    }
    if !value.is_function() {
        *ret.m() = String16::new();
        return;
    }
    description_for_function(ret, value.as_function());
}

pub unsafe fn description_for_number(ret: Ptr<String16>, value: Local<Number>, unserializable: Ptr<bool>) {
    *unserializable.m() = true;
    let raw_value = value.value();
    if isnan_f64(raw_value) {
        ret.construct_from_str(c"NaN".p());
        return;
    }
    if raw_value == 0.0 && signbit_f64(raw_value) {
        ret.construct_from_str(c"-0".p());
        return;
    }
    if isinf_f64(raw_value) {
        ret.construct_from_str(if signbit_f64(raw_value) { c"-Infinity".p() } else { c"Infinity".p() });
        return;
    }
    *unserializable.m() = false;
    String16::from_double(ret, raw_value);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMirrorBase {
    pub base: ValueMirror,
    pub m_value: Global<Value>,
}

rt::derives!(ValueMirrorBase, base: ValueMirror);

impl ValueMirrorBase {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUE_MIRROR_BASE_VTABLE));
        self.m_value.destroy();
        ValueMirror::destroy(self);
    }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, value: Local<Value>) -> Self {
        let mut this = Self { base: ValueMirror::new(), m_value: Global::with_isolate(isolate, value) };
        this.vptr = Ptr::new(rt::table!(VALUE_MIRROR_BASE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn v8_value(&self, isolate: Ptr<Isolate>) -> Local<Value> { self.m_value.get(isolate) }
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
    type_info: ptr::null(),
    slots: ValueMirrorBaseVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        build_remote_object: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        build_property_preview: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut ValueMirror).build_property_preview(rt::same_bytes(p1), Ptr::new(p2), Ptr::new(p3))
        },
        build_object_preview: |p0, p1, p2, p3, p4, p5| unsafe {
            Ptr::new(p0 as *mut ValueMirror).build_object_preview(
                rt::same_bytes(p1),
                p2,
                Ptr::new(p3),
                Ptr::new(p4),
                Ptr::new(p5),
            )
        },
        build_entry_preview: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut ValueMirror).build_entry_preview(
                rt::same_bytes(p1),
                Ptr::new(p2),
                Ptr::new(p3),
                Ptr::new(p4),
            )
        },
        v8_value: |p0, p1| unsafe { (*p0).v8_value(Ptr::new(p1)) },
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

rt::derives!(PrimitiveValueMirror, base: ValueMirrorBase);

impl PrimitiveValueMirror {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<PrimitiveValueMirrorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m_subtype.destroy();
        self.m_type.destroy();
        ValueMirrorBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, value: Local<Primitive>, type_: Ptr<String16>) -> Self {
        let mut this = Self {
            base: ValueMirrorBase::new(isolate, Local::from_local_primitive(value)),
            m_type: String16::new_copy(type_),
            m_subtype: String16::new(),
        };
        this.vptr = Ptr::new(rt::table!(PRIMITIVE_VALUE_MIRROR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn build_remote_object(
        &self,
        ret: Ptr<DispatchResponse>,
        context: Local<Context>,
        wrap_options: Ptr<WrapOptions>,
        result: Ptr<unique_ptr<RemoteObject, default_delete<RemoteObject>>>,
    ) {
        rt::scoped!(unique_ptr<Protocol::Value, default_delete<Protocol::Value>>, protocol_value = unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::new());
        let value = self.v8_value(Isolate::get_current());
        {
            rt::object!(DispatchResponse, t = to_protocol_value_context(context, value, protocol_value.p()));
        }
        result.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(
                Ptr::to(&mut rt::scoped(RemoteObject::create()).0)
                    .set_type(self.m_type.p())
                    .set_value(unique_ptr::new_move(protocol_value.p()))
                    .build(),
            )
            .0,
        ));
        if (*value.arrow()).is_null() {
            rt::temp!(t, String16);
            result.set_subtype({
                t.p().construct_from_str(*SUBTYPE_ENUM_NULL.p());
                t.live()
            });
        }
        DispatchResponse::success(ret);
    }

    #[inline]
    pub unsafe fn build_entry_preview(
        &self,
        context: Local<Context>,
        name_limit: Ptr<i32>,
        index_limit: Ptr<i32>,
        preview: Ptr<unique_ptr<ObjectPreview, default_delete<ObjectPreview>>>,
    ) {
        let value = self.v8_value(Isolate::get_current());
        {
            rt::scoped!(ObjectPreviewBuilder<0>, t = ObjectPreview::create());
            rt::temp!(t_2, String16);
            rt::scoped!(unique_ptr<ObjectPreview, default_delete<ObjectPreview>>, t_3 = t.set_type(self.m_type.p()).set_description({
                description_for_primitive_type(t_2.p(), context, value);
                t_2.live()
            }).set_overflow(false).set_properties(make_unique(VectorPropertyPreview::new())).build());
            preview.assign_move::<(), (), ()>(t_3.p());
        }
        if (*value.arrow()).is_null() {
            rt::temp!(t, String16);
            preview.set_subtype({
                t.p().construct_from_str(*SUBTYPE_ENUM_NULL.p());
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn build_property_preview(
        &self,
        context: Local<Context>,
        name: Ptr<String16>,
        preview: Ptr<unique_ptr<PropertyPreview, default_delete<PropertyPreview>>>,
    ) {
        let value = self.v8_value(Isolate::get_current());
        {
            rt::scoped!(PropertyPreviewBuilder<0>, t = PropertyPreview::create());
            rt::temp!(t_2, String16);
            rt::temp!(t_3, String16);
            rt::scoped!(unique_ptr<PropertyPreview, default_delete<PropertyPreview>>, t_4 = t.set_name(name).set_value({
                description_for_primitive_type(t_2.p(), context, value);
                abbreviate_string(t_3.p(), t_2.live(), AbbreviateMode::Middle);
                t_3.live()
            }).set_type(self.m_type.p()).build());
            preview.assign_move::<(), (), ()>(t_4.p());
        }
        if (*value.arrow()).is_null() {
            rt::temp!(t, String16);
            preview.set_subtype({
                t.p().construct_from_str(*SUBTYPE_ENUM_NULL.p());
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn build_deep_serialized_value(
        &self,
        ret: Ptr<DispatchResponse>,
        context: Local<Context>,
        max_depth: i32,
        additional_parameters: Local<Object>,
        duplicate_tracker: Ptr<V8SerializationDuplicateTracker>,
        result: Ptr<unique_ptr<DictionaryValue, default_delete<DictionaryValue>>>,
    ) {
        V8DeepSerializer::serialize_v8_value_value(
            ret,
            self.v8_value(Isolate::get_current()),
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
        type_info: ptr::null(),
        slots: PrimitiveValueMirrorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            build_remote_object: |p0, p1, p2, p3, p4| unsafe {
                (*p1).build_remote_object(Ptr::new(p0), rt::same_bytes(p2), Ptr::new(p3), Ptr::new(p4))
            },
            build_property_preview: |p0, p1, p2, p3| unsafe {
                (*p0).build_property_preview(rt::same_bytes(p1), Ptr::new(p2), Ptr::new(p3))
            },
            build_object_preview: |p0, p1, p2, p3, p4, p5| unsafe {
                Ptr::new(p0 as *mut ValueMirror).build_object_preview(
                    rt::same_bytes(p1),
                    p2,
                    Ptr::new(p3),
                    Ptr::new(p4),
                    Ptr::new(p5),
                )
            },
            build_entry_preview: |p0, p1, p2, p3, p4| unsafe {
                (*p0).build_entry_preview(rt::same_bytes(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4))
            },
            v8_value: |p0, p1| unsafe { Ptr::new(p0 as *mut ValueMirrorBase).v8_value(Ptr::new(p1)) },
            build_deep_serialized_value: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                (*p1).build_deep_serialized_value(
                    Ptr::new(p0),
                    rt::same_bytes(p2),
                    p3,
                    rt::same_bytes(p4),
                    Ptr::new(p5),
                    Ptr::new(p6),
                )
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberMirror {
    pub base: ValueMirrorBase,
}

rt::derives!(NumberMirror, base: ValueMirrorBase);

impl NumberMirror {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<NumberMirrorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { ValueMirrorBase::destroy(self); }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, value: Local<Number>) -> Self {
        let mut this = Self { base: ValueMirrorBase::new(isolate, Local::from_local_number(value)) };
        this.vptr = Ptr::new(rt::table!(NUMBER_MIRROR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn build_remote_object(
        &self,
        ret: Ptr<DispatchResponse>,
        context: Local<Context>,
        wrap_options: Ptr<WrapOptions>,
        result: Ptr<unique_ptr<RemoteObject, default_delete<RemoteObject>>>,
    ) {
        let value = self.v8_value(Isolate::get_current()).as_number();
        let mut unserializable = false;
        rt::object!(String16, description_value = description_for_number(value, unserializable.p()));
        {
            rt::scoped!(RemoteObjectBuilder<0>, t = RemoteObject::create());
            rt::temp!(t_2, String16);
            rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, t_3 = t.set_type({
                t_2.p().construct_from_str(*REMOTE_OBJECT_TYPE_ENUM_NUMBER.p());
                t_2.live()
            }).set_description(description_value).build());
            result.assign_move::<(), (), ()>(t_3.p());
        }
        if unserializable {
            result.set_unserializable_value(description_value);
        } else {
            result.set_value(unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(FundamentalValue::create_f64(value.value())).0,
            )));
        }
        DispatchResponse::success(ret);
    }

    #[inline]
    pub unsafe fn build_property_preview(
        &self,
        context: Local<Context>,
        name: Ptr<String16>,
        result: Ptr<unique_ptr<PropertyPreview, default_delete<PropertyPreview>>>,
    ) {
        let value = self.v8_value(Isolate::get_current()).as_number();
        let mut unserializable = false;
        rt::scoped!(PropertyPreviewBuilder<0>, t = PropertyPreview::create());
        rt::temp!(t_3, String16);
        rt::temp!(t_2, String16);
        rt::scoped!(unique_ptr<PropertyPreview, default_delete<PropertyPreview>>, t_4 = t.set_name(name).set_type({
            t_3.p().construct_from_str(*REMOTE_OBJECT_TYPE_ENUM_NUMBER.p());
            t_3.live()
        }).set_value({
            description_for_number(t_2.p(), value, unserializable.p());
            t_2.live()
        }).build());
        result.assign_move::<(), (), ()>(t_4.p());
    }

    #[inline]
    pub unsafe fn build_entry_preview(
        &self,
        context: Local<Context>,
        name_limit: Ptr<i32>,
        index_limit: Ptr<i32>,
        preview: Ptr<unique_ptr<ObjectPreview, default_delete<ObjectPreview>>>,
    ) {
        let value = self.v8_value(Isolate::get_current()).as_number();
        let mut unserializable = false;
        rt::scoped!(ObjectPreviewBuilder<0>, t = ObjectPreview::create());
        rt::temp!(t_3, String16);
        rt::temp!(t_2, String16);
        rt::scoped!(unique_ptr<ObjectPreview, default_delete<ObjectPreview>>, t_4 = t.set_type({
            t_3.p().construct_from_str(*REMOTE_OBJECT_TYPE_ENUM_NUMBER.p());
            t_3.live()
        }).set_description({
            description_for_number(t_2.p(), value, unserializable.p());
            t_2.live()
        }).set_overflow(false).set_properties(make_unique(VectorPropertyPreview::new())).build());
        preview.assign_move::<(), (), ()>(t_4.p());
    }

    #[inline]
    pub unsafe fn build_deep_serialized_value(
        &self,
        ret: Ptr<DispatchResponse>,
        context: Local<Context>,
        max_depth: i32,
        additional_parameters: Local<Object>,
        duplicate_tracker: Ptr<V8SerializationDuplicateTracker>,
        result: Ptr<unique_ptr<DictionaryValue, default_delete<DictionaryValue>>>,
    ) {
        V8DeepSerializer::serialize_v8_value_value(
            ret,
            self.v8_value(Isolate::get_current()),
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
    type_info: ptr::null(),
    slots: NumberMirrorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        build_remote_object: |p0, p1, p2, p3, p4| unsafe {
            (*p1).build_remote_object(Ptr::new(p0), rt::same_bytes(p2), Ptr::new(p3), Ptr::new(p4))
        },
        build_property_preview: |p0, p1, p2, p3| unsafe {
            (*p0).build_property_preview(rt::same_bytes(p1), Ptr::new(p2), Ptr::new(p3))
        },
        build_object_preview: |p0, p1, p2, p3, p4, p5| unsafe {
            Ptr::new(p0 as *mut ValueMirror).build_object_preview(
                rt::same_bytes(p1),
                p2,
                Ptr::new(p3),
                Ptr::new(p4),
                Ptr::new(p5),
            )
        },
        build_entry_preview: |p0, p1, p2, p3, p4| unsafe {
            (*p0).build_entry_preview(rt::same_bytes(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4))
        },
        v8_value: |p0, p1| unsafe { Ptr::new(p0 as *mut ValueMirrorBase).v8_value(Ptr::new(p1)) },
        build_deep_serialized_value: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            (*p1).build_deep_serialized_value(
                Ptr::new(p0),
                rt::same_bytes(p2),
                p3,
                rt::same_bytes(p4),
                Ptr::new(p5),
                Ptr::new(p6),
            )
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntMirror {
    pub base: ValueMirrorBase,
}

rt::derives!(BigIntMirror, base: ValueMirrorBase);

impl BigIntMirror {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<BigIntMirrorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { ValueMirrorBase::destroy(self); }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, value: Local<BigInt>) -> Self {
        let mut this = Self { base: ValueMirrorBase::new(isolate, Local::from_local_bigint(value)) };
        this.vptr = Ptr::new(rt::table!(BIGINT_MIRROR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn build_remote_object(
        &self,
        ret: Ptr<DispatchResponse>,
        context: Local<Context>,
        wrap_options: Ptr<WrapOptions>,
        result: Ptr<unique_ptr<RemoteObject, default_delete<RemoteObject>>>,
    ) {
        let value = self.v8_value(Isolate::get_current()).as_bigint();
        rt::object!(String16, description = description_for_bigint(context, value));
        {
            rt::scoped!(RemoteObjectBuilder<0>, t = RemoteObject::create());
            rt::temp!(t_3, String16);
            rt::temp!(t_2, String16);
            rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, t_4 = t.set_type({
                t_3.p().construct_from_str(*REMOTE_OBJECT_TYPE_ENUM_BIGINT.p());
                t_3.live()
            }).set_unserializable_value(description).set_description({
                abbreviate_string(t_2.p(), description, AbbreviateMode::Middle);
                t_2.live()
            }).build());
            result.assign_move::<(), (), ()>(t_4.p());
        }
        DispatchResponse::success(ret);
    }

    #[inline]
    pub unsafe fn build_property_preview(
        &self,
        context: Local<Context>,
        name: Ptr<String16>,
        preview: Ptr<unique_ptr<PropertyPreview, default_delete<PropertyPreview>>>,
    ) {
        let value = self.v8_value(Isolate::get_current()).as_bigint();
        rt::scoped!(PropertyPreviewBuilder<0>, t = PropertyPreview::create());
        rt::temp!(t_4, String16);
        rt::temp!(t_3, String16);
        rt::temp!(t_2, String16);
        rt::scoped!(unique_ptr<PropertyPreview, default_delete<PropertyPreview>>, t_5 = t.set_name(name).set_type({
            t_4.p().construct_from_str(*REMOTE_OBJECT_TYPE_ENUM_BIGINT.p());
            t_4.live()
        }).set_value({
            description_for_bigint(t_3.p(), context, value);
            abbreviate_string(t_2.p(), t_3.live(), AbbreviateMode::Middle);
            t_2.live()
        }).build());
        preview.assign_move::<(), (), ()>(t_5.p());
    }

    #[inline]
    pub unsafe fn build_entry_preview(
        &self,
        context: Local<Context>,
        name_limit: Ptr<i32>,
        index_limit: Ptr<i32>,
        preview: Ptr<unique_ptr<ObjectPreview, default_delete<ObjectPreview>>>,
    ) {
        let value = self.v8_value(Isolate::get_current()).as_bigint();
        rt::scoped!(ObjectPreviewBuilder<0>, t = ObjectPreview::create());
        rt::temp!(t_4, String16);
        rt::temp!(t_3, String16);
        rt::temp!(t_2, String16);
        rt::scoped!(unique_ptr<ObjectPreview, default_delete<ObjectPreview>>, t_5 = t.set_type({
            t_4.p().construct_from_str(*REMOTE_OBJECT_TYPE_ENUM_BIGINT.p());
            t_4.live()
        }).set_description({
            description_for_bigint(t_3.p(), context, value);
            abbreviate_string(t_2.p(), t_3.live(), AbbreviateMode::Middle);
            t_2.live()
        }).set_overflow(false).set_properties(make_unique(VectorPropertyPreview::new())).build());
        preview.assign_move::<(), (), ()>(t_5.p());
    }

    #[inline]
    pub unsafe fn build_deep_serialized_value(
        &self,
        ret: Ptr<DispatchResponse>,
        context: Local<Context>,
        max_depth: i32,
        additional_parameters: Local<Object>,
        duplicate_tracker: Ptr<V8SerializationDuplicateTracker>,
        result: Ptr<unique_ptr<DictionaryValue, default_delete<DictionaryValue>>>,
    ) {
        V8DeepSerializer::serialize_v8_value_value(
            ret,
            self.v8_value(Isolate::get_current()),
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
    type_info: ptr::null(),
    slots: BigIntMirrorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        build_remote_object: |p0, p1, p2, p3, p4| unsafe {
            (*p1).build_remote_object(Ptr::new(p0), rt::same_bytes(p2), Ptr::new(p3), Ptr::new(p4))
        },
        build_property_preview: |p0, p1, p2, p3| unsafe {
            (*p0).build_property_preview(rt::same_bytes(p1), Ptr::new(p2), Ptr::new(p3))
        },
        build_object_preview: |p0, p1, p2, p3, p4, p5| unsafe {
            Ptr::new(p0 as *mut ValueMirror).build_object_preview(
                rt::same_bytes(p1),
                p2,
                Ptr::new(p3),
                Ptr::new(p4),
                Ptr::new(p5),
            )
        },
        build_entry_preview: |p0, p1, p2, p3, p4| unsafe {
            (*p0).build_entry_preview(rt::same_bytes(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4))
        },
        v8_value: |p0, p1| unsafe { Ptr::new(p0 as *mut ValueMirrorBase).v8_value(Ptr::new(p1)) },
        build_deep_serialized_value: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            (*p1).build_deep_serialized_value(
                Ptr::new(p0),
                rt::same_bytes(p2),
                p3,
                rt::same_bytes(p4),
                Ptr::new(p5),
                Ptr::new(p6),
            )
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SymbolMirror {
    pub base: ValueMirrorBase,
}

rt::derives!(SymbolMirror, base: ValueMirrorBase);

impl SymbolMirror {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<SymbolMirrorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { ValueMirrorBase::destroy(self); }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, value: Local<Symbol>) -> Self {
        let mut this = Self { base: ValueMirrorBase::new(isolate, Local::from_local_symbol(value)) };
        this.vptr = Ptr::new(rt::table!(SYMBOL_MIRROR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn build_remote_object(
        &self,
        ret: Ptr<DispatchResponse>,
        context: Local<Context>,
        wrap_options: Ptr<WrapOptions>,
        result: Ptr<unique_ptr<RemoteObject, default_delete<RemoteObject>>>,
    ) {
        if matches!(wrap_options.mode, WrapMode::Json) {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Object couldn't be returned by value".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        let value = self.v8_value(Isolate::get_current()).as_symbol();
        {
            rt::scoped!(RemoteObjectBuilder<0>, t = RemoteObject::create());
            rt::temp!(t_3, String16);
            rt::temp!(t_2, String16);
            rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, t_4 = t.set_type({
                t_3.p().construct_from_str(*REMOTE_OBJECT_TYPE_ENUM_SYMBOL.p());
                t_3.live()
            }).set_description({
                description_for_symbol(t_2.p(), context, value);
                t_2.live()
            }).build());
            result.assign_move::<(), (), ()>(t_4.p());
        }
        DispatchResponse::success(ret);
    }

    #[inline]
    pub unsafe fn build_property_preview(
        &self,
        context: Local<Context>,
        name: Ptr<String16>,
        preview: Ptr<unique_ptr<PropertyPreview, default_delete<PropertyPreview>>>,
    ) {
        let value = self.v8_value(Isolate::get_current()).as_symbol();
        rt::scoped!(PropertyPreviewBuilder<0>, t = PropertyPreview::create());
        rt::temp!(t_4, String16);
        rt::temp!(t_3, String16);
        rt::temp!(t_2, String16);
        rt::scoped!(unique_ptr<PropertyPreview, default_delete<PropertyPreview>>, t_5 = t.set_name(name).set_type({
            t_4.p().construct_from_str(*REMOTE_OBJECT_TYPE_ENUM_SYMBOL.p());
            t_4.live()
        }).set_value({
            description_for_symbol(t_3.p(), context, value);
            abbreviate_string(t_2.p(), t_3.live(), AbbreviateMode::End);
            t_2.live()
        }).build());
        preview.assign_move::<(), (), ()>(t_5.p());
    }

    #[inline]
    pub unsafe fn build_entry_preview(
        &self,
        context: Local<Context>,
        name_limit: Ptr<i32>,
        index_limit: Ptr<i32>,
        preview: Ptr<unique_ptr<ObjectPreview, default_delete<ObjectPreview>>>,
    ) {
        let value = self.v8_value(Isolate::get_current()).as_symbol();
        rt::scoped!(ObjectPreviewBuilder<0>, t = ObjectPreview::create());
        rt::temp!(t_3, String16);
        rt::temp!(t_2, String16);
        rt::scoped!(unique_ptr<ObjectPreview, default_delete<ObjectPreview>>, t_4 = t.set_type({
            t_3.p().construct_from_str(*REMOTE_OBJECT_TYPE_ENUM_SYMBOL.p());
            t_3.live()
        }).set_description({
            description_for_symbol(t_2.p(), context, value);
            t_2.live()
        }).set_overflow(false).set_properties(make_unique(VectorPropertyPreview::new())).build());
        preview.assign_move::<(), (), ()>(t_4.p());
    }

    #[inline]
    pub unsafe fn build_deep_serialized_value(
        &self,
        ret: Ptr<DispatchResponse>,
        context: Local<Context>,
        max_depth: i32,
        additional_parameters: Local<Object>,
        duplicate_tracker: Ptr<V8SerializationDuplicateTracker>,
        result: Ptr<unique_ptr<DictionaryValue, default_delete<DictionaryValue>>>,
    ) {
        V8DeepSerializer::serialize_v8_value_value(
            ret,
            self.v8_value(Isolate::get_current()),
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
    type_info: ptr::null(),
    slots: SymbolMirrorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        build_remote_object: |p0, p1, p2, p3, p4| unsafe {
            (*p1).build_remote_object(Ptr::new(p0), rt::same_bytes(p2), Ptr::new(p3), Ptr::new(p4))
        },
        build_property_preview: |p0, p1, p2, p3| unsafe {
            (*p0).build_property_preview(rt::same_bytes(p1), Ptr::new(p2), Ptr::new(p3))
        },
        build_object_preview: |p0, p1, p2, p3, p4, p5| unsafe {
            Ptr::new(p0 as *mut ValueMirror).build_object_preview(
                rt::same_bytes(p1),
                p2,
                Ptr::new(p3),
                Ptr::new(p4),
                Ptr::new(p5),
            )
        },
        build_entry_preview: |p0, p1, p2, p3, p4| unsafe {
            (*p0).build_entry_preview(rt::same_bytes(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4))
        },
        v8_value: |p0, p1| unsafe { Ptr::new(p0 as *mut ValueMirrorBase).v8_value(Ptr::new(p1)) },
        build_deep_serialized_value: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            (*p1).build_deep_serialized_value(
                Ptr::new(p0),
                rt::same_bytes(p2),
                p3,
                rt::same_bytes(p4),
                Ptr::new(p5),
                Ptr::new(p6),
            )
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

rt::derives!(LocationMirror, base: ValueMirrorBase);

impl LocationMirror {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<LocationMirrorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { ValueMirrorBase::destroy(self); }

    #[inline]
    pub unsafe fn create(function: Local<Function>) -> unique_ptr<Self, default_delete<Self>> {
        Self::create_object(
            Local::from_local_function(function),
            function.script_id(),
            function.get_script_line_number(),
            function.get_script_column_number(),
        )
    }

    #[inline]
    pub unsafe fn create_for_generator(value: Local<Object>) -> unique_ptr<Self, default_delete<Self>> {
        let generator_object = GeneratorObject::cast(Local::from_local_object(value));
        if !generator_object.is_suspended() {
            return Self::create(generator_object.function());
        }
        let mut script = Local::<Script>::new();
        if !generator_object.script().to_local(script.p()) {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        let suspended_location = generator_object.suspended_location();
        Self::create_object(
            value,
            script.id(),
            suspended_location.get_line_number(),
            suspended_location.get_column_number(),
        )
    }

    #[inline]
    pub unsafe fn build_remote_object(
        &self,
        ret: Ptr<DispatchResponse>,
        context: Local<Context>,
        wrap_options: Ptr<WrapOptions>,
        result: Ptr<unique_ptr<RemoteObject, default_delete<RemoteObject>>>,
    ) {
        rt::scoped!(unique_ptr<DictionaryValue, default_delete<DictionaryValue>>, location = DictionaryValue::create());
        {
            rt::temp!(t, String16);
            rt::temp!(t_2, String16);
            location.set_string(
                {
                    t.p().construct_from_str(c"scriptId".p());
                    t.live()
                },
                {
                    String16::from_integer(t_2.p(), self.m_script_id);
                    t_2.live()
                },
            );
        }
        {
            rt::temp!(t, String16);
            location.set_integer(
                {
                    t.p().construct_from_str(c"lineNumber".p());
                    t.live()
                },
                self.m_line_number,
            );
        }
        {
            rt::temp!(t, String16);
            location.set_integer(
                {
                    t.p().construct_from_str(c"columnNumber".p());
                    t.live()
                },
                self.m_column_number,
            );
        }
        {
            rt::scoped!(RemoteObjectBuilder<0>, t = RemoteObject::create());
            rt::temp!(t_2, String16);
            rt::temp!(t_3, String16);
            rt::temp!(t_4, String16);
            rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, t_5 = t.set_type({
                t_2.p().construct_from_str(*REMOTE_OBJECT_TYPE_ENUM_OBJECT.p());
                t_2.live()
            }).set_subtype({
                t_3.p().construct_from_str(c"internal#location".p());
                t_3.live()
            }).set_description({
                t_4.p().construct_from_str(c"Object".p());
                t_4.live()
            }).set_value(unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::from_unique_ptr(location.p())).build());
            result.assign_move::<(), (), ()>(t_5.p());
        }
        DispatchResponse::success(ret);
    }

    #[inline]
    pub unsafe fn build_deep_serialized_value(
        &self,
        ret: Ptr<DispatchResponse>,
        context: Local<Context>,
        max_depth: i32,
        additional_parameters: Local<Object>,
        duplicate_tracker: Ptr<V8SerializationDuplicateTracker>,
        result: Ptr<unique_ptr<DictionaryValue, default_delete<DictionaryValue>>>,
    ) {
        let mut is_known = false;
        let value = self.v8_value(Isolate::get_current());
        result.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(duplicate_tracker.link_existing_or_create(value, is_known.p())).0,
        ));
        // Fail serialization if duplicate tracker Map operations threw.
        if !result.to_bool() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"exception during deep serialization".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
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
            result.set_string(
                {
                    t.p().construct_from_str(c"type".p());
                    t.live()
                },
                {
                    t_2.p().construct_from_str(*TYPE_ENUM_OBJECT.p());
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
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        if line_number == *LINE_OFFSET_NOT_FOUND.p() || column_number == *LINE_OFFSET_NOT_FOUND.p() {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        unique_ptr::with_ptr(rt::new_at(
            rt::operator_new(size_of::<Self>()).cast::<Self>(),
            Self::new(value, script_id, line_number, column_number),
        ))
    }

    #[inline]
    pub unsafe fn new(value: Local<Object>, script_id: i32, line_number: i32, column_number: i32) -> Self {
        let mut this = Self {
            base: ValueMirrorBase::new(Isolate::get_current(), Local::from_local_object(value)),
            m_script_id: script_id,
            m_line_number: line_number,
            m_column_number: column_number,
        };
        this.vptr = Ptr::new(rt::table!(LOCATION_MIRROR_VTABLE));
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
    type_info: ptr::null(),
    slots: LocationMirrorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        build_remote_object: |p0, p1, p2, p3, p4| unsafe {
            (*p1).build_remote_object(Ptr::new(p0), rt::same_bytes(p2), Ptr::new(p3), Ptr::new(p4))
        },
        build_property_preview: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut ValueMirror).build_property_preview(rt::same_bytes(p1), Ptr::new(p2), Ptr::new(p3))
        },
        build_object_preview: |p0, p1, p2, p3, p4, p5| unsafe {
            Ptr::new(p0 as *mut ValueMirror).build_object_preview(
                rt::same_bytes(p1),
                p2,
                Ptr::new(p3),
                Ptr::new(p4),
                Ptr::new(p5),
            )
        },
        build_entry_preview: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut ValueMirror).build_entry_preview(
                rt::same_bytes(p1),
                Ptr::new(p2),
                Ptr::new(p3),
                Ptr::new(p4),
            )
        },
        v8_value: |p0, p1| unsafe { Ptr::new(p0 as *mut ValueMirrorBase).v8_value(Ptr::new(p1)) },
        build_deep_serialized_value: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            (*p1).build_deep_serialized_value(
                Ptr::new(p0),
                rt::same_bytes(p2),
                p3,
                rt::same_bytes(p4),
                Ptr::new(p5),
                Ptr::new(p6),
            )
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionMirror {
    pub base: ValueMirrorBase,
}

rt::derives!(FunctionMirror, base: ValueMirrorBase);

impl FunctionMirror {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<FunctionMirrorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { ValueMirrorBase::destroy(self); }

    #[inline]
    pub unsafe fn new(value: Local<Function>) -> Self {
        let mut this = Self { base: ValueMirrorBase::new(Isolate::get_current(), Local::from_local_function(value)) };
        this.vptr = Ptr::new(rt::table!(FUNCTION_MIRROR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn build_remote_object(
        &self,
        ret: Ptr<DispatchResponse>,
        context: Local<Context>,
        wrap_options: Ptr<WrapOptions>,
        result: Ptr<unique_ptr<RemoteObject, default_delete<RemoteObject>>>,
    ) {
        let value = self.v8_value(Isolate::get_current()).as_function();
        // TODO(alph): drop this functionality.
        if matches!(wrap_options.mode, WrapMode::Json) {
            rt::scoped!(unique_ptr<Protocol::Value, default_delete<Protocol::Value>>, protocol_value = unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::new());
            to_protocol_value_context(ret, context, Local::from_local_function(value), protocol_value.p());
            let _response = rt::guard(ret);
            if !ret.is_success() {
                core::mem::forget(_response);
                return;
            }
            rt::scoped!(RemoteObjectBuilder<0>, t = RemoteObject::create());
            rt::temp!(t_2, String16);
            rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, t_3 = t.set_type({
                t_2.p().construct_from_str(*REMOTE_OBJECT_TYPE_ENUM_FUNCTION.p());
                t_2.live()
            }).set_value(unique_ptr::new_move(protocol_value.p())).build());
            result.assign_move::<(), (), ()>(t_3.p());
        } else {
            rt::scoped!(RemoteObjectBuilder<0>, t = RemoteObject::create());
            rt::temp!(t_2, String16);
            rt::temp!(t_3, String16);
            rt::temp!(t_4, String16);
            rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, t_5 = t.set_type({
                t_2.p().construct_from_str(*REMOTE_OBJECT_TYPE_ENUM_FUNCTION.p());
                t_2.live()
            }).set_class_name({
                constructor_name_for_object(t_3.p(), Isolate::get_current(), Local::from_local_function(value));
                t_3.live()
            }).set_description({
                description_for_function(t_4.p(), value);
                t_4.live()
            }).build());
            result.assign_move::<(), (), ()>(t_5.p());
        }
        DispatchResponse::success(ret);
    }

    #[inline]
    pub unsafe fn build_property_preview(
        &self,
        context: Local<Context>,
        name: Ptr<String16>,
        result: Ptr<unique_ptr<PropertyPreview, default_delete<PropertyPreview>>>,
    ) {
        rt::scoped!(PropertyPreviewBuilder<0>, t = PropertyPreview::create());
        rt::temp!(t_2, String16);
        rt::temp!(t_3, String16);
        rt::scoped!(unique_ptr<PropertyPreview, default_delete<PropertyPreview>>, t_4 = t.set_name(name).set_type({
            t_2.p().construct_from_str(*REMOTE_OBJECT_TYPE_ENUM_FUNCTION.p());
            t_2.live()
        }).set_value({
            *t_3.p().m() = String16::new();
            t_3.live()
        }).build());
        result.assign_move::<(), (), ()>(t_4.p());
    }

    #[inline]
    pub unsafe fn build_entry_preview(
        &self,
        context: Local<Context>,
        name_limit: Ptr<i32>,
        index_limit: Ptr<i32>,
        preview: Ptr<unique_ptr<ObjectPreview, default_delete<ObjectPreview>>>,
    ) {
        let value = self.v8_value(Isolate::get_current()).as_function();
        rt::scoped!(ObjectPreviewBuilder<0>, t = ObjectPreview::create());
        rt::temp!(t_3, String16);
        rt::temp!(t_2, String16);
        rt::scoped!(unique_ptr<ObjectPreview, default_delete<ObjectPreview>>, t_4 = t.set_type({
            t_3.p().construct_from_str(*REMOTE_OBJECT_TYPE_ENUM_FUNCTION.p());
            t_3.live()
        }).set_description({
            description_for_function(t_2.p(), value);
            t_2.live()
        }).set_overflow(false).set_properties(make_unique(VectorPropertyPreview::new())).build());
        preview.assign_move::<(), (), ()>(t_4.p());
    }

    #[inline]
    pub unsafe fn build_deep_serialized_value(
        &self,
        ret: Ptr<DispatchResponse>,
        context: Local<Context>,
        max_depth: i32,
        additional_parameters: Local<Object>,
        duplicate_tracker: Ptr<V8SerializationDuplicateTracker>,
        result: Ptr<unique_ptr<DictionaryValue, default_delete<DictionaryValue>>>,
    ) {
        V8DeepSerializer::serialize_v8_value_value(
            ret,
            self.v8_value(Isolate::get_current()),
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
    type_info: ptr::null(),
    slots: FunctionMirrorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        build_remote_object: |p0, p1, p2, p3, p4| unsafe {
            (*p1).build_remote_object(Ptr::new(p0), rt::same_bytes(p2), Ptr::new(p3), Ptr::new(p4))
        },
        build_property_preview: |p0, p1, p2, p3| unsafe {
            (*p0).build_property_preview(rt::same_bytes(p1), Ptr::new(p2), Ptr::new(p3))
        },
        build_object_preview: |p0, p1, p2, p3, p4, p5| unsafe {
            Ptr::new(p0 as *mut ValueMirror).build_object_preview(
                rt::same_bytes(p1),
                p2,
                Ptr::new(p3),
                Ptr::new(p4),
                Ptr::new(p5),
            )
        },
        build_entry_preview: |p0, p1, p2, p3, p4| unsafe {
            (*p0).build_entry_preview(rt::same_bytes(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4))
        },
        v8_value: |p0, p1| unsafe { Ptr::new(p0 as *mut ValueMirrorBase).v8_value(Ptr::new(p1)) },
        build_deep_serialized_value: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            (*p1).build_deep_serialized_value(
                Ptr::new(p0),
                rt::same_bytes(p2),
                p3,
                rt::same_bytes(p4),
                Ptr::new(p5),
                Ptr::new(p6),
            )
        },
    },
},));

pub unsafe fn is_array_like(context: Local<Context>, object: Local<Object>, length: Ptr<usize>) -> bool {
    if object.is_array() {
        *length.m() = object.as_array_().length() as usize;
        return true;
    }
    if object.is_arguments_object() {
        let isolate = Isolate::get_current();
        rt::object!(try_catch = TryCatch::construct(isolate));
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
        let mut length_descriptor = Local::<Value>::new();
        if {
            rt::temp!(t, String16);
            !object
                .get_own_property_descriptor(
                    context,
                    Local::from_local(to_v8_string(isolate, {
                        t.p().construct_from_str(c"length".p());
                        t.live()
                    })),
                )
                .to_local(length_descriptor.p())
        } {
            return false;
        }
        let mut length_value = Local::<Value>::new();
        if {
            rt::temp!(t, String16);
            !length_descriptor.is_object()
                || !length_descriptor
                    .as_()
                    .get(
                        context,
                        Local::from_local(to_v8_string(isolate, {
                            t.p().construct_from_str(c"value".p());
                            t.live()
                        })),
                    )
                    .to_local(length_value.p())
                || !length_value.is_uint32()
        } {
            return false;
        }
        *length.m() = length_value.as_uint32().value() as usize;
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
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { key: unique_ptr::new_move(other.key.p()), value: unique_ptr::new_move(other.value.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.value.destroy::<(), (), (), ()>();
        self.key.destroy::<(), (), (), ()>();
    }
}

rt::forward!(EntryMirror as NewWithZone<Ptr<EntryMirror>, false, (), (), (), false>: new(other: Ptr<EntryMirror>) -> Self = Self::new_move);

impl EntryMirror {
    #[inline]
    pub unsafe fn get_entries(
        context: Local<Context>,
        object: Local<Object>,
        limit: usize,
        overflow: Ptr<bool>,
        mirrors: Ptr<vector<Self, allocator<Self>>>,
    ) -> bool {
        let isolate = Isolate::get_current();
        let mut is_key_value = false;
        let mut entries = Local::<Array>::new();
        if !object.preview_entries(is_key_value.p()).to_local(entries.p()) {
            return false;
        }
        let mut i: u32 = 0;
        while i < entries.length() {
            'next: {
                let mut tmp = Local::<Value>::new();
                rt::scoped!(unique_ptr<ValueMirror, default_delete<ValueMirror>>, key_mirror = unique_ptr::<ValueMirror, default_delete<ValueMirror>>::new());
                if is_key_value && entries.get_u32(context, i).to_local(tmp.p()) {
                    key_mirror.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(ValueMirror::create(context, tmp)).0));
                    // Creating the mirror can run JavaScript, which might terminate
                    // execution. Don't call into V8 anymore in that case, since the next
                    // V8 API call would clear the pending termination exception.
                    if isolate.is_execution_terminating() {
                        return false;
                    }
                }
                rt::scoped!(unique_ptr<ValueMirror, default_delete<ValueMirror>>, value_mirror = unique_ptr::<ValueMirror, default_delete<ValueMirror>>::new());
                if entries.get_u32(context, if is_key_value { i + 1 } else { i }).to_local(tmp.p()) {
                    value_mirror
                        .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(ValueMirror::create(context, tmp)).0));
                    if isolate.is_execution_terminating() {
                        return false;
                    }
                }
                if !value_mirror.to_bool() {
                    break 'next;
                }
                if mirrors.size() == limit {
                    *overflow.m() = true;
                    return true;
                }
                mirrors.emplace_back_with_arg_2::<Self, Self>(Ptr::to(
                    &mut rt::scoped(Self {
                        key: unique_ptr::new_move(key_mirror.p()),
                        value: unique_ptr::new_move(value_mirror.p()),
                    })
                    .0,
                ));
            }
            i = i.wrapping_add(if is_key_value { 2i32 } else { 1i32 } as u32);
        }
        !mirrors.empty()
    }
}

impl rt::Destroy for EntryMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut EntryMirror) { EntryMirror::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreviewPropertyAccumulator {
    pub base: ValueMirrorPropertyAccumulator,
    pub m_isolate: Ptr<Isolate>,
    pub m_blocklist: vector<String16, allocator<String16>>,
    pub m_skip_index: i32,
    pub m_name_limit: Ptr<i32>,
    pub m_index_limit: Ptr<i32>,
    pub m_overflow: Ptr<bool>,
    pub m_mirrors: Ptr<vector<PropertyMirror, allocator<PropertyMirror>>>,
}

rt::derives!(PreviewPropertyAccumulator, base: ValueMirrorPropertyAccumulator);

impl PreviewPropertyAccumulator {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PREVIEW_PROPERTY_ACCUMULATOR_VTABLE));
        self.m_blocklist.destroy_2();
        ValueMirrorPropertyAccumulator::destroy(self);
    }

    #[inline]
    pub unsafe fn new(
        isolate: Ptr<Isolate>,
        blocklist: Ptr<vector<String16, allocator<String16>>>,
        skip_index: i32,
        name_limit: Ptr<i32>,
        index_limit: Ptr<i32>,
        overflow: Ptr<bool>,
        mirrors: Ptr<vector<PropertyMirror, allocator<PropertyMirror>>>,
    ) -> Self {
        let mut this = Self {
            base: ValueMirrorPropertyAccumulator::new(),
            m_isolate: isolate,
            m_blocklist: vector::new_copy_vector(blocklist),
            m_skip_index: skip_index,
            m_name_limit: name_limit,
            m_index_limit: index_limit,
            m_overflow: overflow,
            m_mirrors: mirrors,
        };
        this.vptr = Ptr::new(rt::table!(PREVIEW_PROPERTY_ACCUMULATOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn add(&self, mirror: Ptr<PropertyMirror>) -> bool {
        if mirror.exception.to_bool() {
            return true;
        }
        if (!mirror.getter.to_bool()
            || !mirror.getter.arrow().cast::<ValueMirrorBase>().v8_value(self.m_isolate).is_function())
            && !mirror.value.to_bool()
        {
            return true;
        }
        if !mirror.is_own && !mirror.is_synthetic {
            return true;
        }
        if !eq_wrap_iter(
            find_ptr_wrap_iter(self.m_blocklist.begin_mut(), self.m_blocklist.end_mut(), mirror.name.p()),
            self.m_blocklist.end_mut(),
        ) {
            return true;
        }
        if mirror.is_index && self.m_skip_index > 0 {
            self.m().m_skip_index = self.m_skip_index.wrapping_sub(1);
            if self.m_skip_index > 0 {
                return true;
            }
        }
        let limit: Ptr<i32> = if mirror.is_index { self.m_index_limit } else { self.m_name_limit };
        if *limit == 0 {
            *self.m_overflow.m() = true;
            return false;
        }
        *limit.m() = (*limit).wrapping_sub(1);
        self.m_mirrors.push_back_move_2(mirror);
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
    unsafe fn destroy(this: *mut PreviewPropertyAccumulator) { PreviewPropertyAccumulator::destroy(&*this) }
}

pub static PREVIEW_PROPERTY_ACCUMULATOR_VTABLE: rt::Const<(rt::VTable<PreviewPropertyAccumulatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PreviewPropertyAccumulatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            add: |p0, p1| unsafe { (*p0).add(Ptr::new(p1)) },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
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
        rt::scoped!(unique_ptr<StringBuffer, default_delete<StringBuffer>>, client_subtype = client_for(context).dyn_value_subtype(Local::from_local_object(object)));
        if {
            let mut t = rt::room!(StringView);
            client_subtype.to_bool() && {
                t = client_subtype.string();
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

pub unsafe fn get_internal_properties_for_preview(
    context: Local<Context>,
    object: Local<Object>,
    name_limit: Ptr<i32>,
    overflow: Ptr<bool>,
    properties: Ptr<vector<InternalPropertyMirror, allocator<InternalPropertyMirror>>>,
) {
    rt::scoped!(vector<InternalPropertyMirror, allocator<InternalPropertyMirror>>, mirrors = vector::<InternalPropertyMirror, allocator<InternalPropertyMirror>>::new());
    ValueMirror::get_internal_properties(context, object, mirrors.p());
    rt::scoped!(vector<String16, allocator<String16>>, allowlist = vector::<String16, allocator<String16>>::new());
    if object.is_boolean_object()
        || object.is_number_object()
        || object.is_string_object()
        || object.is_symbol_object()
        || object.is_bigint_object()
    {
        allowlist.emplace_back_with_arg_2::<Ptr<[i8; 19]>, [i8; 19]>(Ptr::new(rt::literal(b"[[PrimitiveValue]]\0")));
    } else if object.is_promise() {
        allowlist.emplace_back_with_arg_2::<Ptr<[i8; 17]>, [i8; 17]>(Ptr::new(rt::literal(b"[[PromiseState]]\0")));
        allowlist.emplace_back_with_arg_2::<Ptr<[i8; 18]>, [i8; 18]>(Ptr::new(rt::literal(b"[[PromiseResult]]\0")));
    } else if object.is_generator_object() {
        allowlist.emplace_back_with_arg_2::<Ptr<[i8; 19]>, [i8; 19]>(Ptr::new(rt::literal(b"[[GeneratorState]]\0")));
    } else if object.is_weak_ref() {
        allowlist.emplace_back_with_arg_2::<Ptr<[i8; 18]>, [i8; 18]>(Ptr::new(rt::literal(b"[[WeakRefTarget]]\0")));
    } else if object.is_module_namespace_object() {
        // Having it in the preview lets the front-end tell an unevaluated namespace
        // from an evaluated one without a second round trip.
        allowlist.emplace_back_with_arg_2::<Ptr<[i8; 17]>, [i8; 17]>(Ptr::new(rt::literal(b"[[ModuleStatus]]\0")));
    }
    for mirror in rt::each(mirrors.begin_mut().__i, mirrors.end_mut().__i) {
        if eq_wrap_iter(
            find_ptr_wrap_iter(allowlist.begin_mut(), allowlist.end_mut(), mirror.name.p()),
            allowlist.end_mut(),
        ) {
            continue;
        }
        if *name_limit == 0 {
            *overflow.m() = true;
            return;
        }
        *name_limit.m() = (*name_limit).wrapping_sub(1);
        properties.push_back_move_2(mirror);
    }
}

pub unsafe fn get_private_properties_for_preview(
    context: Local<Context>,
    object: Local<Object>,
    name_limit: Ptr<i32>,
    overflow: Ptr<bool>,
    private_properties: Ptr<VectorPropertyPreview>,
) {
    rt::object!(vector<PrivatePropertyMirror, allocator<PrivatePropertyMirror>>, mirrors = ValueMirror::get_private_properties(context, object, /* accessPropertiesOnly */ false));
    for mirror in rt::each(mirrors.begin_mut().__i, mirrors.end_mut().__i) {
        rt::scoped!(unique_ptr<PropertyPreview, default_delete<PropertyPreview>>, property_preview = unique_ptr::<PropertyPreview, default_delete<PropertyPreview>>::new());
        if mirror.value.to_bool() {
            mirror.value.dyn_build_property_preview(context, mirror.name.p(), property_preview.p());
        } else {
            rt::scoped!(PropertyPreviewBuilder<0>, t = PropertyPreview::create());
            rt::temp!(t_2, String16);
            rt::scoped!(unique_ptr<PropertyPreview, default_delete<PropertyPreview>>, t_3 = t.set_name(mirror.name.p()).set_type({
                t_2.p().construct_from_str(*TYPE_ENUM_ACCESSOR.p());
                t_2.live()
            }).build());
            property_preview.assign_move::<(), (), ()>(t_3.p());
        }
        if !property_preview.to_bool() {
            continue;
        }
        if *name_limit == 0 {
            *overflow.m() = true;
            return;
        }
        *name_limit.m() = (*name_limit).wrapping_sub(1);
        private_properties.emplace_back_with_arg::<unique_ptr<PropertyPreview, default_delete<PropertyPreview>>, _>(
            property_preview.p(),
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

rt::derives!(ObjectMirror, base: ValueMirrorBase);

impl ObjectMirror {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ObjectMirrorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m_subtype.destroy();
        self.m_description.destroy();
        ValueMirrorBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(value: Local<Object>, description: Ptr<String16>) -> Self {
        let mut this = Self {
            base: ValueMirrorBase::new(Isolate::get_current(), Local::from_local_object(value)),
            m_description: String16::new_copy(description),
            m_has_subtype: false,
            m_subtype: String16::new(),
        };
        this.vptr = Ptr::new(rt::table!(OBJECT_MIRROR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn with_description(value: Local<Object>, subtype: Ptr<String16>, description: Ptr<String16>) -> Self {
        let mut this = Self {
            base: ValueMirrorBase::new(Isolate::get_current(), Local::from_local_object(value)),
            m_description: String16::new_copy(description),
            m_has_subtype: true,
            m_subtype: String16::new_copy(subtype),
        };
        this.vptr = Ptr::new(rt::table!(OBJECT_MIRROR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn build_remote_object(
        &self,
        ret: Ptr<DispatchResponse>,
        context: Local<Context>,
        wrap_options: Ptr<WrapOptions>,
        result: Ptr<unique_ptr<RemoteObject, default_delete<RemoteObject>>>,
    ) {
        let isolate = Isolate::get_current();
        if isolate.is_execution_terminating() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"Execution was terminated".p(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        let value = self.v8_value(isolate).as_();
        if matches!(wrap_options.mode, WrapMode::Json) {
            rt::scoped!(unique_ptr<Protocol::Value, default_delete<Protocol::Value>>, protocol_value = unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::new());
            to_protocol_value_context(ret, context, Local::from_local_object(value), protocol_value.p());
            let _response = rt::guard(ret);
            if !ret.is_success() {
                core::mem::forget(_response);
                return;
            }
            rt::scoped!(RemoteObjectBuilder<0>, t = RemoteObject::create());
            rt::temp!(t_2, String16);
            rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, t_3 = t.set_type({
                t_2.p().construct_from_str(*REMOTE_OBJECT_TYPE_ENUM_OBJECT.p());
                t_2.live()
            }).set_value(unique_ptr::new_move(protocol_value.p())).build());
            result.assign_move::<(), (), ()>(t_3.p());
        } else {
            {
                rt::scoped!(RemoteObjectBuilder<0>, t = RemoteObject::create());
                rt::temp!(t_2, String16);
                rt::temp!(t_3, String16);
                rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, t_4 = t.set_type({
                    t_2.p().construct_from_str(*REMOTE_OBJECT_TYPE_ENUM_OBJECT.p());
                    t_2.live()
                }).set_class_name({
                    constructor_name_for_object(t_3.p(), isolate, value);
                    t_3.live()
                }).set_description(self.m_description.p()).build());
                result.assign_move::<(), (), ()>(t_4.p());
            }
            if self.m_has_subtype {
                result.set_subtype(self.m_subtype.p());
            }
            if matches!(wrap_options.mode, WrapMode::Preview) {
                rt::scoped!(unique_ptr<ObjectPreview, default_delete<ObjectPreview>>, preview_value = unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::new());
                let mut name_limit: i32 = 5;
                let mut index_limit: i32 = 100;
                self.build_object_preview(context, false, name_limit.p(), index_limit.p(), preview_value.p());
                if isolate.is_execution_terminating() {
                    DispatchResponse::server_error(
                        ret,
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"Execution was terminated".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                    );
                    return;
                }
                result.set_preview(unique_ptr::new_move(preview_value.p()));
            }
        }
        DispatchResponse::success(ret);
    }

    #[inline]
    pub unsafe fn build_object_preview(
        &self,
        context: Local<Context>,
        generate_preview_for_table: bool,
        name_limit: Ptr<i32>,
        index_limit: Ptr<i32>,
        result: Ptr<unique_ptr<ObjectPreview, default_delete<ObjectPreview>>>,
    ) {
        // forEntry
        self.build_object_preview_internal(context, false, generate_preview_for_table, name_limit, index_limit, result);
    }

    #[inline]
    pub unsafe fn build_entry_preview(
        &self,
        context: Local<Context>,
        name_limit: Ptr<i32>,
        index_limit: Ptr<i32>,
        result: Ptr<unique_ptr<ObjectPreview, default_delete<ObjectPreview>>>,
    ) {
        // forEntry
        // generatePreviewForTable
        self.build_object_preview_internal(context, true, false, name_limit, index_limit, result);
    }

    #[inline]
    pub unsafe fn build_property_preview(
        &self,
        context: Local<Context>,
        name: Ptr<String16>,
        result: Ptr<unique_ptr<PropertyPreview, default_delete<PropertyPreview>>>,
    ) {
        {
            rt::scoped!(PropertyPreviewBuilder<0>, t = PropertyPreview::create());
            rt::temp!(t_4, String16);
            rt::temp!(t_3, String16);
            rt::temp!(t_2, String16);
            rt::scoped!(unique_ptr<PropertyPreview, default_delete<PropertyPreview>>, t_5 = t.set_name(name).set_type({
                t_4.p().construct_from_str(*REMOTE_OBJECT_TYPE_ENUM_OBJECT.p());
                t_4.live()
            }).set_value({
                t_3.p().construct_from_str(*SUBTYPE_ENUM_REGEXP.p());
                abbreviate_string(t_2.p(), self.m_description.p(), if self.m_subtype.eq(t_3.live()) { AbbreviateMode::Middle } else { AbbreviateMode::End });
                t_2.live()
            }).build());
            result.assign_move::<(), (), ()>(t_5.p());
        }
        if self.m_has_subtype {
            result.set_subtype(self.m_subtype.p());
        }
    }

    #[inline]
    pub unsafe fn build_deep_serialized_value(
        &self,
        ret: Ptr<DispatchResponse>,
        context: Local<Context>,
        max_depth: i32,
        additional_parameters: Local<Object>,
        duplicate_tracker: Ptr<V8SerializationDuplicateTracker>,
        result: Ptr<unique_ptr<DictionaryValue, default_delete<DictionaryValue>>>,
    ) {
        V8DeepSerializer::serialize_v8_value_value(
            ret,
            self.v8_value(Isolate::get_current()),
            context,
            max_depth,
            additional_parameters,
            duplicate_tracker,
            result,
        );
    }

    #[inline]
    pub unsafe fn build_object_preview_internal(
        &self,
        context: Local<Context>,
        for_entry: bool,
        generate_preview_for_table: bool,
        name_limit: Ptr<i32>,
        index_limit: Ptr<i32>,
        result: Ptr<unique_ptr<ObjectPreview, default_delete<ObjectPreview>>>,
    ) {
        // Building the preview can run JavaScript (e.g. getters on Error objects),
        // which might terminate execution. Don't call into V8 anymore in that case,
        // since the next V8 API call would clear the pending termination exception.
        let isolate = Isolate::get_current();
        if isolate.is_execution_terminating() {
            return;
        }
        rt::scoped!(unique_ptr<VectorPropertyPreview, default_delete<VectorPropertyPreview>>, properties = make_unique::<_, unique_ptr<VectorPropertyPreview, default_delete<VectorPropertyPreview>>>(VectorPropertyPreview::new()));
        rt::scoped!(unique_ptr<VectorEntryPreview, default_delete<VectorEntryPreview>>, entries_preview = unique_ptr::<VectorEntryPreview, default_delete<VectorEntryPreview>>::new());
        let mut overflow = false;
        let mut value = self.v8_value(isolate);
        while value.is_proxy() {
            value = value.as_proxy().get_target();
        }
        if value.is_object() && !value.is_proxy() {
            let object_for_preview = value.as_();
            rt::scoped!(vector<InternalPropertyMirror, allocator<InternalPropertyMirror>>, internal_properties = vector::<InternalPropertyMirror, allocator<InternalPropertyMirror>>::new());
            get_internal_properties_for_preview(
                context,
                object_for_preview,
                name_limit,
                overflow.p(),
                internal_properties.p(),
            );
            if isolate.is_execution_terminating() {
                return;
            }
            let mut i: usize = 0;
            while i < internal_properties.size() {
                {
                    rt::scoped!(unique_ptr<PropertyPreview, default_delete<PropertyPreview>>, property_preview = unique_ptr::<PropertyPreview, default_delete<PropertyPreview>>::new());
                    internal_properties.index_mut(i).value.dyn_build_property_preview(
                        context,
                        internal_properties.index_mut(i).name.p(),
                        property_preview.p(),
                    );
                    if property_preview.to_bool() {
                        properties
                            .emplace_back_with_arg::<unique_ptr<PropertyPreview, default_delete<PropertyPreview>>, _>(
                                property_preview.p(),
                            );
                    }
                }
                i += 1;
            }
            get_private_properties_for_preview(context, object_for_preview, name_limit, overflow.p(), properties.get());
            if isolate.is_execution_terminating() {
                return;
            }
            rt::scoped!(vector<PropertyMirror, allocator<PropertyMirror>>, mirrors = vector::<PropertyMirror, allocator<PropertyMirror>>::new());
            if get_properties_for_preview(
                context,
                object_for_preview,
                name_limit,
                index_limit,
                overflow.p(),
                mirrors.p(),
            ) {
                let mut i: usize = 0;
                while i < mirrors.size() {
                    {
                        rt::scoped!(unique_ptr<PropertyPreview, default_delete<PropertyPreview>>, preview = unique_ptr::<PropertyPreview, default_delete<PropertyPreview>>::new());
                        rt::scoped!(unique_ptr<ObjectPreview, default_delete<ObjectPreview>>, value_preview = unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::new());
                        if mirrors.index_mut(i).value.to_bool() {
                            mirrors.index_mut(i).value.dyn_build_property_preview(
                                context,
                                mirrors.index_mut(i).name.p(),
                                preview.p(),
                            );
                            if generate_preview_for_table {
                                let mut table_limit: i32 = 1000;
                                mirrors.index_mut(i).value.dyn_build_object_preview(
                                    context,
                                    false,
                                    table_limit.p(),
                                    table_limit.p(),
                                    value_preview.p(),
                                );
                            }
                        } else {
                            rt::scoped!(PropertyPreviewBuilder<0>, t = PropertyPreview::create());
                            rt::temp!(t_2, String16);
                            rt::scoped!(unique_ptr<PropertyPreview, default_delete<PropertyPreview>>, t_3 = t.set_name(mirrors.index_mut(i).name.p()).set_type({
                                t_2.p().construct_from_str(*TYPE_ENUM_ACCESSOR.p());
                                t_2.live()
                            }).build());
                            preview.assign_move::<(), (), ()>(t_3.p());
                        }
                        if value_preview.to_bool() {
                            preview.set_value_preview(unique_ptr::new_move(value_preview.p()));
                        }
                        properties
                            .emplace_back_with_arg::<unique_ptr<PropertyPreview, default_delete<PropertyPreview>>, _>(
                                preview.p(),
                            );
                    }
                    i += 1;
                }
            }
            if isolate.is_execution_terminating() {
                return;
            }
            rt::scoped!(vector<EntryMirror, allocator<EntryMirror>>, entries = vector::<EntryMirror, allocator<EntryMirror>>::new());
            if EntryMirror::get_entries(context, object_for_preview, 5, overflow.p(), entries.p()) {
                if for_entry {
                    overflow = true;
                } else {
                    entries_preview.assign_move::<(), (), ()>(Ptr::to(
                        &mut rt::scoped(make_unique::<
                            _,
                            unique_ptr<VectorEntryPreview, default_delete<VectorEntryPreview>>,
                        >(VectorEntryPreview::new()))
                        .0,
                    ));
                    for entry in rt::each(entries.begin_mut().__i, entries.end_mut().__i) {
                        rt::scoped!(unique_ptr<ObjectPreview, default_delete<ObjectPreview>>, value_preview = unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::new());
                        entry.value.dyn_build_entry_preview(context, name_limit, index_limit, value_preview.p());
                        if !value_preview.to_bool() {
                            continue;
                        }
                        rt::scoped!(unique_ptr<ObjectPreview, default_delete<ObjectPreview>>, key_preview = unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::new());
                        if entry.key.to_bool() {
                            entry.key.dyn_build_entry_preview(context, name_limit, index_limit, key_preview.p());
                            if !key_preview.to_bool() {
                                continue;
                            }
                        }
                        rt::scoped!(unique_ptr<EntryPreview, default_delete<EntryPreview>>, entry_preview = Ptr::to(&mut rt::scoped(EntryPreview::create()).0).set_value(unique_ptr::new_move(value_preview.p())).build());
                        if key_preview.to_bool() {
                            entry_preview.set_key(unique_ptr::new_move(key_preview.p()));
                        }
                        entries_preview
                            .emplace_back_with_arg::<unique_ptr<EntryPreview, default_delete<EntryPreview>>, _>(
                                entry_preview.p(),
                            );
                    }
                }
            }
            if isolate.is_execution_terminating() {
                return;
            }
        }
        {
            rt::scoped!(ObjectPreviewBuilder<0>, t = ObjectPreview::create());
            rt::temp!(t_2, String16);
            rt::scoped!(unique_ptr<ObjectPreview, default_delete<ObjectPreview>>, t_3 = t.set_type({
                t_2.p().construct_from_str(*REMOTE_OBJECT_TYPE_ENUM_OBJECT.p());
                t_2.live()
            }).set_description(self.m_description.p()).set_overflow(overflow).set_properties(unique_ptr::new_move(properties.p())).build());
            result.assign_move::<(), (), ()>(t_3.p());
        }
        if self.m_has_subtype {
            result.set_subtype(self.m_subtype.p());
        }
        if entries_preview.to_bool() {
            result.set_entries(unique_ptr::new_move(entries_preview.p()));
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
    type_info: ptr::null(),
    slots: ObjectMirrorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        build_remote_object: |p0, p1, p2, p3, p4| unsafe {
            (*p1).build_remote_object(Ptr::new(p0), rt::same_bytes(p2), Ptr::new(p3), Ptr::new(p4))
        },
        build_property_preview: |p0, p1, p2, p3| unsafe {
            (*p0).build_property_preview(rt::same_bytes(p1), Ptr::new(p2), Ptr::new(p3))
        },
        build_object_preview: |p0, p1, p2, p3, p4, p5| unsafe {
            (*p0).build_object_preview(rt::same_bytes(p1), p2, Ptr::new(p3), Ptr::new(p4), Ptr::new(p5))
        },
        build_entry_preview: |p0, p1, p2, p3, p4| unsafe {
            (*p0).build_entry_preview(rt::same_bytes(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4))
        },
        v8_value: |p0, p1| unsafe { Ptr::new(p0 as *mut ValueMirrorBase).v8_value(Ptr::new(p1)) },
        build_deep_serialized_value: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            (*p1).build_deep_serialized_value(
                Ptr::new(p0),
                rt::same_bytes(p2),
                p3,
                rt::same_bytes(p4),
                Ptr::new(p5),
                Ptr::new(p6),
            )
        },
    },
},));

pub unsafe fn native_getter_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
    let isolate = info.get_isolate();
    let context = isolate.get_current_context();
    let mut name = Local::<Value>::new();
    let mut object = Local::<Value>::new();
    {
        rt::object!(throw_js = DisallowJavascriptExecutionScope::construct(isolate, OnFailure::THROW_ON_FAILURE));
        let data = info.data_v2().as_value().as_array_();
        if !data.get_u32(context, 0).to_local(name.p()) {
            return;
        }
        if !data.get_u32(context, 1).to_local(object.p()) || !object.is_object() {
            return;
        }
    }
    let mut value = Local::<Value>::new();
    if !object.as_().get(context, name).to_local(value.p()) {
        return;
    }
    Ptr::to(&mut info.get_return_value()).set_local(value);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn native_getter_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
    native_getter_callback(Ptr::new(p0))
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
    if create_data_property_array(context, data, 0, Local::from_local_name(name)).is_nothing() {
        return unique_ptr::from_ptrrtcvoid(Ptr::null());
    }
    if create_data_property_array(context, data, 1, object).is_nothing() {
        return unique_ptr::from_ptrrtcvoid(Ptr::null());
    }
    let mut function = Local::<Function>::new();
    if !Function::make(
        context,
        Some(native_getter_callback_plain),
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

pub unsafe fn native_setter_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
    if info.length() < 1 {
        return;
    }
    let isolate = info.get_isolate();
    let context = isolate.get_current_context();
    let mut name = Local::<Value>::new();
    let mut object = Local::<Value>::new();
    {
        rt::object!(throw_js = DisallowJavascriptExecutionScope::construct(isolate, OnFailure::THROW_ON_FAILURE));
        let data = info.data_v2().as_value().as_array_();
        if !data.get_u32(context, 0).to_local(name.p()) {
            return;
        }
        if !data.get_u32(context, 1).to_local(object.p()) || !object.is_object() {
            return;
        }
    }
    if !object.as_().set(context, name, info.index(0)).is_nothing() {}
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn native_setter_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
    native_setter_callback(Ptr::new(p0))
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
    if create_data_property_array(context, data, 0, Local::from_local_name(name)).is_nothing() {
        return unique_ptr::from_ptrrtcvoid(Ptr::null());
    }
    if create_data_property_array(context, data, 1, object).is_nothing() {
        return unique_ptr::from_ptrrtcvoid(Ptr::null());
    }
    let mut function = Local::<Function>::new();
    if !Function::make(
        context,
        Some(native_setter_callback_plain),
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

pub unsafe fn does_attribute_have_observable_side_effect_on_get(
    context: Local<Context>,
    object: Local<Object>,
    name: Local<Name>,
) -> bool {
    // TODO(dgozman): we should remove this, annotate more embedder properties as
    // side-effect free, and call all getters which do not produce side effects.
    if !name.is_string() {
        return false;
    }
    let isolate = Isolate::get_current();
    if {
        rt::temp!(t, String16);
        !name.as_string().string_equals(to_v8_string(isolate, {
            t.p().construct_from_str(c"body".p());
            t.live()
        }))
    } {
        return false;
    }
    rt::object!(try_catch = TryCatch::construct(isolate));
    let mut request = Local::<Value>::new();
    if {
        rt::temp!(t, String16);
        context
            .global()
            .get_real_named_property(
                context,
                Local::from_local(to_v8_string(isolate, {
                    t.p().construct_from_str(c"Request".p());
                    t.live()
                })),
            )
            .to_local(request.p())
    } {
        if request.is_object() && object.instance_of(context, request.as_()).from_maybe(Ptr::to(&mut false)) {
            return true;
        }
    }
    if try_catch.has_caught() {
        if try_catch.has_terminated() {
            return true;
        }
        try_catch.reset();
    }
    let mut response = Local::<Value>::new();
    if {
        rt::temp!(t, String16);
        context
            .global()
            .get_real_named_property(
                context,
                Local::from_local(to_v8_string(isolate, {
                    t.p().construct_from_str(c"Response".p());
                    t.live()
                })),
            )
            .to_local(response.p())
    } {
        if response.is_object() && object.instance_of(context, response.as_()).from_maybe(Ptr::to(&mut false)) {
            return true;
        }
    }
    try_catch.has_terminated()
}

impl ValueMirror {
    pub unsafe fn destroy(&self) { self.m().vptr = Ptr::new(rt::table!(VALUE_MIRROR_VTABLE)); }

    pub unsafe fn get_properties(
        context: Local<Context>,
        mut object: Local<Object>,
        own_properties: bool,
        accessor_properties_only: bool,
        non_indexed_properties_only: bool,
        accumulator: Ptr<ValueMirrorPropertyAccumulator>,
    ) -> bool {
        let isolate = Isolate::get_current();
        // Don't call into V8 when execution is terminating, since that would clear
        // the pending termination exception (and PropertyIterator::Create() would
        // fail without throwing).
        if isolate.is_execution_terminating() {
            return false;
        }
        rt::object!(try_catch = TryCatch::construct(isolate));
        let mut set = Set::make(isolate);
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
        let internal_type = v8_internal_value_type_from(context, Local::from_local_object(object));
        if matches!(internal_type, V8InternalValueType::Scope) {
            let mut value = Local::<Value>::new();
            if {
                rt::temp!(t, String16);
                !object
                    .get(
                        context,
                        Local::from_local(to_v8_string(isolate, {
                            t.p().construct_from_str(c"object".p());
                            t.live()
                        })),
                    )
                    .to_local(value.p())
                    || !value.is_object()
            } {
                return false;
            } else {
                object = value.as_();
            }
        }
        if matches!(internal_type, V8InternalValueType::ScopeList | V8InternalValueType::PrivateMethodList) {
            if {
                rt::temp!(t, String16);
                !(*set.arrow())
                    .add(
                        context,
                        Local::from_local(to_v8_string(isolate, {
                            t.p().construct_from_str(c"length".p());
                            t.live()
                        })),
                    )
                    .to_local(set.p())
            } {
                return false;
            }
        }
        rt::scoped!(unique_ptr<PropertyIterator, default_delete<PropertyIterator>>, iterator = PropertyIterator::create(context, object, non_indexed_properties_only));
        if !iterator.to_bool() {
            check!(try_catch.has_caught(), c"tryCatch.HasCaught()");
            return false;
        }
        while !iterator.arrow().cast::<DebugPropertyIterator>().done() {
            let is_own = iterator.arrow().cast::<DebugPropertyIterator>().is_own();
            if !is_own && own_properties {
                break;
            }
            let v8_name = iterator.arrow().cast::<DebugPropertyIterator>().name();
            let result = set.has(context, Local::from_local_name(v8_name));
            if result.is_nothing() {
                return false;
            }
            if result.from_just() {
                if !iterator.arrow().cast::<DebugPropertyIterator>().advance().from_maybe(Ptr::to(&mut false)) {
                    check!(try_catch.has_caught(), c"tryCatch.HasCaught()");
                    return false;
                }
                continue;
            }
            if !(*set.arrow()).add(context, Local::from_local_name(v8_name)).to_local(set.p()) {
                return false;
            }
            rt::scoped!(String16, name = String16::new());
            rt::scoped!(unique_ptr<Self, default_delete<Self>>, symbol_mirror = unique_ptr::<Self, default_delete<Self>>::new());
            if v8_name.is_string() {
                rt::object!(String16, t = to_protocol_string(isolate, v8_name.as_string()));
                name.assign_move(t);
            } else {
                let symbol = v8_name.as_symbol();
                {
                    rt::object!(String16, t = description_for_symbol(context, symbol));
                    name.assign_move(t);
                }
                symbol_mirror.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(Self::create(context, Local::from_local_symbol(symbol))).0,
                ));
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
            if !iterator.arrow().cast::<DebugPropertyIterator>().attributes().to(attributes.p()) {
                exception_mirror.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(Self::create(context, try_catch_attributes.exception())).0,
                ));
            } else if iterator.arrow().cast::<DebugPropertyIterator>().is_native_accessor() {
                if iterator.arrow().cast::<DebugPropertyIterator>().has_native_getter() {
                    getter_mirror.assign_move::<(), (), ()>(Ptr::to(
                        &mut rt::scoped(create_native_getter(context, Local::from_local_object(object), v8_name)).0,
                    ));
                }
                if iterator.arrow().cast::<DebugPropertyIterator>().has_native_setter() {
                    setter_mirror.assign_move::<(), (), ()>(Ptr::to(
                        &mut rt::scoped(create_native_setter(context, Local::from_local_object(object), v8_name)).0,
                    ));
                }
                writable = (attributes & READ_ONLY) as i32 == 0;
                enumerable = (attributes & DONT_ENUM) as i32 == 0;
                configurable = (attributes & DONT_DELETE) as i32 == 0;
                is_accessor_property = getter_mirror.to_bool() || setter_mirror.to_bool();
            } else {
                rt::object!(try_catch_descriptor = TryCatch::construct(isolate));
                let mut descriptor = PropertyDescriptor::new();
                if !iterator.arrow().cast::<DebugPropertyIterator>().descriptor().to_ptr(descriptor.p()) {
                    exception_mirror.assign_move::<(), (), ()>(Ptr::to(
                        &mut rt::scoped(Self::create(context, try_catch_descriptor.exception())).0,
                    ));
                } else {
                    writable = if descriptor.has_writable() { descriptor.writable() } else { false };
                    enumerable = if descriptor.has_enumerable() { descriptor.enumerable() } else { false };
                    configurable = if descriptor.has_configurable() { descriptor.configurable() } else { false };
                    if !descriptor.value.base.is_empty() {
                        value_mirror.assign_move::<(), (), ()>(Ptr::to(
                            &mut rt::scoped(Self::create(context, descriptor.value)).0,
                        ));
                    }
                    let mut getter_function = Local::<Function>::new();
                    if !descriptor.get.base.is_empty() {
                        let get = descriptor.get;
                        getter_mirror.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(Self::create(context, get)).0));
                        if get.is_function() {
                            getter_function = get.as_function();
                        }
                    }
                    if !descriptor.set.base.is_empty() {
                        setter_mirror.assign_move::<(), (), ()>(Ptr::to(
                            &mut rt::scoped(Self::create(context, descriptor.set)).0,
                        ));
                    }
                    is_accessor_property = getter_mirror.to_bool() || setter_mirror.to_bool();
                    if {
                        rt::object!(t = String16::construct_from_str(c"__proto__".p()));
                        name.ne(t)
                            && !getter_function.base.is_empty()
                            && is_builtin_getter(getter_function)
                            && !does_attribute_have_observable_side_effect_on_get(context, object, v8_name)
                    } {
                        rt::object!(try_catch_function = TryCatch::construct(isolate));
                        let mut value = Local::<Value>::new();
                        if object.get(context, Local::from_local_name(v8_name)).to_local(value.p()) {
                            if value.is_promise() && matches!(value.as_promise().state(), PromiseState::Rejected) {
                                value.as_promise().mark_as_handled();
                            } else {
                                value_mirror.assign_move::<(), (), ()>(Ptr::to(
                                    &mut rt::scoped(Self::create(context, value)).0,
                                ));
                                setter_mirror.assign_ptrrtcvoid(Ptr::null());
                                getter_mirror.assign_ptrrtcvoid(Ptr::null());
                            }
                        }
                    }
                }
            }
            // Creating the mirrors can run JavaScript, which might terminate
            // execution. Don't call into V8 anymore in that case, since the next V8
            // API call would clear the pending termination exception.
            if isolate.is_execution_terminating() {
                return false;
            }
            if accessor_properties_only && !is_accessor_property {
                continue;
            }
            rt::scoped!(
                PropertyMirror,
                mirror = PropertyMirror {
                    name: String16::new_copy(name.p()),
                    writable,
                    configurable,
                    enumerable,
                    is_own,
                    is_index: iterator.arrow().cast::<DebugPropertyIterator>().is_array_index(),
                    is_synthetic: is_accessor_property && value_mirror.to_bool(),
                    value: unique_ptr::new_move(value_mirror.p()),
                    getter: unique_ptr::new_move(getter_mirror.p()),
                    setter: unique_ptr::new_move(setter_mirror.p()),
                    symbol: unique_ptr::new_move(symbol_mirror.p()),
                    exception: unique_ptr::new_move(exception_mirror.p())
                }
            );
            if !(*accumulator).add(Ptr::to(&mut rt::scoped(PropertyMirror::new_move(mirror.p())).0)) {
                return true;
            }
            if !iterator.arrow().cast::<DebugPropertyIterator>().advance().from_maybe(Ptr::to(&mut false)) {
                check!(try_catch_attributes.has_caught(), c"tryCatchAttributes.HasCaught()");
                return false;
            }
        }
        true
    }

    pub unsafe fn get_internal_properties(
        context: Local<Context>,
        object: Local<Object>,
        mirrors: Ptr<vector<InternalPropertyMirror, allocator<InternalPropertyMirror>>>,
    ) {
        let isolate = Isolate::get_current();
        if isolate.is_execution_terminating() {
            return;
        }
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
        rt::object!(try_catch = TryCatch::construct(isolate));
        if object.is_function() {
            let function = object.as_function();
            rt::scoped!(unique_ptr<LocationMirror, default_delete<LocationMirror>>, location = LocationMirror::create(function));
            if location.to_bool() {
                rt::temp!(t, InternalPropertyMirror);
                mirrors.emplace_back_with_arg_2::<InternalPropertyMirror, InternalPropertyMirror>({
                    let v = t.p();
                    v.name.construct_from_str(c"[[FunctionLocation]]".p());
                    v.m().value =
                        unique_ptr::<Self, default_delete<Self>>::from_unique_ptr_location_mirror(location.p());
                    t.live()
                });
            }
            if function.is_generator_function() {
                rt::temp!(t, InternalPropertyMirror);
                mirrors.emplace_back_with_arg_2::<InternalPropertyMirror, InternalPropertyMirror>({
                    let v = t.p();
                    v.name.construct_from_str(c"[[IsGenerator]]".p());
                    v.m().value = Self::create(context, Local::from_local_boolean(true_(Isolate::get_current())));
                    t.live()
                });
            }
        }
        if object.is_generator_object() {
            rt::scoped!(unique_ptr<LocationMirror, default_delete<LocationMirror>>, location = LocationMirror::create_for_generator(object));
            if location.to_bool() {
                rt::temp!(t, InternalPropertyMirror);
                mirrors.emplace_back_with_arg_2::<InternalPropertyMirror, InternalPropertyMirror>({
                    let v = t.p();
                    v.name.construct_from_str(c"[[GeneratorLocation]]".p());
                    v.m().value =
                        unique_ptr::<Self, default_delete<Self>>::from_unique_ptr_location_mirror(location.p());
                    t.live()
                });
            }
        }
        if isolate.is_execution_terminating() {
            return;
        }
        let debugger = get_inspector(isolate).cast::<V8InspectorImpl>().debugger();
        let mut properties = Local::<Array>::new();
        if debugger.internal_properties(context, Local::from_local_object(object)).to_local(properties.p()) {
            if isolate.is_execution_terminating() {
                return;
            }
            let mut i: u32 = 0;
            while i < properties.length() {
                'next: {
                    if isolate.is_execution_terminating() {
                        return;
                    }
                    let mut name = Local::<Value>::new();
                    if !properties.get_u32(context, i).to_local(name.p()) || !name.is_string() {
                        try_catch.reset();
                        if isolate.is_execution_terminating() {
                            return;
                        }
                        break 'next;
                    }
                    if isolate.is_execution_terminating() {
                        return;
                    }
                    let mut value = Local::<Value>::new();
                    if !properties.get_u32(context, i + 1).to_local(value.p()) {
                        try_catch.reset();
                        if isolate.is_execution_terminating() {
                            return;
                        }
                        break 'next;
                    }
                    if isolate.is_execution_terminating() {
                        return;
                    }
                    rt::scoped!(unique_ptr<Self, default_delete<Self>>, wrapper = Self::create(context, value));
                    // Creating the mirror can run JavaScript, which might terminate
                    // execution. Don't call into V8 anymore in that case, since the next V8
                    // API call would clear the pending termination exception.
                    if isolate.is_execution_terminating() {
                        return;
                    }
                    if wrapper.to_bool() {
                        rt::temp!(t, InternalPropertyMirror);
                        mirrors.emplace_back_with_arg_2::<InternalPropertyMirror, InternalPropertyMirror>({
                            let v = t.p();
                            to_protocol_string_with_type_check(v.name.p(), Isolate::get_current(), name);
                            v.m().value = unique_ptr::new_move(wrapper.p());
                            t.live()
                        });
                    }
                }
                i = i.wrapping_add(2);
            }
        }
    }

    pub unsafe fn get_private_properties(
        ret: Ptr<vector<PrivatePropertyMirror, allocator<PrivatePropertyMirror>>>,
        context: Local<Context>,
        object: Local<Object>,
        accessor_properties_only: bool,
    ) {
        rt::scoped!(vector<PrivatePropertyMirror, allocator<PrivatePropertyMirror>>, mirrors = vector::<PrivatePropertyMirror, allocator<PrivatePropertyMirror>>::new());
        let isolate = Isolate::get_current();
        if isolate.is_execution_terminating() {
            *ret.m() = vector::new_move(mirrors.p());
            return;
        }
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
        rt::object!(try_catch = TryCatch::construct(isolate));
        rt::scoped!(LocalVector<Value>, names = LocalVector::<Value>::new(isolate));
        rt::scoped!(LocalVector<Value>, values = LocalVector::<Value>::new(isolate));
        let filter = private_member_filter::PRIVATE_ACCESSORS | private_member_filter::PRIVATE_FIELDS;
        if !get_private_members(context, object, filter, names.p(), values.p()) {
            *ret.m() = vector::new_move(mirrors.p());
            return;
        }
        let len = values.size();
        for i in 0..len {
            let name = *names.index(i);
            // DCHECK(name->IsString());
            let value = *values.index(i);
            rt::scoped!(unique_ptr<Self, default_delete<Self>>, value_mirror = unique_ptr::<Self, default_delete<Self>>::new());
            rt::scoped!(unique_ptr<Self, default_delete<Self>>, getter_mirror = unique_ptr::<Self, default_delete<Self>>::new());
            rt::scoped!(unique_ptr<Self, default_delete<Self>>, setter_mirror = unique_ptr::<Self, default_delete<Self>>::new());
            if AccessorPair::is_accessor_pair(value) {
                let accessors = value.as_accessor_pair();
                let getter = accessors.getter();
                let setter = accessors.setter();
                if !(*getter.arrow()).is_null() {
                    getter_mirror.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(Self::create(context, getter)).0));
                    if isolate.is_execution_terminating() {
                        *ret.m() = vector::new();
                        return;
                    }
                }
                if !(*setter.arrow()).is_null() {
                    setter_mirror.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(Self::create(context, setter)).0));
                    if isolate.is_execution_terminating() {
                        *ret.m() = vector::new();
                        return;
                    }
                }
            } else if accessor_properties_only {
                continue;
            } else {
                value_mirror.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(Self::create(context, value)).0));
                if isolate.is_execution_terminating() {
                    *ret.m() = vector::new();
                    return;
                }
            }
            // Creating the mirrors can run JavaScript, which might terminate
            // execution. Don't call into V8 anymore in that case, since the next V8
            // API call would clear the pending termination exception.
            if isolate.is_execution_terminating() {
                *ret.m() = vector::new();
                return;
            }
            rt::temp!(t, PrivatePropertyMirror);
            mirrors.emplace_back_with_arg_2::<PrivatePropertyMirror, PrivatePropertyMirror>({
                let v = t.p();
                to_protocol_string_with_type_check(v.name.p(), Isolate::get_current(), name);
                v.m().value = unique_ptr::new_move(value_mirror.p());
                v.m().getter = unique_ptr::new_move(getter_mirror.p());
                v.m().setter = unique_ptr::new_move(setter_mirror.p());
                t.live()
            });
        }
        *ret.m() = vector::new_move(mirrors.p());
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn client_mirror(
    context: Local<Context>,
    value: Local<Object>,
    subtype: Ptr<String16>,
) -> unique_ptr<ValueMirror, default_delete<ValueMirror>> {
    rt::scoped!(unique_ptr<StringBuffer, default_delete<StringBuffer>>, description_for_value_subtype = client_for(context).dyn_description_for_value_subtype(context, Local::from_local_object(value)));
    if description_for_value_subtype.to_bool() {
        let mut t = description_for_value_subtype.string();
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

#[cfg(not(feature = "libv8.so"))]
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
        rt::scoped!(unique_ptr<StringBuffer, default_delete<StringBuffer>>, client_subtype = client_for(context).dyn_value_subtype(Local::from_local_object(object)));
        if client_subtype.to_bool() {
            rt::object!(String16, subtype = to_string16(Ptr::to(&mut client_subtype.string())));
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

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/inspector/value_mirror.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
