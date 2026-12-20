// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-local-handle.h

use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_container::Map;
use crate::include::v8_handle_base::{IndirectHandleBase, StackAllocated_0, StackAllocated_0_no_checking_tag};
use crate::include::v8_internal::{HandleHelper, ValueHelper};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    EscapableHandleScope, EscapableHandleScopeBase, HandleScope, LocalBase_ArrayBufferView, LocalBase_Context,
    LocalBase_Data, LocalBase_FixedArray, LocalBase_FunctionTemplate, LocalBase_Int32, LocalBase_Module,
    LocalBase_Number, LocalBase_Object, LocalBase_ObjectTemplate, LocalBase_Private, LocalBase_SharedArrayBuffer,
    LocalBase_Signature, LocalBase_String_, LocalBase_Symbol, LocalBase_Uint32, LocalBase_Uint8Array,
    LocalBase_UnboundScript, LocalBase_Value, LocalBase_WasmModuleObject, LocalVector_Module, LocalVector_Value,
    Local_ArrayBuffer, Local_ArrayBufferView, Local_CompileHintsCollector, Local_Context, Local_Data,
    Local_DictionaryTemplate, Local_FixedArray, Local_Function, Local_FunctionTemplate, Local_Int32, Local_Integer,
    Local_Map, Local_Message, Local_Module, Local_Number, Local_Object, Local_ObjectTemplate, Local_Private,
    Local_Promise, Local_SharedArrayBuffer, Local_Signature, Local_String_, Local_Symbol, Local_Uint32,
    Local_Uint8Array, Local_UnboundScript, Local_Value, Local_WasmModuleObject, MaybeLocal_Integer, MaybeLocal_Number,
    MaybeLocal_Value, MaybeLocal_WasmModuleObject,
};
use crate::include::v8_message::Message;
use crate::include::v8_persistent_handle::{PersistentBase_SharedArrayBuffer, PersistentBase_WasmModuleObject};
use crate::include::v8_primitive::Number;
use crate::include::v8_script::{CompileHintsCollector, UnboundScript};
use crate::include::v8_template::DictionaryTemplate;
use crate::include::v8_wasm::WasmModuleObject;
use crate::src::api::api::ToLocalEmpty;
use crate::src::copies::lib::__vector::vector::{vector_LocalUnchecked_Module, vector_LocalUnchecked_Value};
use crate::test_::unittests::copies::include::v8_persistent_handle::PersistentBase_UnboundScript;
use crate::test_::unittests::copies::include::v8_traced_handle::BasicTracedReference_Private;
use crate::test_::unittests::copies::lib::__memory::allocator::allocator_LocalUnchecked_FixedArray;
use crate::test_::unittests::copies::lib::__vector::vector::vector_LocalUnchecked_FixedArray;

impl LocalBase_Symbol {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_Signature {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_ArrayBufferView {
    #[inline(always)]
    pub unsafe fn new_Object(other: LocalBase_Object) -> Self { Self { base: other.base } }
}

impl LocalBase_Int32 {
    #[inline(always)]
    pub unsafe fn new_Data(other: LocalBase_Data) -> Self { Self { base: other.base } }
}

impl LocalBase_Number {
    #[inline(always)]
    pub unsafe fn new_Uint32(other: LocalBase_Uint32) -> Self { Self { base: other.base } }
}

impl LocalBase_Object {
    #[inline(always)]
    pub unsafe fn new_Uint8Array(other: LocalBase_Uint8Array) -> Self { Self { base: other.base } }
}

impl LocalBase_Value {
    #[inline(always)]
    pub unsafe fn new_Uint8Array(other: LocalBase_Uint8Array) -> Self { Self { base: other.base } }
}

impl LocalBase_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn new_Object(other: LocalBase_Object) -> Self { Self { base: other.base } }
}

impl LocalBase_SharedArrayBuffer {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, value: usize) -> Self {
        Self::new_usize_ptr(HandleScope::CreateHandle(isolate, value))
    }
}

impl LocalBase_UnboundScript {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, value: usize) -> Self {
        Self::new_usize_ptr(HandleScope::CreateHandle(isolate, value))
    }
}

