// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-local-handle.h

use crate::include::v8_array_buffer::DataView;
use crate::include::v8_container::{Array, Map};
use crate::include::v8_handle_base::{IndirectHandleBase, StackAllocated_0, StackAllocated_0_no_checking_tag};
use crate::include::v8_internal::{HandleHelper, ValueHelper};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    EscapableHandleScope, EscapableHandleScopeBase, HandleScope, LocalBase_Array, LocalBase_ArrayBuffer,
    LocalBase_ArrayBufferBase, LocalBase_ArrayBufferView, LocalBase_BigInt, LocalBase_Boolean, LocalBase_Data,
    LocalBase_DataView, LocalBase_Date, LocalBase_External, LocalBase_Float32Array, LocalBase_Float64Array,
    LocalBase_Int16Array, LocalBase_Int32, LocalBase_Int32Array, LocalBase_Int8Array, LocalBase_Integer, LocalBase_Map,
    LocalBase_Module, LocalBase_Name, LocalBase_Number, LocalBase_Object, LocalBase_ObjectTemplate,
    LocalBase_Primitive, LocalBase_PrimitiveArray, LocalBase_Private, LocalBase_Set, LocalBase_SharedArrayBuffer,
    LocalBase_Symbol, LocalBase_TypedArray, LocalBase_Uint16Array, LocalBase_Uint32Array, LocalBase_Uint8Array,
    LocalBase_Uint8ClampedArray, LocalBase_Value, LocalUnchecked_Object, LocalVector_Context, LocalVector_Object,
    Local_Array, Local_ArrayBuffer, Local_ArrayBufferBase, Local_ArrayBufferView, Local_BigInt, Local_Boolean,
    Local_Context, Local_Data, Local_DataView, Local_Date, Local_External, Local_Float32Array, Local_Float64Array,
    Local_Function, Local_Int16Array, Local_Int32, Local_Int32Array, Local_Int8Array, Local_Integer, Local_Map,
    Local_Module, Local_Name, Local_Number, Local_Object, Local_ObjectTemplate, Local_Primitive, Local_PrimitiveArray,
    Local_Private, Local_Promise, Local_Proxy, Local_Set, Local_SharedArrayBuffer, Local_String_, Local_Symbol,
    Local_TypedArray, Local_Uint16Array, Local_Uint32Array, Local_Uint8Array, Local_Uint8ClampedArray, Local_Value,
    MaybeLocal_ArrayBuffer, MaybeLocal_BigInt, MaybeLocal_Data, MaybeLocal_Map, MaybeLocal_Proxy, MaybeLocal_String_,
    MaybeLocal_Value, v8_Local_Script_c65f6, v8_MaybeLocal_Script_d6e5f,
};
use crate::include::v8_persistent_handle::{PersistentBase_Object, PersistentBase_String_};
use crate::include::v8_template::Template;
use crate::include::v8_typed_array::{
    Float32Array, Float64Array, Int16Array, Int32Array, Int8Array, TypedArray, Uint16Array, Uint32Array, Uint8Array,
    Uint8ClampedArray,
};
use crate::src::api::api::ToLocalEmpty;
use crate::src::copies::lib::__vector::vector::{vector_LocalUnchecked_Context, vector_LocalUnchecked_Object};
use crate::test_::cctest::copies::include::v8_persistent_handle::{PersistentBase_Array, PersistentBase_Map};
use crate::test_::cctest::copies::include::v8_traced_handle::BasicTracedReference_Data;
use crate::test_::shared::copies::include::v8_persistent_handle::Persistent_String_;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_Template {
    pub base: IndirectHandleBase,
}