impl LocalBase_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, value: usize) -> Self {
        Self::new_usize_ptr(HandleScope::CreateHandle(isolate, value))
    }
}

impl LocalBase_SharedArrayBuffer {
    #[inline(always)]
    pub unsafe fn New_SharedArrayBuffer_ptr(isolate: *mut Isolate, that: *mut SharedArrayBuffer) -> Self {
        if ValueHelper::IsEmpty_SharedArrayBuffer(that) {
            return Self::new();
        }
        Self::New(isolate, ValueHelper::ValueAsAddress_SharedArrayBuffer(that))
    }
}

impl LocalBase_UnboundScript {
    #[inline(always)]
    pub unsafe fn New_UnboundScript_ptr(isolate: *mut Isolate, that: *mut UnboundScript) -> Self {
        if ValueHelper::IsEmpty_UnboundScript(that) {
            return Self::new();
        }
        Self::New(isolate, ValueHelper::ValueAsAddress_UnboundScript(that))
    }
}

impl LocalBase_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn New_WasmModuleObject_ptr(isolate: *mut Isolate, that: *mut WasmModuleObject) -> Self {
        if ValueHelper::IsEmpty_WasmModuleObject(that) {
            return Self::new();
        }
        Self::New(isolate, ValueHelper::ValueAsAddress_WasmModuleObject(that))
    }
}

impl LocalBase_Context {
    #[inline(always)]
    pub unsafe fn FromRepr(repr: *mut usize) -> Self { Self::new_usize_ptr(repr) }
}

impl LocalBase_FunctionTemplate {
    #[inline(always)]
    pub unsafe fn FromRepr(repr: *mut usize) -> Self { Self::new_usize_ptr(repr) }
}

impl LocalBase_Module {
    #[inline(always)]
    pub unsafe fn FromRepr(repr: *mut usize) -> Self { Self::new_usize_ptr(repr) }
}

impl LocalBase_Number {
    #[inline(always)]
    pub unsafe fn FromRepr(repr: *mut usize) -> Self { Self::new_usize_ptr(repr) }
}

impl LocalBase_Object {
    #[inline(always)]
    pub unsafe fn FromRepr(repr: *mut usize) -> Self { Self::new_usize_ptr(repr) }
}

impl LocalBase_ObjectTemplate {
    #[inline(always)]
    pub unsafe fn FromRepr(repr: *mut usize) -> Self { Self::new_usize_ptr(repr) }
}

impl LocalBase_Private {
    #[inline(always)]
    pub unsafe fn FromRepr(repr: *mut usize) -> Self { Self::new_usize_ptr(repr) }
}

impl LocalBase_Signature {
    #[inline(always)]
    pub unsafe fn FromRepr(repr: *mut usize) -> Self { Self::new_usize_ptr(repr) }
}

impl LocalBase_String_ {
    #[inline(always)]
    pub unsafe fn FromRepr(repr: *mut usize) -> Self { Self::new_usize_ptr(repr) }
}

impl LocalBase_Value {
    #[inline(always)]
    pub unsafe fn FromRepr(repr: *mut usize) -> Self { Self::new_usize_ptr(repr) }
}

impl Local_FixedArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_FixedArray::new() } }
}

impl Local_Symbol {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_Symbol::new() } }
}

impl Local_Object {
    // *
    // Constructor for handling automatic up casting.
    // Ex. Local<Object> can be passed when Local<Value> is expected but not
    // the other way round.
    #[inline(always)]
    pub unsafe fn new_Uint8Array(that: Local_Uint8Array) -> Self {
        Self { base: LocalBase_Object::new_Uint8Array(that.base) }
    }
}

impl Local_Value {
    #[inline(always)]
    pub unsafe fn new_Uint8Array(that: Local_Uint8Array) -> Self {
        Self { base: LocalBase_Value::new_Uint8Array(that.base) }
    }
}

impl Local_CompileHintsCollector {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut CompileHintsCollector {
        IndirectHandleBase::value_CompileHintsCollector_0(&raw const (*this).base.base)
    }
}

impl Local_DictionaryTemplate {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut DictionaryTemplate {
        IndirectHandleBase::value_DictionaryTemplate_0(&raw const (*this).base.base)
    }
}

impl Local_Map {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut Map { Self::op_arrow(this) }
}

impl Local_Message {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut Message { Self::op_arrow(this) }
}

impl Local_Number {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut Number { Self::op_arrow(this) }
}

impl Local_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut WasmModuleObject { Self::op_arrow(this) }
}

impl Local_ArrayBuffer {
    #[inline(always)]
    pub unsafe fn op_eq_Value(this: *const Self, that: *const Local_Value) -> bool {
        HandleHelper::EqualHandles_Local_ArrayBuffer_Local_Value(*this, that)
    }
}

impl Local_Data {
    #[inline(always)]
    pub unsafe fn op_eq_Symbol(this: *const Self, that: *const Local_Symbol) -> bool {
        HandleHelper::EqualHandles_Local_Data_Local_Symbol(*this, that)
    }
}

impl Local_Object {
    #[inline(always)]
    pub unsafe fn op_eq_Object(this: *const Self, that: *const Self) -> bool {
        HandleHelper::EqualHandles_Local_Object_Local_Object(*this, that)
    }
}

impl Local_SharedArrayBuffer {
    #[inline(always)]
    pub unsafe fn op_eq_SharedArrayBuffer(this: *const Self, that: *const Self) -> bool {
        HandleHelper::EqualHandles_11d7(*this, that)
    }

    #[inline(always)]
    pub unsafe fn op_eq_Value(this: *const Self, that: *const Local_Value) -> bool {
        HandleHelper::EqualHandles_f3a9(*this, that)
    }
}

impl Local_Value {
    #[inline(always)]
    pub unsafe fn op_eq_Integer(this: *const Self, that: *const Local_Integer) -> bool {
        HandleHelper::EqualHandles_Local_Value_Local_Integer(*this, that)
    }

    #[inline(always)]
    pub unsafe fn op_eq_Object(this: *const Self, that: *const Local_Object) -> bool {
        HandleHelper::EqualHandles_Local_Value_Local_Object(*this, that)
    }
}

impl Local_Object {
    #[inline(always)]
    pub unsafe fn op_ne_Object(this: *const Self, that: *const Self) -> bool { !Self::op_eq_Object(this, that) }
}

impl Local_ArrayBufferView {
    // *
    // Cast a handle to a subclass, e.g. Local<Value> to Local<Object>.
    // This is only valid if the handle actually refers to a value of the
    // target type or if the handle is empty.
    #[inline(always)]
    pub unsafe fn Cast_Object(that: Local_Object) -> Self {
        Self::new(LocalBase_ArrayBufferView::new_Object(that.base))
    }
}

impl Local_Function {
    #[inline(always)]
    pub unsafe fn Cast_Function(that: Self) -> Self { Self::new_LocalBase_Function_ref(that.base) }
}

impl Local_Int32 {
    #[inline(always)]
    pub unsafe fn Cast_Data(that: Local_Data) -> Self {
        Self::new_LocalBase_Int32_ref(LocalBase_Int32::new_Data(that.base))
    }
}

impl Local_Number {
    #[inline(always)]
    pub unsafe fn Cast_Uint32(that: Local_Uint32) -> Self {
        Self::new_LocalBase_Number_ref(LocalBase_Number::new_Uint32(that.base))
    }
}

impl Local_Object {
    #[inline(always)]
    pub unsafe fn Cast_Map(that: Local_Map) -> Self {
        Self::new_LocalBase_Object_ref(LocalBase_Object::new_Map(that.base))
    }
}

impl Local_Promise {
    #[inline(always)]
    pub unsafe fn Cast_Promise(that: Self) -> Self { Self::new_LocalBase_Promise_ref(that.base) }
}

impl Local_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn Cast_Object(that: Local_Object) -> Self {
        Self::new_LocalBase_WasmModuleObject_ref(LocalBase_WasmModuleObject::new_Object(that.base))
    }
}

impl Local_Data {
    // *
    // Calling this is equivalent to Local<S>::Cast().
    // In particular, this is only valid if the handle actually refers to a value
    // of the target type or if the handle is empty.
    #[inline(always)]
    pub unsafe fn As_Int32(self) -> Local_Int32 { Local_Int32::Cast_Data(self) }
}