impl LocalBase_Name {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_ArrayBufferBase {
    #[inline(always)]
    pub unsafe fn new_SharedArrayBuffer(other: LocalBase_SharedArrayBuffer) -> Self { Self { base: other.base } }
}

impl LocalBase_ArrayBufferView {
    #[inline(always)]
    pub unsafe fn new_DataView(other: LocalBase_DataView) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Float32Array(other: LocalBase_Float32Array) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Float64Array(other: LocalBase_Float64Array) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Int16Array(other: LocalBase_Int16Array) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Int32Array(other: LocalBase_Int32Array) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Int8Array(other: LocalBase_Int8Array) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Uint16Array(other: LocalBase_Uint16Array) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Uint32Array(other: LocalBase_Uint32Array) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Uint8Array(other: LocalBase_Uint8Array) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Uint8ClampedArray(other: LocalBase_Uint8ClampedArray) -> Self { Self { base: other.base } }
}

impl LocalBase_Data {
    #[inline(always)]
    pub unsafe fn new_BigInt(other: LocalBase_BigInt) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Boolean(other: LocalBase_Boolean) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Module(other: LocalBase_Module) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Name(other: LocalBase_Name) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Private(other: LocalBase_Private) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Symbol(other: LocalBase_Symbol) -> Self { Self { base: other.base } }
}

impl LocalBase_DataView {
    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_Date {
    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_External {
    #[inline(always)]
    pub unsafe fn new_Object(other: LocalBase_Object) -> Self { Self { base: other.base } }
}

impl LocalBase_Float32Array {
    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_Float64Array {
    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_Int16Array {
    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_Int32 {
    #[inline(always)]
    pub unsafe fn new_Number(other: LocalBase_Number) -> Self { Self { base: other.base } }
}

impl LocalBase_Int32Array {
    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_Int8Array {
    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_Integer {
    #[inline(always)]
    pub unsafe fn new_Data(other: LocalBase_Data) -> Self { Self { base: other.base } }
}

impl LocalBase_Map {
    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_Number {
    #[inline(always)]
    pub unsafe fn new_Integer(other: LocalBase_Integer) -> Self { Self { base: other.base } }
}

impl LocalBase_Primitive {
    #[inline(always)]
    pub unsafe fn new_Boolean(other: LocalBase_Boolean) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Number(other: LocalBase_Number) -> Self { Self { base: other.base } }
}

impl LocalBase_PrimitiveArray {
    #[inline(always)]
    pub unsafe fn new_Data(other: LocalBase_Data) -> Self { Self { base: other.base } }
}

impl LocalBase_Set {
    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_SharedArrayBuffer {
    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_Template {
    #[inline(always)]
    pub unsafe fn new_ObjectTemplate(other: LocalBase_ObjectTemplate) -> Self { Self { base: other.base } }
}

impl LocalBase_TypedArray {
    #[inline(always)]
    pub unsafe fn new_Float32Array(other: LocalBase_Float32Array) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Float64Array(other: LocalBase_Float64Array) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Int16Array(other: LocalBase_Int16Array) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Int32Array(other: LocalBase_Int32Array) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Int8Array(other: LocalBase_Int8Array) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Uint16Array(other: LocalBase_Uint16Array) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Uint32Array(other: LocalBase_Uint32Array) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Uint8Array(other: LocalBase_Uint8Array) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Uint8ClampedArray(other: LocalBase_Uint8ClampedArray) -> Self { Self { base: other.base } }
}

impl LocalBase_Uint16Array {
    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_Uint32Array {
    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_Uint8Array {
    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_Uint8ClampedArray {
    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_Value {
    #[inline(always)]
    pub unsafe fn new_ArrayBufferBase(other: LocalBase_ArrayBufferBase) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_TypedArray(other: LocalBase_TypedArray) -> Self { Self { base: other.base } }
}

impl LocalBase_Array {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, value: usize) -> Self {
        Self::new_usize_ptr(HandleScope::CreateHandle(isolate, value))
    }
}

impl LocalBase_Map {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, value: usize) -> Self {
        Self::new_usize_ptr(HandleScope::CreateHandle(isolate, value))
    }
}

impl LocalBase_Array {
    #[inline(always)]
    pub unsafe fn New_Array_ptr(isolate: *mut Isolate, that: *mut Array) -> Self {
        if ValueHelper::IsEmpty_Array(that) {
            return Self::new();
        }
        Self::New(isolate, ValueHelper::ValueAsAddress_Array(that))
    }
}

impl LocalBase_Map {
    #[inline(always)]
    pub unsafe fn New_Map_ptr(isolate: *mut Isolate, that: *mut Map) -> Self {
        if ValueHelper::IsEmpty_Map(that) {
            return Self::new();
        }
        Self::New(isolate, ValueHelper::ValueAsAddress_Map(that))
    }
}

// *
// An object reference managed by the v8 garbage collector.
//
// All objects returned from v8 have to be tracked by the garbage collector so
// that it knows that the objects are still alive.  Also, because the garbage
// collector may move objects, it is unsafe to point directly to an object.
// Instead, all objects are stored in handles which are known by the garbage
// collector and updated whenever an object moves.  Handles should always be
// passed by value (except in cases like out-parameters) and they should never
// be allocated on the heap.
//
// There are two types of handles: local and persistent handles.
//
// Local handles are light-weight and transient and typically used in local
// operations.  They are managed by HandleScopes. That means that a HandleScope
// must exist on the stack when they are created and that they are only valid
// inside of the HandleScope active during their creation. For passing a local
// handle to an outer HandleScope, an EscapableHandleScope and its Escape()
// method must be used.
//
// Persistent handles can be used when storing objects across several
// independent operations and have to be explicitly deallocated when they're no
// longer used.
//
// It is safe to extract the object stored in the handle by dereferencing the
// handle (for instance, to extract the Object* from a Local<Object>); the value
// will still be governed by a handle behind the scenes and the same rules apply
// to these values as to their handles.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_Template {
    pub base: LocalBase_Template,
}

impl Local_Name {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_Name::new() } }
}

impl Local_ArrayBufferBase {
    // *
    // Constructor for handling automatic up casting.
    // Ex. Local<Object> can be passed when Local<Value> is expected but not
    // the other way round.
    #[inline(always)]
    pub unsafe fn new_SharedArrayBuffer(that: Local_SharedArrayBuffer) -> Self {
        Self { base: LocalBase_ArrayBufferBase::new_SharedArrayBuffer(that.base) }
    }
}

impl Local_ArrayBufferView {
    #[inline(always)]
    pub unsafe fn new_DataView(that: Local_DataView) -> Self {
        Self { base: LocalBase_ArrayBufferView::new_DataView(that.base) }
    }

    #[inline(always)]
    pub unsafe fn new_Float32Array(that: Local_Float32Array) -> Self {
        Self { base: LocalBase_ArrayBufferView::new_Float32Array(that.base) }
    }

    #[inline(always)]
    pub unsafe fn new_Float64Array(that: Local_Float64Array) -> Self {
        Self { base: LocalBase_ArrayBufferView::new_Float64Array(that.base) }
    }

    #[inline(always)]
    pub unsafe fn new_Int16Array(that: Local_Int16Array) -> Self {
        Self { base: LocalBase_ArrayBufferView::new_Int16Array(that.base) }
    }

    #[inline(always)]
    pub unsafe fn new_Int32Array(that: Local_Int32Array) -> Self {
        Self { base: LocalBase_ArrayBufferView::new_Int32Array(that.base) }
    }

    #[inline(always)]
    pub unsafe fn new_Int8Array(that: Local_Int8Array) -> Self {
        Self { base: LocalBase_ArrayBufferView::new_Int8Array(that.base) }
    }

    #[inline(always)]
    pub unsafe fn new_Uint16Array(that: Local_Uint16Array) -> Self {
        Self { base: LocalBase_ArrayBufferView::new_Uint16Array(that.base) }
    }

    #[inline(always)]
    pub unsafe fn new_Uint32Array(that: Local_Uint32Array) -> Self {
        Self { base: LocalBase_ArrayBufferView::new_Uint32Array(that.base) }
    }

    #[inline(always)]
    pub unsafe fn new_Uint8Array(that: Local_Uint8Array) -> Self {
        Self { base: LocalBase_ArrayBufferView::new_Uint8Array(that.base) }
    }

    #[inline(always)]
    pub unsafe fn new_Uint8ClampedArray(that: Local_Uint8ClampedArray) -> Self {
        Self { base: LocalBase_ArrayBufferView::new_Uint8ClampedArray(that.base) }
    }
}

impl Local_Data {
    #[inline(always)]
    pub unsafe fn new_BigInt(that: Local_BigInt) -> Self { Self { base: LocalBase_Data::new_BigInt(that.base) } }

    #[inline(always)]
    pub unsafe fn new_Boolean(that: Local_Boolean) -> Self { Self { base: LocalBase_Data::new_Boolean(that.base) } }

    #[inline(always)]
    pub unsafe fn new_Module(that: Local_Module) -> Self { Self { base: LocalBase_Data::new_Module(that.base) } }

    #[inline(always)]
    pub unsafe fn new_Name(that: Local_Name) -> Self { Self { base: LocalBase_Data::new_Name(that.base) } }

    #[inline(always)]
    pub unsafe fn new_Private(that: Local_Private) -> Self { Self { base: LocalBase_Data::new_Private(that.base) } }

    #[inline(always)]
    pub unsafe fn new_Symbol(that: Local_Symbol) -> Self { Self { base: LocalBase_Data::new_Symbol(that.base) } }
}

impl Local_Number {
    #[inline(always)]
    pub unsafe fn new_Integer(that: Local_Integer) -> Self { Self { base: LocalBase_Number::new_Integer(that.base) } }
}

impl Local_Primitive {
    #[inline(always)]
    pub unsafe fn new_Boolean(that: Local_Boolean) -> Self {
        Self { base: LocalBase_Primitive::new_Boolean(that.base) }
    }

    #[inline(always)]
    pub unsafe fn new_Number(that: Local_Number) -> Self { Self { base: LocalBase_Primitive::new_Number(that.base) } }
}

impl Local_Template {
    #[inline(always)]
    pub unsafe fn new_ObjectTemplate(that: Local_ObjectTemplate) -> Self {
        Self { base: LocalBase_Template::new_ObjectTemplate(that.base) }
    }
}

impl Local_TypedArray {
    #[inline(always)]
    pub unsafe fn new_Float32Array(that: Local_Float32Array) -> Self {
        Self { base: LocalBase_TypedArray::new_Float32Array(that.base) }
    }

    #[inline(always)]
    pub unsafe fn new_Float64Array(that: Local_Float64Array) -> Self {
        Self { base: LocalBase_TypedArray::new_Float64Array(that.base) }
    }

    #[inline(always)]
    pub unsafe fn new_Int16Array(that: Local_Int16Array) -> Self {
        Self { base: LocalBase_TypedArray::new_Int16Array(that.base) }
    }

    #[inline(always)]
    pub unsafe fn new_Int32Array(that: Local_Int32Array) -> Self {
        Self { base: LocalBase_TypedArray::new_Int32Array(that.base) }
    }

    #[inline(always)]
    pub unsafe fn new_Int8Array(that: Local_Int8Array) -> Self {
        Self { base: LocalBase_TypedArray::new_Int8Array(that.base) }
    }

    #[inline(always)]
    pub unsafe fn new_Uint16Array(that: Local_Uint16Array) -> Self {
        Self { base: LocalBase_TypedArray::new_Uint16Array(that.base) }
    }

    #[inline(always)]
    pub unsafe fn new_Uint32Array(that: Local_Uint32Array) -> Self {
        Self { base: LocalBase_TypedArray::new_Uint32Array(that.base) }
    }

    #[inline(always)]
    pub unsafe fn new_Uint8Array(that: Local_Uint8Array) -> Self {
        Self { base: LocalBase_TypedArray::new_Uint8Array(that.base) }
    }

    #[inline(always)]
    pub unsafe fn new_Uint8ClampedArray(that: Local_Uint8ClampedArray) -> Self {
        Self { base: LocalBase_TypedArray::new_Uint8ClampedArray(that.base) }
    }
}

impl Local_Value {
    #[inline(always)]
    pub unsafe fn new_ArrayBufferBase(that: Local_ArrayBufferBase) -> Self {
        Self { base: LocalBase_Value::new_ArrayBufferBase(that.base) }
    }

    #[inline(always)]
    pub unsafe fn new_TypedArray(that: Local_TypedArray) -> Self {
        Self { base: LocalBase_Value::new_TypedArray(that.base) }
    }
}

impl Local_Float32Array {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Float32Array {
        IndirectHandleBase::value_Float32Array_0(&raw const (*this).base.base)
    }
}

impl Local_Float64Array {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Float64Array {
        IndirectHandleBase::value_Float64Array_0(&raw const (*this).base.base)
    }
}

impl Local_Int16Array {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Int16Array {
        IndirectHandleBase::value_Int16Array_0(&raw const (*this).base.base)
    }
}

impl Local_Int32Array {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Int32Array {
        IndirectHandleBase::value_Int32Array_0(&raw const (*this).base.base)
    }
}

impl Local_Int8Array {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Int8Array {
        IndirectHandleBase::value_Int8Array_0(&raw const (*this).base.base)
    }
}

impl Local_Template {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Template {
        IndirectHandleBase::value_Template_0(&raw const (*this).base.base)
    }
}

impl Local_Uint16Array {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Uint16Array {
        IndirectHandleBase::value_Uint16Array_0(&raw const (*this).base.base)
    }
}

impl Local_Uint32Array {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Uint32Array {
        IndirectHandleBase::value_Uint32Array_0(&raw const (*this).base.base)
    }
}

impl Local_Uint8ClampedArray {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Uint8ClampedArray {
        IndirectHandleBase::value_Uint8ClampedArray_0(&raw const (*this).base.base)
    }
}

impl Local_DataView {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut DataView { Self::op_arrow(this) }
}

impl Local_Float32Array {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut Float32Array { Self::op_arrow(this) }
}

impl Local_Float64Array {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut Float64Array { Self::op_arrow(this) }
}

impl Local_Int16Array {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut Int16Array { Self::op_arrow(this) }
}

impl Local_Int32Array {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut Int32Array { Self::op_arrow(this) }
}

impl Local_Int8Array {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut Int8Array { Self::op_arrow(this) }
}

impl Local_TypedArray {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut TypedArray { Self::op_arrow(this) }
}

impl Local_Uint16Array {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut Uint16Array { Self::op_arrow(this) }
}

impl Local_Uint32Array {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut Uint32Array { Self::op_arrow(this) }
}

impl Local_Uint8Array {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut Uint8Array { Self::op_arrow(this) }
}

impl Local_Uint8ClampedArray {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut Uint8ClampedArray { Self::op_arrow(this) }
}

impl Local_Number {
    #[inline(always)]
    pub unsafe fn op_eq_Number(this: *const Self, that: *const Self) -> bool {
        HandleHelper::EqualHandles_Local_Number_Local_Number(*this, that)
    }
}

impl Local_Private {
    #[inline(always)]
    pub unsafe fn op_eq_Data(this: *const Self, that: *const Local_Data) -> bool {
        HandleHelper::EqualHandles_Local_Private_Local_Data(*this, that)
    }
}

impl Local_String_ {
    #[inline(always)]
    pub unsafe fn op_eq_Value(this: *const Self, that: *const Local_Value) -> bool {
        HandleHelper::EqualHandles_Local_String__Local_Value(*this, that)
    }
}

impl Local_Value {
    #[inline(always)]
    pub unsafe fn op_eq_Function(this: *const Self, that: *const Local_Function) -> bool {
        HandleHelper::EqualHandles_Local_Value_Local_Function(*this, that)
    }

    #[inline(always)]
    pub unsafe fn op_eq_Number(this: *const Self, that: *const Local_Number) -> bool {
        HandleHelper::EqualHandles_Local_Value_Local_Number(*this, that)
    }

    #[inline(always)]
    pub unsafe fn op_eq_Promise(this: *const Self, that: *const Local_Promise) -> bool {
        HandleHelper::EqualHandles_Local_Value_Local_Promise(*this, that)
    }

    #[inline(always)]
    pub unsafe fn op_eq_String_(this: *const Self, that: *const Local_String_) -> bool {
        HandleHelper::EqualHandles_Local_Value_Local_String_(*this, that)
    }
}

impl Local_Object {
    #[inline(always)]
    pub unsafe fn op_eq_Object_PersistentBase_Object_ref(
        this: *const Self,
        that: *const PersistentBase_Object,
    ) -> bool {
        HandleHelper::EqualHandles_Local_Object_2a32(*this, that)
    }
}

impl Local_String_ {
    #[inline(always)]
    pub unsafe fn op_eq_String__PersistentBase_String__ref(
        this: *const Self,
        that: *const PersistentBase_String_,
    ) -> bool {
        HandleHelper::EqualHandles_Local_String__6a92(*this, that)
    }
}

impl Local_Number {
    #[inline(always)]
    pub unsafe fn op_ne_Number(this: *const Self, that: *const Self) -> bool { !Self::op_eq_Number(this, that) }
}

impl Local_String_ {
    #[inline(always)]
    pub unsafe fn op_ne_String__Persistent_String__ref(this: *const Self, that: *const Persistent_String_) -> bool {
        !Self::op_eq_String__PersistentBase_String__ref(this, that as *const PersistentBase_String_)
    }
}

impl Local_ArrayBuffer {
    // *
    // Cast a handle to a subclass, e.g. Local<Value> to Local<Object>.
    // This is only valid if the handle actually refers to a value of the
    // target type or if the handle is empty.
    #[inline(always)]
    pub unsafe fn Cast_ArrayBuffer(that: Self) -> Self { Self::new_LocalBase_ArrayBuffer_ref(that.base) }

    #[inline(always)]
    pub unsafe fn Cast_ArrayBufferBase(that: Local_ArrayBufferBase) -> Self {
        Self::new_LocalBase_ArrayBuffer_ref(LocalBase_ArrayBuffer::new_ArrayBufferBase(that.base))
    }
}

impl Local_DataView {
    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self { Self::new(LocalBase_DataView::new_Value(that.base)) }
}

impl Local_Date {
    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self { Self::new(LocalBase_Date::new_Value(that.base)) }
}

impl Local_External {
    #[inline(always)]
    pub unsafe fn Cast_Object(that: Local_Object) -> Self { Self::new(LocalBase_External::new_Object(that.base)) }
}

impl Local_Float32Array {
    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self {
        Self::new_LocalBase_Float32Array_ref(LocalBase_Float32Array::new_Value(that.base))
    }
}

impl Local_Float64Array {
    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self {
        Self::new_LocalBase_Float64Array_ref(LocalBase_Float64Array::new_Value(that.base))
    }
}

impl Local_Int16Array {
    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self {
        Self::new_LocalBase_Int16Array_ref(LocalBase_Int16Array::new_Value(that.base))
    }
}

impl Local_Int32 {
    #[inline(always)]
    pub unsafe fn Cast_Number(that: Local_Number) -> Self {
        Self::new_LocalBase_Int32_ref(LocalBase_Int32::new_Number(that.base))
    }
}

impl Local_Int32Array {
    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self {
        Self::new_LocalBase_Int32Array_ref(LocalBase_Int32Array::new_Value(that.base))
    }
}

impl Local_Int8Array {
    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self {
        Self::new_LocalBase_Int8Array_ref(LocalBase_Int8Array::new_Value(that.base))
    }
}

impl Local_Integer {
    #[inline(always)]
    pub unsafe fn Cast_Data(that: Local_Data) -> Self {
        Self::new_LocalBase_Integer_ref(LocalBase_Integer::new_Data(that.base))
    }
}

impl Local_Map {
    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self {
        Self::new_LocalBase_Map_ref(LocalBase_Map::new_Value(that.base))
    }
}

impl Local_PrimitiveArray {
    #[inline(always)]
    pub unsafe fn Cast_Data(that: Local_Data) -> Self {
        Self::new_LocalBase_PrimitiveArray_ref(LocalBase_PrimitiveArray::new_Data(that.base))
    }
}

impl Local_Set {
    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self {
        Self::new_LocalBase_Set_ref(LocalBase_Set::new_Value(that.base))
    }
}

impl Local_SharedArrayBuffer {
    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self {
        Self::new_LocalBase_SharedArrayBuffer_ref(LocalBase_SharedArrayBuffer::new_Value(that.base))
    }
}

impl Local_String_ {
    #[inline(always)]
    pub unsafe fn Cast_String_(that: Self) -> Self { Self::new_LocalBase_String__ref(that.base) }
}

impl Local_Uint16Array {
    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self {
        Self::new_LocalBase_Uint16Array_ref(LocalBase_Uint16Array::new_Value(that.base))
    }
}

impl Local_Uint32Array {
    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self {
        Self::new_LocalBase_Uint32Array_ref(LocalBase_Uint32Array::new_Value(that.base))
    }
}

impl Local_Uint8Array {
    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self {
        Self::new_LocalBase_Uint8Array_ref(LocalBase_Uint8Array::new_Value(that.base))
    }
}

impl Local_Uint8ClampedArray {
    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self {
        Self::new_LocalBase_Uint8ClampedArray_ref(LocalBase_Uint8ClampedArray::new_Value(that.base))
    }
}

impl Local_Value {
    #[inline(always)]
    pub unsafe fn Cast_Object(that: Local_Object) -> Self {
        Self::new_LocalBase_Value_ref(LocalBase_Value::new_Object(that.base))
    }

    #[inline(always)]
    pub unsafe fn Cast_String_(that: Local_String_) -> Self {
        Self::new_LocalBase_Value_ref(LocalBase_Value::new_String_(that.base))
    }
}

impl Local_ArrayBufferBase {
    // *
    // Calling this is equivalent to Local<S>::Cast().
    // In particular, this is only valid if the handle actually refers to a value
    // of the target type or if the handle is empty.
    #[inline(always)]
    pub unsafe fn As_ArrayBuffer(self) -> Local_ArrayBuffer { Local_ArrayBuffer::Cast_ArrayBufferBase(self) }
}

impl Local_Data {
    #[inline(always)]
    pub unsafe fn As_Integer(self) -> Local_Integer { Local_Integer::Cast_Data(self) }

    #[inline(always)]
    pub unsafe fn As_PrimitiveArray(self) -> Local_PrimitiveArray { Local_PrimitiveArray::Cast_Data(self) }
}

impl Local_Number {
    #[inline(always)]
    pub unsafe fn As_Int32(self) -> Local_Int32 { Local_Int32::Cast_Number(self) }
}

impl Local_String_ {
    #[inline(always)]
    pub unsafe fn As_Value(self) -> Local_Value { Local_Value::Cast_String_(self) }
}

impl Local_Value {
    #[inline(always)]
    pub unsafe fn As_DataView(self) -> Local_DataView { Local_DataView::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_Date(self) -> Local_Date { Local_Date::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_Float32Array(self) -> Local_Float32Array { Local_Float32Array::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_Float64Array(self) -> Local_Float64Array { Local_Float64Array::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_Int16Array(self) -> Local_Int16Array { Local_Int16Array::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_Int32Array(self) -> Local_Int32Array { Local_Int32Array::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_Int8Array(self) -> Local_Int8Array { Local_Int8Array::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_Map(self) -> Local_Map { Local_Map::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_SharedArrayBuffer(self) -> Local_SharedArrayBuffer { Local_SharedArrayBuffer::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_Uint16Array(self) -> Local_Uint16Array { Local_Uint16Array::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_Uint32Array(self) -> Local_Uint32Array { Local_Uint32Array::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_Uint8Array(self) -> Local_Uint8Array { Local_Uint8Array::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_Uint8ClampedArray(self) -> Local_Uint8ClampedArray { Local_Uint8ClampedArray::Cast_Value(self) }
}

impl Local_String_ {
    #[inline(always)]
    pub unsafe fn New_Local_String_(isolate: *mut Isolate, that: Self) -> Self {
        Self::New(isolate, IndirectHandleBase::value_String__1(&raw const that.base.base))
    }
}

impl Local_Value {
    #[inline(always)]
    pub unsafe fn New_Local_Value(isolate: *mut Isolate, that: Self) -> Self {
        Self::New(isolate, IndirectHandleBase::value_Value_1(&raw const that.base.base))
    }
}

impl Local_Array {
    #[inline(always)]
    pub unsafe fn New_PersistentBase_Array_ref(isolate: *mut Isolate, that: *const PersistentBase_Array) -> Self {
        Self::New(isolate, IndirectHandleBase::value_Array_1(that as *const IndirectHandleBase))
    }
}

impl Local_Map {
    #[inline(always)]
    pub unsafe fn New_PersistentBase_Map_ref(isolate: *mut Isolate, that: *const PersistentBase_Map) -> Self {
        Self::New(isolate, IndirectHandleBase::value_Map_1(that as *const IndirectHandleBase))
    }
}

impl Local_Data {
    #[inline(always)]
    pub unsafe fn New_BasicTracedReference_Data_ref(
        isolate: *mut Isolate,
        that: *const BasicTracedReference_Data,
    ) -> Self {
        Self::New_Data_ptr(isolate, IndirectHandleBase::value_Data_1(&raw const (*that).base.base))
    }
}

impl Local_Object {
    #[inline]
    pub unsafe fn new_Local_Object_ref(other: Self, do_not_check: StackAllocated_0_no_checking_tag) -> Self {
        let this = Self { base: other.base };
        _ = StackAllocated_0::new(do_not_check);
        this
    }
}

impl Local_Array {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut Array) -> Self {
        Self::new_LocalBase_Array_ref(LocalBase_Array::New_Array_ptr(isolate, that))
    }
}

impl Local_Map {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut Map) -> Self {
        Self::new_LocalBase_Map_ref(LocalBase_Map::New_Map_ptr(isolate, that))
    }
}

impl LocalUnchecked_Object {
    // Implicit conversion from Local.
    #[inline]
    pub unsafe fn new(other: Local_Object) -> Self {
        Self { base: Local_Object::new_Local_Object_ref(other, StackAllocated_0::do_not_check) }
    }
}

impl LocalVector_Context {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, n: usize) -> *mut Local_Context {
        vector_LocalUnchecked_Context::op_index(&raw mut (*this).backing_, n) as *mut Local_Context
    }
}

impl LocalVector_Object {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, x: Local_Object) {
        vector_LocalUnchecked_Object::push_back(&raw mut (*this).backing_, &mut LocalUnchecked_Object::new(x));
    }
}

impl MaybeLocal_Data {
    // *
    // Implicitly construct MaybeLocal from Local.
    #[inline(always)]
    pub unsafe fn new_String_(that: Local_String_) -> Self { Self { local_: Local_Data::new_String_(that) } }
}

impl MaybeLocal_Value {
    #[inline(always)]
    pub unsafe fn new_Promise(that: Local_Promise) -> Self { Self { local_: Local_Value::new_Promise(that) } }
}

impl MaybeLocal_Data {
    // *
    // Implicitly up-cast MaybeLocal<S> to MaybeLocal<T> if T is a base of S.
    #[inline(always)]
    pub unsafe fn new_String__MaybeLocal_String_(that: MaybeLocal_String_) -> Self {
        Self { local_: Local_Data::new_String_(that.local_) }
    }
}

impl MaybeLocal_Value {
    #[inline(always)]
    pub unsafe fn new_String__MaybeLocal_String_(that: MaybeLocal_String_) -> Self {
        Self { local_: Local_Value::new_String_(that.local_) }
    }
}

impl MaybeLocal_ArrayBuffer {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.local_.base.base.IsEmpty() }
}

impl MaybeLocal_Data {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.local_.base.base.IsEmpty() }
}

impl MaybeLocal_ArrayBuffer {
    #[inline(always)]
    pub unsafe fn ToLocalChecked(this: *mut Self) -> Local_ArrayBuffer {
        if (*this).IsEmpty() {
            ToLocalEmpty();
        }
        (*this).local_
    }
}

impl MaybeLocal_BigInt {
    #[inline(always)]
    pub unsafe fn ToLocalChecked(this: *mut Self) -> Local_BigInt {
        if (*this).IsEmpty() {
            ToLocalEmpty();
        }
        (*this).local_
    }
}

impl MaybeLocal_Data {
    #[inline(always)]
    pub unsafe fn ToLocalChecked(this: *mut Self) -> Local_Data {
        if (*this).IsEmpty() {
            ToLocalEmpty();
        }
        (*this).local_
    }
}

impl MaybeLocal_Map {
    #[inline(always)]
    pub unsafe fn ToLocalChecked(this: *mut Self) -> Local_Map {
        if (*this).IsEmpty() {
            ToLocalEmpty();
        }
        (*this).local_
    }
}

impl MaybeLocal_Proxy {
    #[inline(always)]
    pub unsafe fn ToLocalChecked(this: *mut Self) -> Local_Proxy {
        if (*this).IsEmpty() {
            ToLocalEmpty();
        }
        (*this).local_
    }
}

impl v8_MaybeLocal_Script_d6e5f {
    // *
    // Converts this MaybeLocal<> to a Local<>, using a default value if this
    // MaybeLocal<> is empty.
    #[inline(always)]
    pub unsafe fn FromMaybe_Script(self, default_value: v8_Local_Script_c65f6) -> v8_Local_Script_c65f6 {
        if self.IsEmpty() { default_value } else { self.local_ }
    }
}

impl EscapableHandleScope {
    #[inline(always)]
    pub unsafe fn Escape_Array(this: *mut Self, mut value: Local_Array) -> Local_Array {
        if value.base.base.IsEmpty() {
            return value;
        }
        Local_Array::FromSlot(EscapableHandleScopeBase::EscapeSlot(
            this as *mut EscapableHandleScopeBase,
            *IndirectHandleBase::slot(&raw mut value.base.base),
        ))
    }

    #[inline(always)]
    pub unsafe fn Escape_Module(this: *mut Self, mut value: Local_Module) -> Local_Module {
        if value.base.base.IsEmpty() {
            return value;
        }
        Local_Module::FromSlot(EscapableHandleScopeBase::EscapeSlot(
            this as *mut EscapableHandleScopeBase,
            *IndirectHandleBase::slot(&raw mut value.base.base),
        ))
    }

    #[inline(always)]
    pub unsafe fn Escape_String_(this: *mut Self, mut value: Local_String_) -> Local_String_ {
        if value.base.base.IsEmpty() {
            return value;
        }
        Local_String_::FromSlot(EscapableHandleScopeBase::EscapeSlot(
            this as *mut EscapableHandleScopeBase,
            *IndirectHandleBase::slot(&raw mut value.base.base),
        ))
    }

    #[inline(always)]
    pub unsafe fn EscapeMaybe_String_(this: *mut Self, value: MaybeLocal_String_) -> MaybeLocal_String_ {
        MaybeLocal_String_::new_String_(Self::Escape_String_(this, value.FromMaybe_String_(Local_String_::new())))
    }
}