impl Local_Function {
    #[inline(always)]
    pub unsafe fn As_Function(self) -> Self { Self::Cast_Function(self) }
}

impl Local_Map {
    #[inline(always)]
    pub unsafe fn As_Object(self) -> Local_Object { Local_Object::Cast_Map(self) }
}

impl Local_Object {
    #[inline(always)]
    pub unsafe fn As_WasmModuleObject(self) -> Local_WasmModuleObject { Local_WasmModuleObject::Cast_Object(self) }
}

impl Local_Promise {
    #[inline(always)]
    pub unsafe fn As_Promise(self) -> Self { Self::Cast_Promise(self) }
}

impl Local_Uint32 {
    #[inline(always)]
    pub unsafe fn As_Number(self) -> Local_Number { Local_Number::Cast_Uint32(self) }
}

impl Local_Context {
    #[inline(always)]
    pub unsafe fn New_Local_Context(isolate: *mut Isolate, that: Self) -> Self {
        Self::New(isolate, IndirectHandleBase::value_Context_1(&raw const that.base.base))
    }
}

impl Local_FunctionTemplate {
    #[inline(always)]
    pub unsafe fn New_Local_FunctionTemplate(isolate: *mut Isolate, that: Self) -> Self {
        Self::New(isolate, IndirectHandleBase::value_FunctionTemplate_1(&raw const that.base.base))
    }
}

impl Local_Object {
    #[inline(always)]
    pub unsafe fn New_Local_Object(isolate: *mut Isolate, that: Self) -> Self {
        Self::New(isolate, IndirectHandleBase::value_Object_1(&raw const that.base.base))
    }
}

impl Local_SharedArrayBuffer {
    #[inline(always)]
    pub unsafe fn New_PersistentBase_SharedArrayBuffer_ref(
        isolate: *mut Isolate,
        that: *const PersistentBase_SharedArrayBuffer,
    ) -> Self {
        Self::New(isolate, IndirectHandleBase::value_SharedArrayBuffer_1(that as *const IndirectHandleBase))
    }
}

impl Local_UnboundScript {
    #[inline(always)]
    pub unsafe fn New_PersistentBase_UnboundScript_ref(
        isolate: *mut Isolate,
        that: *const PersistentBase_UnboundScript,
    ) -> Self {
        Self::New(isolate, IndirectHandleBase::value_UnboundScript_1(that as *const IndirectHandleBase))
    }
}

impl Local_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn New_PersistentBase_WasmModuleObject_ref(
        isolate: *mut Isolate,
        that: *const PersistentBase_WasmModuleObject,
    ) -> Self {
        Self::New(isolate, IndirectHandleBase::value_WasmModuleObject_1(that as *const IndirectHandleBase))
    }
}

impl Local_Private {
    #[inline(always)]
    pub unsafe fn New_BasicTracedReference_Private_ref(
        isolate: *mut Isolate,
        that: *const BasicTracedReference_Private,
    ) -> Self {
        Self::New(isolate, IndirectHandleBase::value_Private_1(&raw const (*that).base.base))
    }
}

impl Local_FixedArray {
    #[inline]
    pub unsafe fn new_no_checking_tag(do_not_check: StackAllocated_0_no_checking_tag) -> Self {
        let this = Self { base: LocalBase_FixedArray::new() };
        _ = StackAllocated_0::new(do_not_check);
        this
    }
}

impl Local_Context {
    #[inline(always)]
    pub unsafe fn FromRepr(repr: *mut usize) -> Self {
        Self::new_LocalBase_Context_ref(LocalBase_Context::FromRepr(repr))
    }
}

impl Local_FunctionTemplate {
    #[inline(always)]
    pub unsafe fn FromRepr(repr: *mut usize) -> Self {
        Self::new_LocalBase_FunctionTemplate_ref(LocalBase_FunctionTemplate::FromRepr(repr))
    }
}

impl Local_Module {
    #[inline(always)]
    pub unsafe fn FromRepr(repr: *mut usize) -> Self {
        Self::new_LocalBase_Module_ref(LocalBase_Module::FromRepr(repr))
    }
}

impl Local_Number {
    #[inline(always)]
    pub unsafe fn FromRepr(repr: *mut usize) -> Self {
        Self::new_LocalBase_Number_ref(LocalBase_Number::FromRepr(repr))
    }
}

impl Local_Object {
    #[inline(always)]
    pub unsafe fn FromRepr(repr: *mut usize) -> Self {
        Self::new_LocalBase_Object_ref(LocalBase_Object::FromRepr(repr))
    }
}

impl Local_ObjectTemplate {
    #[inline(always)]
    pub unsafe fn FromRepr(repr: *mut usize) -> Self {
        Self::new_LocalBase_ObjectTemplate_ref(LocalBase_ObjectTemplate::FromRepr(repr))
    }
}

impl Local_Private {
    #[inline(always)]
    pub unsafe fn FromRepr(repr: *mut usize) -> Self {
        Self::new_LocalBase_Private_ref(LocalBase_Private::FromRepr(repr))
    }
}

impl Local_Signature {
    #[inline(always)]
    pub unsafe fn FromRepr(repr: *mut usize) -> Self {
        Self::new_LocalBase_Signature_ref(LocalBase_Signature::FromRepr(repr))
    }
}

impl Local_String_ {
    #[inline(always)]
    pub unsafe fn FromRepr(repr: *mut usize) -> Self {
        Self::new_LocalBase_String__ref(LocalBase_String_::FromRepr(repr))
    }
}

impl Local_Value {
    #[inline(always)]
    pub unsafe fn FromRepr(repr: *mut usize) -> Self { Self::new_LocalBase_Value_ref(LocalBase_Value::FromRepr(repr)) }
}

impl Local_SharedArrayBuffer {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut SharedArrayBuffer) -> Self {
        Self::new_LocalBase_SharedArrayBuffer_ref(LocalBase_SharedArrayBuffer::New_SharedArrayBuffer_ptr(isolate, that))
    }
}

impl Local_UnboundScript {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut UnboundScript) -> Self {
        Self::new_LocalBase_UnboundScript_ref(LocalBase_UnboundScript::New_UnboundScript_ptr(isolate, that))
    }
}

impl Local_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut WasmModuleObject) -> Self {
        Self::new_LocalBase_WasmModuleObject_ref(LocalBase_WasmModuleObject::New_WasmModuleObject_ptr(isolate, that))
    }
}

impl Local_Number {
    // Unsafe cast, should be avoided.
    #[inline(always)]
    pub unsafe fn UnsafeAs_Value(this: *const Self) -> Local_Value {
        Local_Value::new_LocalBase_Value_ref(LocalBase_Value::new_Number((*this).base))
    }
}

impl Local_Object {
    #[inline(always)]
    pub unsafe fn UnsafeAs_Value(this: *const Self) -> Local_Value {
        Local_Value::new_LocalBase_Value_ref(LocalBase_Value::new_Object((*this).base))
    }
}

// A local variant that is suitable for off-stack allocation.
// Used internally by LocalVector<T>. Not to be used directly!
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalUnchecked_FixedArray {
    pub base: Local_FixedArray,
}

impl LocalUnchecked_FixedArray {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: Local_FixedArray::new_no_checking_tag(StackAllocated_0::do_not_check) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalVector_FixedArray {
    pub backing_: vector_LocalUnchecked_FixedArray,
}

impl rt::Destroy for LocalVector_FixedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalVector_FixedArray) { LocalVector_FixedArray::dtor(this) }
}

impl LocalVector_FixedArray {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_LocalUnchecked_FixedArray::dtor(&raw mut (*this).backing_); }

    #[inline]
    pub unsafe fn make_allocator(isolate: *mut Isolate) -> allocator_LocalUnchecked_FixedArray {
        rt::zeroed!(allocator_LocalUnchecked_FixedArray)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, n: usize) {
        vector_LocalUnchecked_FixedArray::ctor(&raw mut (*this).backing_, n, Self::make_allocator(isolate));
    }
}

impl LocalVector_Module {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { vector_LocalUnchecked_Module::size(&raw const (*this).backing_) }
}

impl LocalVector_FixedArray {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, n: usize) -> *mut Local_FixedArray {
        vector_LocalUnchecked_FixedArray::op_index(&raw mut (*this).backing_, n) as *mut Local_FixedArray
    }
}

impl LocalVector_Value {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { vector_LocalUnchecked_Value::clear(&raw mut (*this).backing_); }
}

// *
// A MaybeLocal<> is a wrapper around Local<> that enforces a check whether
// the Local<> is empty before it can be used.
//
// If an API method returns a MaybeLocal<>, the API method can potentially fail
// either because an exception is thrown, or because an exception is pending,
// e.g. because a previous API call threw an exception that hasn't been caught
// yet, or because a TerminateExecution exception was thrown. In that case, an
// empty MaybeLocal is returned.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeLocal_FunctionTemplate {
    pub local_: Local_FunctionTemplate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeLocal_Private {
    pub local_: Local_Private,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeLocal_Signature {
    pub local_: Local_Signature,
}

impl MaybeLocal_FunctionTemplate {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { local_: Local_FunctionTemplate::new() } }
}

impl MaybeLocal_Number {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { local_: Local_Number::new() } }
}

impl MaybeLocal_Private {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { local_: Local_Private::new() } }
}

impl MaybeLocal_Signature {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { local_: Local_Signature::new() } }
}

impl MaybeLocal_FunctionTemplate {
    // *
    // Implicitly construct MaybeLocal from Local.
    #[inline(always)]
    pub unsafe fn new_FunctionTemplate(that: Local_FunctionTemplate) -> Self { Self { local_: that } }
}

impl MaybeLocal_Private {
    #[inline(always)]
    pub unsafe fn new_Private(that: Local_Private) -> Self { Self { local_: that } }
}

impl MaybeLocal_Signature {
    #[inline(always)]
    pub unsafe fn new_Signature(that: Local_Signature) -> Self { Self { local_: that } }
}

impl MaybeLocal_Value {
    #[inline(always)]
    pub unsafe fn new_Integer(that: Local_Integer) -> Self { Self { local_: Local_Value::new_Integer(that) } }
}

impl MaybeLocal_FunctionTemplate {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.local_.base.base.IsEmpty() }
}

impl MaybeLocal_Private {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.local_.base.base.IsEmpty() }
}

impl MaybeLocal_Signature {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.local_.base.base.IsEmpty() }
}

impl MaybeLocal_FunctionTemplate {
    #[inline(always)]
    pub unsafe fn ToLocalChecked(this: *mut Self) -> Local_FunctionTemplate {
        if (*this).IsEmpty() {
            ToLocalEmpty();
        }
        (*this).local_
    }
}

impl MaybeLocal_Integer {
    #[inline(always)]
    pub unsafe fn ToLocalChecked(this: *mut Self) -> Local_Integer {
        if (*this).IsEmpty() {
            ToLocalEmpty();
        }
        (*this).local_
    }
}

impl MaybeLocal_Private {
    #[inline(always)]
    pub unsafe fn ToLocalChecked(this: *mut Self) -> Local_Private {
        if (*this).IsEmpty() {
            ToLocalEmpty();
        }
        (*this).local_
    }
}

impl MaybeLocal_Signature {
    #[inline(always)]
    pub unsafe fn ToLocalChecked(this: *mut Self) -> Local_Signature {
        if (*this).IsEmpty() {
            ToLocalEmpty();
        }
        (*this).local_
    }
}

impl MaybeLocal_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn ToLocalChecked(this: *mut Self) -> Local_WasmModuleObject {
        if (*this).IsEmpty() {
            ToLocalEmpty();
        }
        (*this).local_
    }
}

impl EscapableHandleScope {
    #[inline(always)]
    pub unsafe fn Escape_FixedArray(this: *mut Self, mut value: Local_FixedArray) -> Local_FixedArray {
        if value.base.base.IsEmpty() {
            return value;
        }
        Local_FixedArray::FromSlot(EscapableHandleScopeBase::EscapeSlot(
            this as *mut EscapableHandleScopeBase,
            *IndirectHandleBase::slot(&raw mut value.base.base),
        ))
    }
}
