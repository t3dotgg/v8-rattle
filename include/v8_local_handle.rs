// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-local-handle.h

use crate::include::v8_array_buffer::{ArrayBuffer, ArrayBufferBase, ArrayBufferView, DataView, SharedArrayBuffer};
use crate::include::v8_container::{Array, Map, Set};
use crate::include::v8_context::Context;
use crate::include::v8_cpp_heap_external::CppHeapExternal;
use crate::include::v8_data::{Data, FixedArray};
use crate::include::v8_date::Date;
use crate::include::v8_debug::{StackFrame, StackTrace};
use crate::include::v8_external::External;
use crate::include::v8_function::Function;
use crate::include::v8_handle_base::{IndirectHandleBase, StackAllocated_0, StackAllocated_0_no_checking_tag};
use crate::include::v8_internal::{HandleHelper, Internals, ValueHelper};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_message::Message;
use crate::include::v8_object::{Object, Private};
use crate::include::v8_persistent_handle::{
    PersistentBase_ArrayBuffer, PersistentBase_Context, PersistentBase_EphemeronTable, PersistentBase_FixedArray,
    PersistentBase_Function, PersistentBase_FunctionTemplate, PersistentBase_Module, PersistentBase_Object,
    PersistentBase_ObjectTemplate, PersistentBase_Private, PersistentBase_Promise, PersistentBase_RegExp,
    PersistentBase_Resolver, PersistentBase_ScriptSource, PersistentBase_String_, PersistentBase_Value,
    PersistentBase_WasmMemoryObject, v8_PersistentBase_Script_834a7, v8_PersistentBase_Script_92194,
};
use crate::include::v8_primitive::{
    BigInt, Boolean, Int32, Integer, Name, Number, Primitive, PrimitiveArray, String_, Symbol, Uint32,
};
use crate::include::v8_primitive_object::{BigIntObject, BooleanObject, NumberObject, StringObject, SymbolObject};
use crate::include::v8_promise::{Promise, Promise_Resolver};
use crate::include::v8_proxy::Proxy;
use crate::include::v8_regexp::RegExp;
use crate::include::v8_script::{Module, ModuleRequest, Script, UnboundModuleScript, UnboundScript};
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Signature};
use crate::include::v8_traced_handle::{
    BasicTracedReference_Object, BasicTracedReference_ObjectTemplate, BasicTracedReference_PrimitiveArray,
};
use crate::include::v8_typed_array::{TypedArray, Uint8Array};
use crate::include::v8_value::Value;
use crate::include::v8_wasm::{WasmMemoryObject, WasmModuleObject};
use crate::lib::__utility::swap::swap_usize_ptr;
use crate::src::api::api::ToLocalEmpty;
use crate::src::copies::include::v8_internal::{WrappedIterator_6d8a, WrappedIterator_6f49};
use crate::src::copies::lib::__memory::allocator::{
    allocator_LocalUnchecked_Array, allocator_LocalUnchecked_Context, allocator_LocalUnchecked_Message,
    allocator_LocalUnchecked_Module, allocator_LocalUnchecked_Name, allocator_LocalUnchecked_Object,
    allocator_LocalUnchecked_Value,
};
use crate::src::copies::lib::__vector::vector::{
    vector_LocalUnchecked_Array, vector_LocalUnchecked_Context, vector_LocalUnchecked_Message,
    vector_LocalUnchecked_Module, vector_LocalUnchecked_Name, vector_LocalUnchecked_Object,
    vector_LocalUnchecked_Value,
};
use crate::src::debug::debug_interface::{
    AccessorPair, EphemeronTable, GeneratorObject, ScriptSource, WasmScript, WasmValueObject,
};

// *
// A stack-allocated class that governs a number of local handles.
// After a handle scope has been created, all local handles will be
// allocated within that handle scope until either the handle scope is
// deleted or another handle scope is created.  If there is already a
// handle scope and a new one is created, all allocations will take
// place in the new handle scope until it is deleted.  After that,
// new handles will again be allocated in the original handle scope.
//
// After the handle scope of a local handle has been deleted the
// garbage collector will no longer track the object stored in the
// handle and may deallocate it.  The behavior of accessing a handle
// for which the handle scope has been deleted is undefined.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleScope {
    pub isolate_: *mut Isolate,
    pub prev_next_: *mut usize,
    pub prev_limit_: *mut usize,
}

impl rt::Destroy for HandleScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut HandleScope) { HandleScope::dtor(this) }
}

impl HandleScope {
    #[inline(always)]
    pub unsafe fn new(v8_isolate: *mut Isolate) -> Self {
        let mut this = Self {
            isolate_: std::ptr::null_mut::<Isolate>(),
            prev_next_: std::ptr::null_mut::<usize>(),
            prev_limit_: std::ptr::null_mut::<usize>(),
        };
        Self::Initialize(&raw mut this, v8_isolate);
        this
    }

    #[inline(always)]
    pub unsafe fn Initialize(this: *mut Self, v8_isolate: *mut Isolate) {
        let current = Internals::GetHandleScopeData(v8_isolate);
        (*this).isolate_ = v8_isolate;
        (*this).prev_next_ = (*current).next;
        (*this).prev_limit_ = (*current).limit;
        (*current).level_ = (*current).level_.wrapping_add(1);
    }

    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).isolate_.is_null() {
            return;
        }
        let current = Internals::GetHandleScopeData((*this).isolate_);
        swap_usize_ptr(&raw mut (*current).next, &raw mut (*this).prev_next_);
        (*current).level_ = (*current).level_.wrapping_sub(1);
        let mut limit = (*this).prev_next_;
        if (*current).limit != (*this).prev_limit_ {
            (*current).limit = (*this).prev_limit_;
            limit = (*this).prev_limit_;
            Self::DeleteExtensions(this, (*this).isolate_);
        }
    }

    #[inline(always)]
    pub unsafe fn CreateHandle(v8_isolate: *mut Isolate, value: usize) -> *mut usize {
        let data = Internals::GetHandleScopeData(v8_isolate);
        let mut result = (*data).next;
        if result == (*data).limit {
            result = Self::Extend(v8_isolate);
        }
        // Update the current next field, set the value in the created handle,
        // and return the result.
        (*data).next = (result as usize).wrapping_add(size_of::<usize>()) as *mut usize;
        *result = value;
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_Array {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_ArrayBuffer {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_ArrayBufferBase {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_ArrayBufferView {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_BigInt64Array {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_BigInt {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_BigIntObject {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_BigUint64Array {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_Boolean {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_BooleanObject {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_CompileHintsCollector {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_Context {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_CppHeapExternal {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_Data {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_DataView {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_Date {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_DictionaryTemplate {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_External {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_FixedArray {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_Float16Array {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_Float32Array {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_Float64Array {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_Function {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_FunctionTemplate {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_Int16Array {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_Int32 {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_Int32Array {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_Int8Array {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_Integer {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_Map {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_Message {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_Module {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_ModuleRequest {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_Name {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_Number {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_NumberObject {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_Numeric {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_Object {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_ObjectTemplate {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_Primitive {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_PrimitiveArray {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_Private {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_Resolver {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_Promise {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_Proxy {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_RegExp {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_LocalBase_Script_650b6 {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_Set {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_SharedArrayBuffer {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_Signature {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_StackFrame {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_StackTrace {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_String_ {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_StringObject {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_Symbol {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_SymbolObject {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_TypedArray {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_Uint16Array {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_Uint32 {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_Uint32Array {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_Uint8Array {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_Uint8ClampedArray {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_UnboundModuleScript {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_UnboundScript {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_Value {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_WasmMemoryMapDescriptor {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_WasmMemoryObject {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_WasmModuleObject {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_AccessorPair {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_EphemeronTable {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_GeneratorObject {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_LocalBase_Script_04b9a {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_ScriptSource {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_WasmScript {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase_WasmValueObject {
    pub base: IndirectHandleBase,
}

impl LocalBase_Array {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_ArrayBuffer {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_BigInt64Array {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_BigInt {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_BigUint64Array {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_Context {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_Data {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_FixedArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_Float16Array {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_Float32Array {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_Float64Array {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_Function {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_FunctionTemplate {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_Int16Array {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_Int32 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_Int32Array {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_Int8Array {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_Integer {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_Map {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_Message {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_Module {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_Number {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_Numeric {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_Object {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_ObjectTemplate {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_Primitive {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_PrimitiveArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_Private {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_Resolver {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_Promise {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_Proxy {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_RegExp {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl v8_LocalBase_Script_650b6 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_Set {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_SharedArrayBuffer {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_Signature {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_StackTrace {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_String_ {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_Uint16Array {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_Uint32 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_Uint32Array {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_Uint8Array {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_Uint8ClampedArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_UnboundScript {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_Value {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_WasmMemoryObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_EphemeronTable {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl v8_LocalBase_Script_04b9a {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_ScriptSource {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl LocalBase_Array {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_ArrayBuffer {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_ArrayBufferBase {
    #[inline(always)]
    pub unsafe fn new(location: *mut usize) -> Self { Self { base: IndirectHandleBase::new_usize_ptr(location) } }
}

impl LocalBase_BigInt64Array {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_BigInt {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_BigUint64Array {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_Boolean {
    #[inline(always)]
    pub unsafe fn new(location: *mut usize) -> Self { Self { base: IndirectHandleBase::new_usize_ptr(location) } }
}

impl LocalBase_CompileHintsCollector {
    #[inline(always)]
    pub unsafe fn new(location: *mut usize) -> Self { Self { base: IndirectHandleBase::new_usize_ptr(location) } }
}

impl LocalBase_Context {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_CppHeapExternal {
    #[inline(always)]
    pub unsafe fn new(location: *mut usize) -> Self { Self { base: IndirectHandleBase::new_usize_ptr(location) } }
}

impl LocalBase_Data {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_DataView {
    #[inline(always)]
    pub unsafe fn new(location: *mut usize) -> Self { Self { base: IndirectHandleBase::new_usize_ptr(location) } }
}

impl LocalBase_DictionaryTemplate {
    #[inline(always)]
    pub unsafe fn new(location: *mut usize) -> Self { Self { base: IndirectHandleBase::new_usize_ptr(location) } }
}

impl LocalBase_External {
    #[inline(always)]
    pub unsafe fn new(location: *mut usize) -> Self { Self { base: IndirectHandleBase::new_usize_ptr(location) } }
}

impl LocalBase_FixedArray {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_Float16Array {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_Float32Array {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_Float64Array {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_Function {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_FunctionTemplate {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_Int16Array {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_Int32 {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_Int32Array {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_Int8Array {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_Integer {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_Map {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_Message {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_Module {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_Name {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_Number {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_Numeric {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_Object {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_ObjectTemplate {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_Primitive {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_PrimitiveArray {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_Private {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_Resolver {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_Promise {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_Proxy {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_RegExp {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl v8_LocalBase_Script_650b6 {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_Set {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_SharedArrayBuffer {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_StackFrame {
    #[inline(always)]
    pub unsafe fn new(location: *mut usize) -> Self { Self { base: IndirectHandleBase::new_usize_ptr(location) } }
}

impl LocalBase_StackTrace {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_String_ {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_Symbol {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_Uint16Array {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_Uint32 {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_Uint32Array {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_Uint8Array {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_Uint8ClampedArray {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_UnboundModuleScript {
    #[inline(always)]
    pub unsafe fn new(location: *mut usize) -> Self { Self { base: IndirectHandleBase::new_usize_ptr(location) } }
}

impl LocalBase_UnboundScript {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_Value {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_WasmMemoryObject {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_EphemeronTable {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_GeneratorObject {
    #[inline(always)]
    pub unsafe fn new(location: *mut usize) -> Self { Self { base: IndirectHandleBase::new_usize_ptr(location) } }
}

impl v8_LocalBase_Script_04b9a {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_ScriptSource {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl LocalBase_Array {
    #[inline(always)]
    pub unsafe fn new_Object(other: LocalBase_Object) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_ArrayBuffer {
    #[inline(always)]
    pub unsafe fn new_ArrayBufferBase(other: LocalBase_ArrayBufferBase) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Object(other: LocalBase_Object) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_ArrayBufferBase {
    #[inline(always)]
    pub unsafe fn new_ArrayBuffer(other: LocalBase_ArrayBuffer) -> Self { Self { base: other.base } }
}

impl LocalBase_ArrayBufferView {
    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_BigInt {
    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_BigIntObject {
    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_Boolean {
    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_BooleanObject {
    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_Context {
    #[inline(always)]
    pub unsafe fn new_Data(other: LocalBase_Data) -> Self { Self { base: other.base } }
}

impl LocalBase_CppHeapExternal {
    #[inline(always)]
    pub unsafe fn new_Data(other: LocalBase_Data) -> Self { Self { base: other.base } }
}

impl LocalBase_Data {
    #[inline(always)]
    pub unsafe fn new_Array(other: LocalBase_Array) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Context(other: LocalBase_Context) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_CppHeapExternal(other: LocalBase_CppHeapExternal) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_External(other: LocalBase_External) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_FixedArray(other: LocalBase_FixedArray) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_FunctionTemplate(other: LocalBase_FunctionTemplate) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Integer(other: LocalBase_Integer) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Number(other: LocalBase_Number) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Object(other: LocalBase_Object) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_ObjectTemplate(other: LocalBase_ObjectTemplate) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Primitive(other: LocalBase_Primitive) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_PrimitiveArray(other: LocalBase_PrimitiveArray) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Resolver(other: LocalBase_Resolver) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_String_(other: LocalBase_String_) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Uint8Array(other: LocalBase_Uint8Array) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_DataView {
    #[inline(always)]
    pub unsafe fn new_Object(other: LocalBase_Object) -> Self { Self { base: other.base } }
}

impl LocalBase_Date {
    #[inline(always)]
    pub unsafe fn new_Object(other: LocalBase_Object) -> Self { Self { base: other.base } }
}

impl LocalBase_External {
    #[inline(always)]
    pub unsafe fn new_Data(other: LocalBase_Data) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_FixedArray {
    #[inline(always)]
    pub unsafe fn new_Data(other: LocalBase_Data) -> Self { Self { base: other.base } }
}

impl LocalBase_Function {
    #[inline(always)]
    pub unsafe fn new_Object(other: LocalBase_Object) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_Int32 {
    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_Integer {
    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_Map {
    #[inline(always)]
    pub unsafe fn new_Object(other: LocalBase_Object) -> Self { Self { base: other.base } }
}

impl LocalBase_ModuleRequest {
    #[inline(always)]
    pub unsafe fn new_Data(other: LocalBase_Data) -> Self { Self { base: other.base } }
}

impl LocalBase_Name {
    #[inline(always)]
    pub unsafe fn new_Primitive(other: LocalBase_Primitive) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Private(other: LocalBase_Private) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_String_(other: LocalBase_String_) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Symbol(other: LocalBase_Symbol) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_Number {
    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_NumberObject {
    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_Numeric {
    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_Object {
    #[inline(always)]
    pub unsafe fn new_Array(other: LocalBase_Array) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_ArrayBuffer(other: LocalBase_ArrayBuffer) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_DataView(other: LocalBase_DataView) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Date(other: LocalBase_Date) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Function(other: LocalBase_Function) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Map(other: LocalBase_Map) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Promise(other: LocalBase_Promise) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Proxy(other: LocalBase_Proxy) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_RegExp(other: LocalBase_RegExp) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Set(other: LocalBase_Set) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_SharedArrayBuffer(other: LocalBase_SharedArrayBuffer) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_TypedArray(other: LocalBase_TypedArray) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_WasmMemoryObject(other: LocalBase_WasmMemoryObject) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_WasmValueObject(other: LocalBase_WasmValueObject) -> Self { Self { base: other.base } }
}

impl LocalBase_Primitive {
    #[inline(always)]
    pub unsafe fn new_Name(other: LocalBase_Name) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_String_(other: LocalBase_String_) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_Private {
    #[inline(always)]
    pub unsafe fn new_Symbol(other: LocalBase_Symbol) -> Self { Self { base: other.base } }
}

impl LocalBase_Resolver {
    #[inline(always)]
    pub unsafe fn new_Object(other: LocalBase_Object) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_Promise {
    #[inline(always)]
    pub unsafe fn new_Object(other: LocalBase_Object) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_Proxy {
    #[inline(always)]
    pub unsafe fn new_Object(other: LocalBase_Object) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_RegExp {
    #[inline(always)]
    pub unsafe fn new_Object(other: LocalBase_Object) -> Self { Self { base: other.base } }
}

impl LocalBase_Set {
    #[inline(always)]
    pub unsafe fn new_Object(other: LocalBase_Object) -> Self { Self { base: other.base } }
}

impl LocalBase_SharedArrayBuffer {
    #[inline(always)]
    pub unsafe fn new_Object(other: LocalBase_Object) -> Self { Self { base: other.base } }
}

impl LocalBase_Signature {
    #[inline(always)]
    pub unsafe fn new_FunctionTemplate(other: LocalBase_FunctionTemplate) -> Self { Self { base: other.base } }
}

impl LocalBase_String_ {
    #[inline(always)]
    pub unsafe fn new_Data(other: LocalBase_Data) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Name(other: LocalBase_Name) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_StringObject {
    #[inline(always)]
    pub unsafe fn new_Object(other: LocalBase_Object) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_Symbol {
    #[inline(always)]
    pub unsafe fn new_Name(other: LocalBase_Name) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_SymbolObject {
    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_TypedArray {
    #[inline(always)]
    pub unsafe fn new_Object(other: LocalBase_Object) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_Uint32 {
    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_Value {
    #[inline(always)]
    pub unsafe fn new_Array(other: LocalBase_Array) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_BigInt(other: LocalBase_BigInt) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Boolean(other: LocalBase_Boolean) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Data(other: LocalBase_Data) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_External(other: LocalBase_External) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Function(other: LocalBase_Function) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Integer(other: LocalBase_Integer) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Name(other: LocalBase_Name) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Number(other: LocalBase_Number) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Object(other: LocalBase_Object) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Primitive(other: LocalBase_Primitive) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Private(other: LocalBase_Private) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Resolver(other: LocalBase_Resolver) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Promise(other: LocalBase_Promise) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_RegExp(other: LocalBase_RegExp) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_String_(other: LocalBase_String_) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Symbol(other: LocalBase_Symbol) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_WasmModuleObject(other: LocalBase_WasmModuleObject) -> Self { Self { base: other.base } }
}

impl LocalBase_WasmMemoryMapDescriptor {
    #[inline(always)]
    pub unsafe fn new_Object(other: LocalBase_Object) -> Self { Self { base: other.base } }
}

impl LocalBase_WasmMemoryObject {
    #[inline(always)]
    pub unsafe fn new_Object(other: LocalBase_Object) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_AccessorPair {
    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_WasmScript {
    #[inline(always)]
    pub unsafe fn new_Script(other: v8_LocalBase_Script_04b9a) -> Self { Self { base: other.base } }
}

impl LocalBase_WasmValueObject {
    #[inline(always)]
    pub unsafe fn new_Object(other: LocalBase_Object) -> Self { Self { base: other.base } }
}

impl LocalBase_ArrayBuffer {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, value: usize) -> Self {
        Self::new_usize_ptr(HandleScope::CreateHandle(isolate, value))
    }
}

impl LocalBase_Context {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, value: usize) -> Self {
        Self::new_usize_ptr(HandleScope::CreateHandle(isolate, value))
    }
}

impl LocalBase_Data {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, value: usize) -> Self {
        Self::new_usize_ptr(HandleScope::CreateHandle(isolate, value))
    }
}

impl LocalBase_FixedArray {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, value: usize) -> Self {
        Self::new_usize_ptr(HandleScope::CreateHandle(isolate, value))
    }
}

impl LocalBase_Function {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, value: usize) -> Self {
        Self::new_usize_ptr(HandleScope::CreateHandle(isolate, value))
    }
}

impl LocalBase_FunctionTemplate {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, value: usize) -> Self {
        Self::new_usize_ptr(HandleScope::CreateHandle(isolate, value))
    }
}

impl LocalBase_Module {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, value: usize) -> Self {
        Self::new_usize_ptr(HandleScope::CreateHandle(isolate, value))
    }
}

impl LocalBase_Object {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, value: usize) -> Self {
        Self::new_usize_ptr(HandleScope::CreateHandle(isolate, value))
    }
}

impl LocalBase_ObjectTemplate {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, value: usize) -> Self {
        Self::new_usize_ptr(HandleScope::CreateHandle(isolate, value))
    }
}

impl LocalBase_PrimitiveArray {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, value: usize) -> Self {
        Self::new_usize_ptr(HandleScope::CreateHandle(isolate, value))
    }
}

impl LocalBase_Private {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, value: usize) -> Self {
        Self::new_usize_ptr(HandleScope::CreateHandle(isolate, value))
    }
}

impl LocalBase_Resolver {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, value: usize) -> Self {
        Self::new_usize_ptr(HandleScope::CreateHandle(isolate, value))
    }
}

impl LocalBase_Promise {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, value: usize) -> Self {
        Self::new_usize_ptr(HandleScope::CreateHandle(isolate, value))
    }
}

impl LocalBase_RegExp {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, value: usize) -> Self {
        Self::new_usize_ptr(HandleScope::CreateHandle(isolate, value))
    }
}

impl v8_LocalBase_Script_650b6 {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, value: usize) -> Self {
        Self::new_usize_ptr(HandleScope::CreateHandle(isolate, value))
    }
}

impl LocalBase_String_ {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, value: usize) -> Self {
        Self::new_usize_ptr(HandleScope::CreateHandle(isolate, value))
    }
}

impl LocalBase_Value {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, value: usize) -> Self {
        Self::new_usize_ptr(HandleScope::CreateHandle(isolate, value))
    }
}

impl LocalBase_WasmMemoryObject {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, value: usize) -> Self {
        Self::new_usize_ptr(HandleScope::CreateHandle(isolate, value))
    }
}

impl LocalBase_EphemeronTable {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, value: usize) -> Self {
        Self::new_usize_ptr(HandleScope::CreateHandle(isolate, value))
    }
}

impl v8_LocalBase_Script_04b9a {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, value: usize) -> Self {
        Self::new_usize_ptr(HandleScope::CreateHandle(isolate, value))
    }
}

impl LocalBase_ScriptSource {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, value: usize) -> Self {
        Self::new_usize_ptr(HandleScope::CreateHandle(isolate, value))
    }
}

impl LocalBase_ArrayBuffer {
    #[inline(always)]
    pub unsafe fn New_ArrayBuffer_ptr(isolate: *mut Isolate, that: *mut ArrayBuffer) -> Self {
        if ValueHelper::IsEmpty_ArrayBuffer(that) {
            return Self::new();
        }
        Self::New(isolate, ValueHelper::ValueAsAddress_ArrayBuffer(that))
    }
}

impl LocalBase_Context {
    #[inline(always)]
    pub unsafe fn New_Context_ptr(isolate: *mut Isolate, that: *mut Context) -> Self {
        if ValueHelper::IsEmpty_Context(that) {
            return Self::new();
        }
        Self::New(isolate, ValueHelper::ValueAsAddress_Context(that))
    }
}

impl LocalBase_Data {
    #[inline(always)]
    pub unsafe fn New_Data_ptr(isolate: *mut Isolate, that: *mut Data) -> Self {
        if ValueHelper::IsEmpty_Data(that) {
            return Self::new();
        }
        Self::New(isolate, ValueHelper::ValueAsAddress_Data(that))
    }
}

impl LocalBase_FixedArray {
    #[inline(always)]
    pub unsafe fn New_FixedArray_ptr(isolate: *mut Isolate, that: *mut FixedArray) -> Self {
        if ValueHelper::IsEmpty_FixedArray(that) {
            return Self::new();
        }
        Self::New(isolate, ValueHelper::ValueAsAddress_FixedArray(that))
    }
}

impl LocalBase_Function {
    #[inline(always)]
    pub unsafe fn New_Function_ptr(isolate: *mut Isolate, that: *mut Function) -> Self {
        if ValueHelper::IsEmpty_Function(that) {
            return Self::new();
        }
        Self::New(isolate, ValueHelper::ValueAsAddress_Function(that))
    }
}

impl LocalBase_FunctionTemplate {
    #[inline(always)]
    pub unsafe fn New_FunctionTemplate_ptr(isolate: *mut Isolate, that: *mut FunctionTemplate) -> Self {
        if ValueHelper::IsEmpty_FunctionTemplate(that) {
            return Self::new();
        }
        Self::New(isolate, ValueHelper::ValueAsAddress_FunctionTemplate(that))
    }
}

impl LocalBase_Module {
    #[inline(always)]
    pub unsafe fn New_Module_ptr(isolate: *mut Isolate, that: *mut Module) -> Self {
        if ValueHelper::IsEmpty_Module(that) {
            return Self::new();
        }
        Self::New(isolate, ValueHelper::ValueAsAddress_Module(that))
    }
}

impl LocalBase_Object {
    #[inline(always)]
    pub unsafe fn New_Object_ptr(isolate: *mut Isolate, that: *mut Object) -> Self {
        if ValueHelper::IsEmpty_Object(that) {
            return Self::new();
        }
        Self::New(isolate, ValueHelper::ValueAsAddress_Object(that))
    }
}

impl LocalBase_ObjectTemplate {
    #[inline(always)]
    pub unsafe fn New_ObjectTemplate_ptr(isolate: *mut Isolate, that: *mut ObjectTemplate) -> Self {
        if ValueHelper::IsEmpty_ObjectTemplate(that) {
            return Self::new();
        }
        Self::New(isolate, ValueHelper::ValueAsAddress_ObjectTemplate(that))
    }
}

impl LocalBase_PrimitiveArray {
    #[inline(always)]
    pub unsafe fn New_PrimitiveArray_ptr(isolate: *mut Isolate, that: *mut PrimitiveArray) -> Self {
        if ValueHelper::IsEmpty_PrimitiveArray(that) {
            return Self::new();
        }
        Self::New(isolate, ValueHelper::ValueAsAddress_PrimitiveArray(that))
    }
}

impl LocalBase_Private {
    #[inline(always)]
    pub unsafe fn New_Private_ptr(isolate: *mut Isolate, that: *mut Private) -> Self {
        if ValueHelper::IsEmpty_Private(that) {
            return Self::new();
        }
        Self::New(isolate, ValueHelper::ValueAsAddress_Private(that))
    }
}

impl LocalBase_Resolver {
    #[inline(always)]
    pub unsafe fn New_Resolver_ptr(isolate: *mut Isolate, that: *mut Promise_Resolver) -> Self {
        if ValueHelper::IsEmpty_Resolver(that) {
            return Self::new();
        }
        Self::New(isolate, ValueHelper::ValueAsAddress_Resolver(that))
    }
}

impl LocalBase_Promise {
    #[inline(always)]
    pub unsafe fn New_Promise_ptr(isolate: *mut Isolate, that: *mut Promise) -> Self {
        if ValueHelper::IsEmpty_Promise(that) {
            return Self::new();
        }
        Self::New(isolate, ValueHelper::ValueAsAddress_Promise(that))
    }
}

impl LocalBase_RegExp {
    #[inline(always)]
    pub unsafe fn New_RegExp_ptr(isolate: *mut Isolate, that: *mut RegExp) -> Self {
        if ValueHelper::IsEmpty_RegExp(that) {
            return Self::new();
        }
        Self::New(isolate, ValueHelper::ValueAsAddress_RegExp(that))
    }
}

impl v8_LocalBase_Script_650b6 {
    #[inline(always)]
    pub unsafe fn New_Script_ptr(isolate: *mut Isolate, that: *mut Script) -> Self {
        if ValueHelper::internal_IsEmpty_Script_Script_ptr_1801_ef36f(that) {
            return Self::new();
        }
        Self::New(isolate, ValueHelper::internal_ValueAsAddress_Script_Script_ptr_1842_58a85(that))
    }
}

impl LocalBase_String_ {
    #[inline(always)]
    pub unsafe fn New_String__ptr(isolate: *mut Isolate, that: *mut String_) -> Self {
        if ValueHelper::IsEmpty_String_(that) {
            return Self::new();
        }
        Self::New(isolate, ValueHelper::ValueAsAddress_String_(that))
    }
}

impl LocalBase_Value {
    #[inline(always)]
    pub unsafe fn New_Value_ptr(isolate: *mut Isolate, that: *mut Value) -> Self {
        if ValueHelper::IsEmpty_Value(that) {
            return Self::new();
        }
        Self::New(isolate, ValueHelper::ValueAsAddress_Value(that))
    }
}

impl LocalBase_WasmMemoryObject {
    #[inline(always)]
    pub unsafe fn New_WasmMemoryObject_ptr(isolate: *mut Isolate, that: *mut WasmMemoryObject) -> Self {
        if ValueHelper::IsEmpty_WasmMemoryObject(that) {
            return Self::new();
        }
        Self::New(isolate, ValueHelper::ValueAsAddress_WasmMemoryObject(that))
    }
}

impl LocalBase_EphemeronTable {
    #[inline(always)]
    pub unsafe fn New_EphemeronTable_ptr(isolate: *mut Isolate, that: *mut EphemeronTable) -> Self {
        if ValueHelper::IsEmpty_EphemeronTable(that) {
            return Self::new();
        }
        Self::New(isolate, ValueHelper::ValueAsAddress_EphemeronTable(that))
    }
}

impl v8_LocalBase_Script_04b9a {
    #[inline(always)]
    pub unsafe fn New_Script_ptr(isolate: *mut Isolate, that: *mut crate::src::debug::debug_interface::Script) -> Self {
        if ValueHelper::internal_IsEmpty_Script_Script_ptr_1801_824f9(that) {
            return Self::new();
        }
        Self::New(isolate, ValueHelper::internal_ValueAsAddress_Script_Script_ptr_1842_49151(that))
    }
}

impl LocalBase_ScriptSource {
    #[inline(always)]
    pub unsafe fn New_ScriptSource_ptr(isolate: *mut Isolate, that: *mut ScriptSource) -> Self {
        if ValueHelper::IsEmpty_ScriptSource(that) {
            return Self::new();
        }
        Self::New(isolate, ValueHelper::ValueAsAddress_ScriptSource(that))
    }
}

impl LocalBase_Array {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_ArrayBuffer {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_ArrayBufferBase {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new(slot) }
}

impl LocalBase_BigInt64Array {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_BigInt {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_BigUint64Array {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_Boolean {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new(slot) }
}

impl LocalBase_CompileHintsCollector {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new(slot) }
}

impl LocalBase_Context {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_CppHeapExternal {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new(slot) }
}

impl LocalBase_Data {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_DataView {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new(slot) }
}

impl LocalBase_DictionaryTemplate {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new(slot) }
}

impl LocalBase_External {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new(slot) }
}

impl LocalBase_FixedArray {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_Float16Array {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_Float32Array {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_Float64Array {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_Function {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_FunctionTemplate {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_Int16Array {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_Int32 {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_Int32Array {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_Int8Array {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_Integer {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_Map {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_Message {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_Module {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_Name {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_Number {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_Numeric {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_Object {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_ObjectTemplate {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_Primitive {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_PrimitiveArray {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_Resolver {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_Promise {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_Proxy {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_RegExp {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl v8_LocalBase_Script_650b6 {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_Set {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_SharedArrayBuffer {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_StackFrame {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new(slot) }
}

impl LocalBase_StackTrace {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_String_ {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_Symbol {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_Uint16Array {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_Uint32 {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_Uint32Array {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_Uint8Array {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_Uint8ClampedArray {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_UnboundModuleScript {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new(slot) }
}

impl LocalBase_UnboundScript {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_Value {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_WasmMemoryObject {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_EphemeronTable {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_GeneratorObject {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new(slot) }
}

impl v8_LocalBase_Script_04b9a {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
}

impl LocalBase_ScriptSource {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }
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
pub struct Local_Array {
    pub base: LocalBase_Array,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_ArrayBuffer {
    pub base: LocalBase_ArrayBuffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_ArrayBufferBase {
    pub base: LocalBase_ArrayBufferBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_ArrayBufferView {
    pub base: LocalBase_ArrayBufferView,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_BigInt64Array {
    pub base: LocalBase_BigInt64Array,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_BigInt {
    pub base: LocalBase_BigInt,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_BigIntObject {
    pub base: LocalBase_BigIntObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_BigUint64Array {
    pub base: LocalBase_BigUint64Array,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_Boolean {
    pub base: LocalBase_Boolean,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_BooleanObject {
    pub base: LocalBase_BooleanObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_CompileHintsCollector {
    pub base: LocalBase_CompileHintsCollector,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_Context {
    pub base: LocalBase_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_CppHeapExternal {
    pub base: LocalBase_CppHeapExternal,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_Data {
    pub base: LocalBase_Data,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_DataView {
    pub base: LocalBase_DataView,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_Date {
    pub base: LocalBase_Date,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_DictionaryTemplate {
    pub base: LocalBase_DictionaryTemplate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_External {
    pub base: LocalBase_External,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_FixedArray {
    pub base: LocalBase_FixedArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_Float16Array {
    pub base: LocalBase_Float16Array,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_Float32Array {
    pub base: LocalBase_Float32Array,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_Float64Array {
    pub base: LocalBase_Float64Array,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_Function {
    pub base: LocalBase_Function,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_FunctionTemplate {
    pub base: LocalBase_FunctionTemplate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_Int16Array {
    pub base: LocalBase_Int16Array,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_Int32 {
    pub base: LocalBase_Int32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_Int32Array {
    pub base: LocalBase_Int32Array,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_Int8Array {
    pub base: LocalBase_Int8Array,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_Integer {
    pub base: LocalBase_Integer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_Map {
    pub base: LocalBase_Map,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_Message {
    pub base: LocalBase_Message,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_Module {
    pub base: LocalBase_Module,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_ModuleRequest {
    pub base: LocalBase_ModuleRequest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_Name {
    pub base: LocalBase_Name,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_Number {
    pub base: LocalBase_Number,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_NumberObject {
    pub base: LocalBase_NumberObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_Numeric {
    pub base: LocalBase_Numeric,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_Object {
    pub base: LocalBase_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_ObjectTemplate {
    pub base: LocalBase_ObjectTemplate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_Primitive {
    pub base: LocalBase_Primitive,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_PrimitiveArray {
    pub base: LocalBase_PrimitiveArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_Private {
    pub base: LocalBase_Private,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_Resolver {
    pub base: LocalBase_Resolver,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_Promise {
    pub base: LocalBase_Promise,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_Proxy {
    pub base: LocalBase_Proxy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_RegExp {
    pub base: LocalBase_RegExp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_Local_Script_c65f6 {
    pub base: v8_LocalBase_Script_650b6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_Set {
    pub base: LocalBase_Set,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_SharedArrayBuffer {
    pub base: LocalBase_SharedArrayBuffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_Signature {
    pub base: LocalBase_Signature,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_StackFrame {
    pub base: LocalBase_StackFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_StackTrace {
    pub base: LocalBase_StackTrace,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_String_ {
    pub base: LocalBase_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_StringObject {
    pub base: LocalBase_StringObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_Symbol {
    pub base: LocalBase_Symbol,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_SymbolObject {
    pub base: LocalBase_SymbolObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_TypedArray {
    pub base: LocalBase_TypedArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_Uint16Array {
    pub base: LocalBase_Uint16Array,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_Uint32 {
    pub base: LocalBase_Uint32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_Uint32Array {
    pub base: LocalBase_Uint32Array,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_Uint8Array {
    pub base: LocalBase_Uint8Array,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_Uint8ClampedArray {
    pub base: LocalBase_Uint8ClampedArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_UnboundModuleScript {
    pub base: LocalBase_UnboundModuleScript,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_UnboundScript {
    pub base: LocalBase_UnboundScript,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_Value {
    pub base: LocalBase_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_WasmMemoryMapDescriptor {
    pub base: LocalBase_WasmMemoryMapDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_WasmMemoryObject {
    pub base: LocalBase_WasmMemoryObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_WasmModuleObject {
    pub base: LocalBase_WasmModuleObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_AccessorPair {
    pub base: LocalBase_AccessorPair,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_EphemeronTable {
    pub base: LocalBase_EphemeronTable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_GeneratorObject {
    pub base: LocalBase_GeneratorObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_Local_Script_dacc5 {
    pub base: v8_LocalBase_Script_04b9a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_ScriptSource {
    pub base: LocalBase_ScriptSource,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_WasmScript {
    pub base: LocalBase_WasmScript,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local_WasmValueObject {
    pub base: LocalBase_WasmValueObject,
}

impl Local_Array {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_Array::new() } }
}

impl Local_ArrayBuffer {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_ArrayBuffer::new() } }
}

impl Local_BigInt64Array {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_BigInt64Array::new() } }
}

impl Local_BigInt {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_BigInt::new() } }
}

impl Local_BigUint64Array {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_BigUint64Array::new() } }
}

impl Local_Context {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_Context::new() } }
}

impl Local_Data {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_Data::new() } }
}

impl Local_Float16Array {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_Float16Array::new() } }
}

impl Local_Float32Array {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_Float32Array::new() } }
}

impl Local_Float64Array {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_Float64Array::new() } }
}

impl Local_Function {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_Function::new() } }
}

impl Local_FunctionTemplate {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_FunctionTemplate::new() } }
}

impl Local_Int16Array {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_Int16Array::new() } }
}

impl Local_Int32 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_Int32::new() } }
}

impl Local_Int32Array {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_Int32Array::new() } }
}

impl Local_Int8Array {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_Int8Array::new() } }
}

impl Local_Integer {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_Integer::new() } }
}

impl Local_Map {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_Map::new() } }
}

impl Local_Message {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_Message::new() } }
}

impl Local_Module {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_Module::new() } }
}

impl Local_Number {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_Number::new() } }
}

impl Local_Numeric {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_Numeric::new() } }
}

impl Local_Object {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_Object::new() } }
}

impl Local_ObjectTemplate {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_ObjectTemplate::new() } }
}

impl Local_Primitive {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_Primitive::new() } }
}

impl Local_Private {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_Private::new() } }
}

impl Local_Resolver {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_Resolver::new() } }
}

impl Local_Promise {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_Promise::new() } }
}

impl Local_Proxy {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_Proxy::new() } }
}

impl Local_RegExp {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_RegExp::new() } }
}

impl v8_Local_Script_c65f6 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: v8_LocalBase_Script_650b6::new() } }
}

impl Local_Set {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_Set::new() } }
}

impl Local_SharedArrayBuffer {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_SharedArrayBuffer::new() } }
}

impl Local_Signature {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_Signature::new() } }
}

impl Local_StackTrace {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_StackTrace::new() } }
}

impl Local_String_ {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_String_::new() } }
}

impl Local_Uint16Array {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_Uint16Array::new() } }
}

impl Local_Uint32 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_Uint32::new() } }
}

impl Local_Uint32Array {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_Uint32Array::new() } }
}

impl Local_Uint8Array {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_Uint8Array::new() } }
}

impl Local_Uint8ClampedArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_Uint8ClampedArray::new() } }
}

impl Local_UnboundScript {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_UnboundScript::new() } }
}

impl Local_Value {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_Value::new() } }
}

impl Local_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_WasmModuleObject::new() } }
}

impl v8_Local_Script_dacc5 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: v8_LocalBase_Script_04b9a::new() } }
}

impl Local_ArrayBufferBase {
    // *
    // Constructor for handling automatic up casting.
    // Ex. Local<Object> can be passed when Local<Value> is expected but not
    // the other way round.
    #[inline(always)]
    pub unsafe fn new_ArrayBuffer(that: Local_ArrayBuffer) -> Self {
        Self { base: LocalBase_ArrayBufferBase::new_ArrayBuffer(that.base) }
    }
}

impl Local_Data {
    #[inline(always)]
    pub unsafe fn new_Array(that: Local_Array) -> Self { Self { base: LocalBase_Data::new_Array(that.base) } }

    #[inline(always)]
    pub unsafe fn new_Context(that: Local_Context) -> Self { Self { base: LocalBase_Data::new_Context(that.base) } }

    #[inline(always)]
    pub unsafe fn new_CppHeapExternal(that: Local_CppHeapExternal) -> Self {
        Self { base: LocalBase_Data::new_CppHeapExternal(that.base) }
    }

    #[inline(always)]
    pub unsafe fn new_External(that: Local_External) -> Self { Self { base: LocalBase_Data::new_External(that.base) } }

    #[inline(always)]
    pub unsafe fn new_FixedArray(that: Local_FixedArray) -> Self {
        Self { base: LocalBase_Data::new_FixedArray(that.base) }
    }

    #[inline(always)]
    pub unsafe fn new_FunctionTemplate(that: Local_FunctionTemplate) -> Self {
        Self { base: LocalBase_Data::new_FunctionTemplate(that.base) }
    }

    #[inline(always)]
    pub unsafe fn new_Integer(that: Local_Integer) -> Self { Self { base: LocalBase_Data::new_Integer(that.base) } }

    #[inline(always)]
    pub unsafe fn new_Number(that: Local_Number) -> Self { Self { base: LocalBase_Data::new_Number(that.base) } }

    #[inline(always)]
    pub unsafe fn new_Object(that: Local_Object) -> Self { Self { base: LocalBase_Data::new_Object(that.base) } }

    #[inline(always)]
    pub unsafe fn new_ObjectTemplate(that: Local_ObjectTemplate) -> Self {
        Self { base: LocalBase_Data::new_ObjectTemplate(that.base) }
    }

    #[inline(always)]
    pub unsafe fn new_Primitive(that: Local_Primitive) -> Self {
        Self { base: LocalBase_Data::new_Primitive(that.base) }
    }

    #[inline(always)]
    pub unsafe fn new_PrimitiveArray(that: Local_PrimitiveArray) -> Self {
        Self { base: LocalBase_Data::new_PrimitiveArray(that.base) }
    }

    #[inline(always)]
    pub unsafe fn new_Resolver(that: Local_Resolver) -> Self { Self { base: LocalBase_Data::new_Resolver(that.base) } }

    #[inline(always)]
    pub unsafe fn new_String_(that: Local_String_) -> Self { Self { base: LocalBase_Data::new_String_(that.base) } }

    #[inline(always)]
    pub unsafe fn new_Uint8Array(that: Local_Uint8Array) -> Self {
        Self { base: LocalBase_Data::new_Uint8Array(that.base) }
    }

    #[inline(always)]
    pub unsafe fn new_Value(that: Local_Value) -> Self { Self { base: LocalBase_Data::new_Value(that.base) } }
}

impl Local_Name {
    #[inline(always)]
    pub unsafe fn new_String_(that: Local_String_) -> Self { Self { base: LocalBase_Name::new_String_(that.base) } }

    #[inline(always)]
    pub unsafe fn new_Symbol(that: Local_Symbol) -> Self { Self { base: LocalBase_Name::new_Symbol(that.base) } }
}

impl Local_Object {
    #[inline(always)]
    pub unsafe fn new_Array(that: Local_Array) -> Self { Self { base: LocalBase_Object::new_Array(that.base) } }

    #[inline(always)]
    pub unsafe fn new_ArrayBuffer(that: Local_ArrayBuffer) -> Self {
        Self { base: LocalBase_Object::new_ArrayBuffer(that.base) }
    }

    #[inline(always)]
    pub unsafe fn new_DataView(that: Local_DataView) -> Self {
        Self { base: LocalBase_Object::new_DataView(that.base) }
    }

    #[inline(always)]
    pub unsafe fn new_Date(that: Local_Date) -> Self { Self { base: LocalBase_Object::new_Date(that.base) } }

    #[inline(always)]
    pub unsafe fn new_Function(that: Local_Function) -> Self {
        Self { base: LocalBase_Object::new_Function(that.base) }
    }

    #[inline(always)]
    pub unsafe fn new_Map(that: Local_Map) -> Self { Self { base: LocalBase_Object::new_Map(that.base) } }

    #[inline(always)]
    pub unsafe fn new_Promise(that: Local_Promise) -> Self { Self { base: LocalBase_Object::new_Promise(that.base) } }

    #[inline(always)]
    pub unsafe fn new_Proxy(that: Local_Proxy) -> Self { Self { base: LocalBase_Object::new_Proxy(that.base) } }

    #[inline(always)]
    pub unsafe fn new_RegExp(that: Local_RegExp) -> Self { Self { base: LocalBase_Object::new_RegExp(that.base) } }

    #[inline(always)]
    pub unsafe fn new_Set(that: Local_Set) -> Self { Self { base: LocalBase_Object::new_Set(that.base) } }

    #[inline(always)]
    pub unsafe fn new_SharedArrayBuffer(that: Local_SharedArrayBuffer) -> Self {
        Self { base: LocalBase_Object::new_SharedArrayBuffer(that.base) }
    }

    #[inline(always)]
    pub unsafe fn new_TypedArray(that: Local_TypedArray) -> Self {
        Self { base: LocalBase_Object::new_TypedArray(that.base) }
    }

    #[inline(always)]
    pub unsafe fn new_WasmMemoryObject(that: Local_WasmMemoryObject) -> Self {
        Self { base: LocalBase_Object::new_WasmMemoryObject(that.base) }
    }

    #[inline(always)]
    pub unsafe fn new_WasmValueObject(that: Local_WasmValueObject) -> Self {
        Self { base: LocalBase_Object::new_WasmValueObject(that.base) }
    }
}

impl Local_Primitive {
    #[inline(always)]
    pub unsafe fn new_Name(that: Local_Name) -> Self { Self { base: LocalBase_Primitive::new_Name(that.base) } }

    #[inline(always)]
    pub unsafe fn new_String_(that: Local_String_) -> Self {
        Self { base: LocalBase_Primitive::new_String_(that.base) }
    }
}

impl Local_Value {
    #[inline(always)]
    pub unsafe fn new_Array(that: Local_Array) -> Self { Self { base: LocalBase_Value::new_Array(that.base) } }

    #[inline(always)]
    pub unsafe fn new_BigInt(that: Local_BigInt) -> Self { Self { base: LocalBase_Value::new_BigInt(that.base) } }

    #[inline(always)]
    pub unsafe fn new_Boolean(that: Local_Boolean) -> Self { Self { base: LocalBase_Value::new_Boolean(that.base) } }

    #[inline(always)]
    pub unsafe fn new_External(that: Local_External) -> Self { Self { base: LocalBase_Value::new_External(that.base) } }

    #[inline(always)]
    pub unsafe fn new_Function(that: Local_Function) -> Self { Self { base: LocalBase_Value::new_Function(that.base) } }

    #[inline(always)]
    pub unsafe fn new_Integer(that: Local_Integer) -> Self { Self { base: LocalBase_Value::new_Integer(that.base) } }

    #[inline(always)]
    pub unsafe fn new_Name(that: Local_Name) -> Self { Self { base: LocalBase_Value::new_Name(that.base) } }

    #[inline(always)]
    pub unsafe fn new_Number(that: Local_Number) -> Self { Self { base: LocalBase_Value::new_Number(that.base) } }

    #[inline(always)]
    pub unsafe fn new_Object(that: Local_Object) -> Self { Self { base: LocalBase_Value::new_Object(that.base) } }

    #[inline(always)]
    pub unsafe fn new_Primitive(that: Local_Primitive) -> Self {
        Self { base: LocalBase_Value::new_Primitive(that.base) }
    }

    #[inline(always)]
    pub unsafe fn new_Resolver(that: Local_Resolver) -> Self { Self { base: LocalBase_Value::new_Resolver(that.base) } }

    #[inline(always)]
    pub unsafe fn new_Promise(that: Local_Promise) -> Self { Self { base: LocalBase_Value::new_Promise(that.base) } }

    #[inline(always)]
    pub unsafe fn new_RegExp(that: Local_RegExp) -> Self { Self { base: LocalBase_Value::new_RegExp(that.base) } }

    #[inline(always)]
    pub unsafe fn new_String_(that: Local_String_) -> Self { Self { base: LocalBase_Value::new_String_(that.base) } }

    #[inline(always)]
    pub unsafe fn new_Symbol(that: Local_Symbol) -> Self { Self { base: LocalBase_Value::new_Symbol(that.base) } }

    #[inline(always)]
    pub unsafe fn new_WasmModuleObject(that: Local_WasmModuleObject) -> Self {
        Self { base: LocalBase_Value::new_WasmModuleObject(that.base) }
    }
}

impl Local_Array {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Array {
        IndirectHandleBase::value_Array_0(&raw const (*this).base.base)
    }
}

impl Local_ArrayBuffer {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut ArrayBuffer {
        IndirectHandleBase::value_ArrayBuffer_0(&raw const (*this).base.base)
    }
}

impl Local_ArrayBufferBase {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut ArrayBufferBase {
        IndirectHandleBase::value_ArrayBufferBase_0(&raw const (*this).base.base)
    }
}

impl Local_ArrayBufferView {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut ArrayBufferView {
        IndirectHandleBase::value_ArrayBufferView_0(&raw const (*this).base.base)
    }
}

impl Local_BigInt {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut BigInt {
        IndirectHandleBase::value_BigInt_0(&raw const (*this).base.base)
    }
}

impl Local_BigIntObject {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut BigIntObject {
        IndirectHandleBase::value_BigIntObject_0(&raw const (*this).base.base)
    }
}

impl Local_Boolean {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Boolean {
        IndirectHandleBase::value_Boolean_0(&raw const (*this).base.base)
    }
}

impl Local_BooleanObject {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut BooleanObject {
        IndirectHandleBase::value_BooleanObject_0(&raw const (*this).base.base)
    }
}

impl Local_Context {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Context {
        IndirectHandleBase::value_Context_0(&raw const (*this).base.base)
    }
}

impl Local_CppHeapExternal {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut CppHeapExternal {
        IndirectHandleBase::value_CppHeapExternal_0(&raw const (*this).base.base)
    }
}

impl Local_Data {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Data {
        IndirectHandleBase::value_Data_0(&raw const (*this).base.base)
    }
}

impl Local_DataView {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut DataView {
        IndirectHandleBase::value_DataView_0(&raw const (*this).base.base)
    }
}

impl Local_Date {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Date {
        IndirectHandleBase::value_Date_0(&raw const (*this).base.base)
    }
}

impl Local_External {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut External {
        IndirectHandleBase::value_External_0(&raw const (*this).base.base)
    }
}

impl Local_FixedArray {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut FixedArray {
        IndirectHandleBase::value_FixedArray_0(&raw const (*this).base.base)
    }
}

impl Local_Function {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Function {
        IndirectHandleBase::value_Function_0(&raw const (*this).base.base)
    }
}

impl Local_FunctionTemplate {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut FunctionTemplate {
        IndirectHandleBase::value_FunctionTemplate_0(&raw const (*this).base.base)
    }
}

impl Local_Int32 {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Int32 {
        IndirectHandleBase::value_Int32_0(&raw const (*this).base.base)
    }
}

impl Local_Integer {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Integer {
        IndirectHandleBase::value_Integer_0(&raw const (*this).base.base)
    }
}

impl Local_Map {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Map {
        IndirectHandleBase::value_Map_0(&raw const (*this).base.base)
    }
}

impl Local_Message {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Message {
        IndirectHandleBase::value_Message_0(&raw const (*this).base.base)
    }
}

impl Local_Module {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Module {
        IndirectHandleBase::value_Module_0(&raw const (*this).base.base)
    }
}

impl Local_ModuleRequest {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut ModuleRequest {
        IndirectHandleBase::value_ModuleRequest_0(&raw const (*this).base.base)
    }
}

impl Local_Name {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Name {
        IndirectHandleBase::value_Name_0(&raw const (*this).base.base)
    }
}

impl Local_Number {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Number {
        IndirectHandleBase::value_Number_0(&raw const (*this).base.base)
    }
}

impl Local_NumberObject {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut NumberObject {
        IndirectHandleBase::value_NumberObject_0(&raw const (*this).base.base)
    }
}

impl Local_Object {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Object {
        IndirectHandleBase::value_Object_0(&raw const (*this).base.base)
    }
}

impl Local_ObjectTemplate {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut ObjectTemplate {
        IndirectHandleBase::value_ObjectTemplate_0(&raw const (*this).base.base)
    }
}

impl Local_Primitive {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Primitive {
        IndirectHandleBase::value_Primitive_0(&raw const (*this).base.base)
    }
}

impl Local_PrimitiveArray {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut PrimitiveArray {
        IndirectHandleBase::value_PrimitiveArray_0(&raw const (*this).base.base)
    }
}

impl Local_Private {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Private {
        IndirectHandleBase::value_Private_0(&raw const (*this).base.base)
    }
}

impl Local_Resolver {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Promise_Resolver {
        IndirectHandleBase::value_Resolver_0(&raw const (*this).base.base)
    }
}

impl Local_Promise {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Promise {
        IndirectHandleBase::value_Promise_0(&raw const (*this).base.base)
    }
}

impl Local_Proxy {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Proxy {
        IndirectHandleBase::value_Proxy_0(&raw const (*this).base.base)
    }
}

impl Local_RegExp {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut RegExp {
        IndirectHandleBase::value_RegExp_0(&raw const (*this).base.base)
    }
}

impl v8_Local_Script_c65f6 {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Script {
        IndirectHandleBase::api_internal_value_Script_0_const_89_101e2(&raw const (*this).base.base)
    }
}

impl Local_Set {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Set {
        IndirectHandleBase::value_Set_0(&raw const (*this).base.base)
    }
}

impl Local_SharedArrayBuffer {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut SharedArrayBuffer {
        IndirectHandleBase::value_SharedArrayBuffer_0(&raw const (*this).base.base)
    }
}

impl Local_Signature {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Signature {
        IndirectHandleBase::value_Signature_0(&raw const (*this).base.base)
    }
}

impl Local_StackFrame {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut StackFrame {
        IndirectHandleBase::value_StackFrame_0(&raw const (*this).base.base)
    }
}

impl Local_StackTrace {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut StackTrace {
        IndirectHandleBase::value_StackTrace_0(&raw const (*this).base.base)
    }
}

impl Local_String_ {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut String_ {
        IndirectHandleBase::value_String__0(&raw const (*this).base.base)
    }
}

impl Local_StringObject {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut StringObject {
        IndirectHandleBase::value_StringObject_0(&raw const (*this).base.base)
    }
}

impl Local_Symbol {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Symbol {
        IndirectHandleBase::value_Symbol_0(&raw const (*this).base.base)
    }
}

impl Local_SymbolObject {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut SymbolObject {
        IndirectHandleBase::value_SymbolObject_0(&raw const (*this).base.base)
    }
}

impl Local_TypedArray {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut TypedArray {
        IndirectHandleBase::value_TypedArray_0(&raw const (*this).base.base)
    }
}

impl Local_Uint32 {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Uint32 {
        IndirectHandleBase::value_Uint32_0(&raw const (*this).base.base)
    }
}

impl Local_Uint8Array {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Uint8Array {
        IndirectHandleBase::value_Uint8Array_0(&raw const (*this).base.base)
    }
}

impl Local_UnboundModuleScript {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut UnboundModuleScript {
        IndirectHandleBase::value_UnboundModuleScript_0(&raw const (*this).base.base)
    }
}

impl Local_UnboundScript {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut UnboundScript {
        IndirectHandleBase::value_UnboundScript_0(&raw const (*this).base.base)
    }
}

impl Local_Value {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Value {
        IndirectHandleBase::value_Value_0(&raw const (*this).base.base)
    }
}

impl Local_WasmMemoryObject {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut WasmMemoryObject {
        IndirectHandleBase::value_WasmMemoryObject_0(&raw const (*this).base.base)
    }
}

impl Local_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut WasmModuleObject {
        IndirectHandleBase::value_WasmModuleObject_0(&raw const (*this).base.base)
    }
}

impl Local_AccessorPair {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut AccessorPair {
        IndirectHandleBase::value_AccessorPair_0(&raw const (*this).base.base)
    }
}

impl Local_EphemeronTable {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut EphemeronTable {
        IndirectHandleBase::value_EphemeronTable_0(&raw const (*this).base.base)
    }
}

impl Local_GeneratorObject {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut GeneratorObject {
        IndirectHandleBase::value_GeneratorObject_0(&raw const (*this).base.base)
    }
}

impl v8_Local_Script_dacc5 {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut crate::src::debug::debug_interface::Script {
        IndirectHandleBase::api_internal_value_Script_0_const_89_f0a64(&raw const (*this).base.base)
    }
}

impl Local_ScriptSource {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut ScriptSource {
        IndirectHandleBase::value_ScriptSource_0(&raw const (*this).base.base)
    }
}

impl Local_WasmScript {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut WasmScript {
        IndirectHandleBase::value_WasmScript_0(&raw const (*this).base.base)
    }
}

impl Local_WasmValueObject {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut WasmValueObject {
        IndirectHandleBase::value_WasmValueObject_0(&raw const (*this).base.base)
    }
}

impl Local_Array {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut Array { Self::op_arrow(this) }
}

impl Local_ArrayBuffer {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut ArrayBuffer { Self::op_arrow(this) }
}

impl Local_ArrayBufferBase {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut ArrayBufferBase { Self::op_arrow(this) }
}

impl Local_BigInt {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut BigInt { Self::op_arrow(this) }
}

impl Local_Context {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut Context { Self::op_arrow(this) }
}

impl Local_Data {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut Data { Self::op_arrow(this) }
}

impl Local_Date {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut Date { Self::op_arrow(this) }
}

impl Local_FixedArray {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut FixedArray { Self::op_arrow(this) }
}

impl Local_Function {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut Function { Self::op_arrow(this) }
}

impl Local_FunctionTemplate {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut FunctionTemplate { Self::op_arrow(this) }
}

impl Local_Module {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut Module { Self::op_arrow(this) }
}

impl Local_Name {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut Name { Self::op_arrow(this) }
}

impl Local_Object {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut Object { Self::op_arrow(this) }
}

impl Local_ObjectTemplate {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut ObjectTemplate { Self::op_arrow(this) }
}

impl Local_Primitive {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut Primitive { Self::op_arrow(this) }
}

impl Local_PrimitiveArray {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut PrimitiveArray { Self::op_arrow(this) }
}

impl Local_Private {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut Private { Self::op_arrow(this) }
}

impl Local_Resolver {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut Promise_Resolver { Self::op_arrow(this) }
}

impl Local_Promise {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut Promise { Self::op_arrow(this) }
}

impl Local_RegExp {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut RegExp { Self::op_arrow(this) }
}

impl v8_Local_Script_c65f6 {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut Script { Self::op_arrow(this) }
}

impl Local_SharedArrayBuffer {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut SharedArrayBuffer { Self::op_arrow(this) }
}

impl Local_Signature {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut Signature { Self::op_arrow(this) }
}

impl Local_String_ {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut String_ { Self::op_arrow(this) }
}

impl Local_Symbol {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut Symbol { Self::op_arrow(this) }
}

impl Local_UnboundModuleScript {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut UnboundModuleScript { Self::op_arrow(this) }
}

impl Local_UnboundScript {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut UnboundScript { Self::op_arrow(this) }
}

impl Local_Value {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut Value { Self::op_arrow(this) }
}

impl Local_WasmMemoryObject {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut WasmMemoryObject { Self::op_arrow(this) }
}

impl Local_EphemeronTable {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut EphemeronTable { Self::op_arrow(this) }
}

impl v8_Local_Script_dacc5 {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut crate::src::debug::debug_interface::Script {
        Self::op_arrow(this)
    }
}

impl Local_ScriptSource {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut ScriptSource { Self::op_arrow(this) }
}

impl Local_Array {
    #[inline(always)]
    pub unsafe fn op_eq_Array(this: *const Self, that: *const Self) -> bool {
        HandleHelper::EqualHandles_Local_Array_Local_Array(*this, that)
    }
}

impl Local_Context {
    #[inline(always)]
    pub unsafe fn op_eq_Context(this: *const Self, that: *const Self) -> bool {
        HandleHelper::EqualHandles_Local_Context_Local_Context(*this, that)
    }
}

impl Local_Promise {
    #[inline(always)]
    pub unsafe fn op_eq_Promise(this: *const Self, that: *const Self) -> bool {
        HandleHelper::EqualHandles_Local_Promise_Local_Promise(*this, that)
    }
}

impl Local_String_ {
    #[inline(always)]
    pub unsafe fn op_eq_String_(this: *const Self, that: *const Self) -> bool {
        HandleHelper::EqualHandles_Local_String__Local_String_(*this, that)
    }
}

impl Local_Value {
    #[inline(always)]
    pub unsafe fn op_eq_Value(this: *const Self, that: *const Self) -> bool {
        HandleHelper::EqualHandles_Local_Value_Local_Value(*this, that)
    }
}

impl Local_Context {
    #[inline(always)]
    pub unsafe fn op_ne_Context(this: *const Self, that: *const Self) -> bool { !Self::op_eq_Context(this, that) }
}

impl Local_String_ {
    #[inline(always)]
    pub unsafe fn op_ne_String_(this: *const Self, that: *const Self) -> bool { !Self::op_eq_String_(this, that) }
}

impl Local_Array {
    // *
    // Cast a handle to a subclass, e.g. Local<Value> to Local<Object>.
    // This is only valid if the handle actually refers to a value of the
    // target type or if the handle is empty.
    #[inline(always)]
    pub unsafe fn Cast_Object(that: Local_Object) -> Self {
        Self::new_LocalBase_Array_ref(LocalBase_Array::new_Object(that.base))
    }

    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self {
        Self::new_LocalBase_Array_ref(LocalBase_Array::new_Value(that.base))
    }
}

impl Local_ArrayBuffer {
    #[inline(always)]
    pub unsafe fn Cast_Object(that: Local_Object) -> Self {
        Self::new_LocalBase_ArrayBuffer_ref(LocalBase_ArrayBuffer::new_Object(that.base))
    }

    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self {
        Self::new_LocalBase_ArrayBuffer_ref(LocalBase_ArrayBuffer::new_Value(that.base))
    }
}

impl Local_ArrayBufferView {
    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self { Self::new(LocalBase_ArrayBufferView::new_Value(that.base)) }
}

impl Local_BigInt {
    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self {
        Self::new_LocalBase_BigInt_ref(LocalBase_BigInt::new_Value(that.base))
    }
}

impl Local_BigIntObject {
    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self { Self::new(LocalBase_BigIntObject::new_Value(that.base)) }
}

impl Local_Boolean {
    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self { Self::new(LocalBase_Boolean::new_Value(that.base)) }
}

impl Local_BooleanObject {
    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self { Self::new(LocalBase_BooleanObject::new_Value(that.base)) }
}

impl Local_Context {
    #[inline(always)]
    pub unsafe fn Cast_Context(that: Self) -> Self { Self::new_LocalBase_Context_ref(that.base) }

    #[inline(always)]
    pub unsafe fn Cast_Data(that: Local_Data) -> Self {
        Self::new_LocalBase_Context_ref(LocalBase_Context::new_Data(that.base))
    }
}

impl Local_CppHeapExternal {
    #[inline(always)]
    pub unsafe fn Cast_Data(that: Local_Data) -> Self { Self::new(LocalBase_CppHeapExternal::new_Data(that.base)) }
}

impl Local_DataView {
    #[inline(always)]
    pub unsafe fn Cast_Object(that: Local_Object) -> Self { Self::new(LocalBase_DataView::new_Object(that.base)) }
}

impl Local_Date {
    #[inline(always)]
    pub unsafe fn Cast_Date(that: Self) -> Self { Self::new(that.base) }

    #[inline(always)]
    pub unsafe fn Cast_Object(that: Local_Object) -> Self { Self::new(LocalBase_Date::new_Object(that.base)) }
}

impl Local_External {
    #[inline(always)]
    pub unsafe fn Cast_Data(that: Local_Data) -> Self { Self::new(LocalBase_External::new_Data(that.base)) }

    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self { Self::new(LocalBase_External::new_Value(that.base)) }
}

impl Local_FixedArray {
    #[inline(always)]
    pub unsafe fn Cast_Data(that: Local_Data) -> Self {
        Self::new_LocalBase_FixedArray_ref(LocalBase_FixedArray::new_Data(that.base))
    }
}

impl Local_Function {
    #[inline(always)]
    pub unsafe fn Cast_Object(that: Local_Object) -> Self {
        Self::new_LocalBase_Function_ref(LocalBase_Function::new_Object(that.base))
    }

    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self {
        Self::new_LocalBase_Function_ref(LocalBase_Function::new_Value(that.base))
    }
}

impl Local_Int32 {
    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self {
        Self::new_LocalBase_Int32_ref(LocalBase_Int32::new_Value(that.base))
    }
}

impl Local_Integer {
    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self {
        Self::new_LocalBase_Integer_ref(LocalBase_Integer::new_Value(that.base))
    }
}

impl Local_Map {
    #[inline(always)]
    pub unsafe fn Cast_Object(that: Local_Object) -> Self {
        Self::new_LocalBase_Map_ref(LocalBase_Map::new_Object(that.base))
    }
}

impl Local_ModuleRequest {
    #[inline(always)]
    pub unsafe fn Cast_Data(that: Local_Data) -> Self { Self::new(LocalBase_ModuleRequest::new_Data(that.base)) }
}

impl Local_Name {
    #[inline(always)]
    pub unsafe fn Cast_Primitive(that: Local_Primitive) -> Self {
        Self::new_LocalBase_Name_ref(LocalBase_Name::new_Primitive(that.base))
    }

    #[inline(always)]
    pub unsafe fn Cast_Private(that: Local_Private) -> Self {
        Self::new_LocalBase_Name_ref(LocalBase_Name::new_Private(that.base))
    }

    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self {
        Self::new_LocalBase_Name_ref(LocalBase_Name::new_Value(that.base))
    }
}

impl Local_Number {
    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self {
        Self::new_LocalBase_Number_ref(LocalBase_Number::new_Value(that.base))
    }
}

impl Local_NumberObject {
    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self { Self::new(LocalBase_NumberObject::new_Value(that.base)) }
}

impl Local_Numeric {
    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self {
        Self::new_LocalBase_Numeric_ref(LocalBase_Numeric::new_Value(that.base))
    }
}

impl Local_Object {
    #[inline(always)]
    pub unsafe fn Cast_Object(that: Self) -> Self { Self::new_LocalBase_Object_ref(that.base) }

    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self {
        Self::new_LocalBase_Object_ref(LocalBase_Object::new_Value(that.base))
    }
}

impl Local_Primitive {
    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self {
        Self::new_LocalBase_Primitive_ref(LocalBase_Primitive::new_Value(that.base))
    }
}

impl Local_Resolver {
    #[inline(always)]
    pub unsafe fn Cast_Object(that: Local_Object) -> Self {
        Self::new_LocalBase_Resolver_ref(LocalBase_Resolver::new_Object(that.base))
    }

    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self {
        Self::new_LocalBase_Resolver_ref(LocalBase_Resolver::new_Value(that.base))
    }
}

impl Local_Promise {
    #[inline(always)]
    pub unsafe fn Cast_Object(that: Local_Object) -> Self {
        Self::new_LocalBase_Promise_ref(LocalBase_Promise::new_Object(that.base))
    }

    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self {
        Self::new_LocalBase_Promise_ref(LocalBase_Promise::new_Value(that.base))
    }
}

impl Local_Proxy {
    #[inline(always)]
    pub unsafe fn Cast_Object(that: Local_Object) -> Self {
        Self::new_LocalBase_Proxy_ref(LocalBase_Proxy::new_Object(that.base))
    }

    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self {
        Self::new_LocalBase_Proxy_ref(LocalBase_Proxy::new_Value(that.base))
    }
}

impl Local_RegExp {
    #[inline(always)]
    pub unsafe fn Cast_Object(that: Local_Object) -> Self {
        Self::new_LocalBase_RegExp_ref(LocalBase_RegExp::new_Object(that.base))
    }
}

impl Local_Set {
    #[inline(always)]
    pub unsafe fn Cast_Object(that: Local_Object) -> Self {
        Self::new_LocalBase_Set_ref(LocalBase_Set::new_Object(that.base))
    }
}

impl Local_SharedArrayBuffer {
    #[inline(always)]
    pub unsafe fn Cast_Object(that: Local_Object) -> Self {
        Self::new_LocalBase_SharedArrayBuffer_ref(LocalBase_SharedArrayBuffer::new_Object(that.base))
    }
}

impl Local_Signature {
    #[inline(always)]
    pub unsafe fn Cast_FunctionTemplate(that: Local_FunctionTemplate) -> Self {
        Self::new_LocalBase_Signature_ref(LocalBase_Signature::new_FunctionTemplate(that.base))
    }
}

impl Local_String_ {
    #[inline(always)]
    pub unsafe fn Cast_Data(that: Local_Data) -> Self {
        Self::new_LocalBase_String__ref(LocalBase_String_::new_Data(that.base))
    }

    #[inline(always)]
    pub unsafe fn Cast_Name(that: Local_Name) -> Self {
        Self::new_LocalBase_String__ref(LocalBase_String_::new_Name(that.base))
    }

    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self {
        Self::new_LocalBase_String__ref(LocalBase_String_::new_Value(that.base))
    }
}

impl Local_StringObject {
    #[inline(always)]
    pub unsafe fn Cast_Object(that: Local_Object) -> Self { Self::new(LocalBase_StringObject::new_Object(that.base)) }

    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self { Self::new(LocalBase_StringObject::new_Value(that.base)) }
}

impl Local_Symbol {
    #[inline(always)]
    pub unsafe fn Cast_Name(that: Local_Name) -> Self {
        Self::new_LocalBase_Symbol_ref(LocalBase_Symbol::new_Name(that.base))
    }

    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self {
        Self::new_LocalBase_Symbol_ref(LocalBase_Symbol::new_Value(that.base))
    }
}

impl Local_SymbolObject {
    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self { Self::new(LocalBase_SymbolObject::new_Value(that.base)) }
}

impl Local_TypedArray {
    #[inline(always)]
    pub unsafe fn Cast_Object(that: Local_Object) -> Self { Self::new(LocalBase_TypedArray::new_Object(that.base)) }

    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self { Self::new(LocalBase_TypedArray::new_Value(that.base)) }
}

impl Local_Uint32 {
    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self {
        Self::new_LocalBase_Uint32_ref(LocalBase_Uint32::new_Value(that.base))
    }
}

impl Local_Value {
    #[inline(always)]
    pub unsafe fn Cast_Data(that: Local_Data) -> Self {
        Self::new_LocalBase_Value_ref(LocalBase_Value::new_Data(that.base))
    }

    #[inline(always)]
    pub unsafe fn Cast_Primitive(that: Local_Primitive) -> Self {
        Self::new_LocalBase_Value_ref(LocalBase_Value::new_Primitive(that.base))
    }

    #[inline(always)]
    pub unsafe fn Cast_Value(that: Self) -> Self { Self::new_LocalBase_Value_ref(that.base) }
}

impl Local_WasmMemoryMapDescriptor {
    #[inline(always)]
    pub unsafe fn Cast_Object(that: Local_Object) -> Self {
        Self::new(LocalBase_WasmMemoryMapDescriptor::new_Object(that.base))
    }
}

impl Local_WasmMemoryObject {
    #[inline(always)]
    pub unsafe fn Cast_Object(that: Local_Object) -> Self {
        Self::new(LocalBase_WasmMemoryObject::new_Object(that.base))
    }

    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self { Self::new(LocalBase_WasmMemoryObject::new_Value(that.base)) }
}

impl Local_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self {
        Self::new_LocalBase_WasmModuleObject_ref(LocalBase_WasmModuleObject::new_Value(that.base))
    }
}

impl Local_AccessorPair {
    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self { Self::new(LocalBase_AccessorPair::new_Value(that.base)) }
}

impl Local_WasmScript {
    #[inline(always)]
    pub unsafe fn Cast_Script(that: v8_Local_Script_dacc5) -> Self {
        Self::new(LocalBase_WasmScript::new_Script(that.base))
    }
}

impl Local_WasmValueObject {
    #[inline(always)]
    pub unsafe fn Cast_Object(that: Local_Object) -> Self {
        Self::new(LocalBase_WasmValueObject::new_Object(that.base))
    }
}

impl Local_Context {
    // *
    // Calling this is equivalent to Local<S>::Cast().
    // In particular, this is only valid if the handle actually refers to a value
    // of the target type or if the handle is empty.
    #[inline(always)]
    pub unsafe fn As_Context(self) -> Self { Self::Cast_Context(self) }
}

impl Local_Data {
    #[inline(always)]
    pub unsafe fn As_Context(self) -> Local_Context { Local_Context::Cast_Data(self) }

    #[inline(always)]
    pub unsafe fn As_CppHeapExternal(self) -> Local_CppHeapExternal { Local_CppHeapExternal::Cast_Data(self) }

    #[inline(always)]
    pub unsafe fn As_External(self) -> Local_External { Local_External::Cast_Data(self) }

    #[inline(always)]
    pub unsafe fn As_FixedArray(self) -> Local_FixedArray { Local_FixedArray::Cast_Data(self) }

    #[inline(always)]
    pub unsafe fn As_ModuleRequest(self) -> Local_ModuleRequest { Local_ModuleRequest::Cast_Data(self) }

    #[inline(always)]
    pub unsafe fn As_String_(self) -> Local_String_ { Local_String_::Cast_Data(self) }

    #[inline(always)]
    pub unsafe fn As_Value(self) -> Local_Value { Local_Value::Cast_Data(self) }
}

impl Local_Date {
    #[inline(always)]
    pub unsafe fn As_Date(self) -> Self { Self::Cast_Date(self) }
}

impl Local_Name {
    #[inline(always)]
    pub unsafe fn As_String_(self) -> Local_String_ { Local_String_::Cast_Name(self) }

    #[inline(always)]
    pub unsafe fn As_Symbol(self) -> Local_Symbol { Local_Symbol::Cast_Name(self) }
}

impl Local_Object {
    #[inline(always)]
    pub unsafe fn As_Array(self) -> Local_Array { Local_Array::Cast_Object(self) }

    #[inline(always)]
    pub unsafe fn As_ArrayBuffer(self) -> Local_ArrayBuffer { Local_ArrayBuffer::Cast_Object(self) }

    #[inline(always)]
    pub unsafe fn As_DataView(self) -> Local_DataView { Local_DataView::Cast_Object(self) }

    #[inline(always)]
    pub unsafe fn As_Date(self) -> Local_Date { Local_Date::Cast_Object(self) }

    #[inline(always)]
    pub unsafe fn As_Function(self) -> Local_Function { Local_Function::Cast_Object(self) }

    #[inline(always)]
    pub unsafe fn As_Map(self) -> Local_Map { Local_Map::Cast_Object(self) }

    #[inline(always)]
    pub unsafe fn As_Object(self) -> Self { Self::Cast_Object(self) }

    #[inline(always)]
    pub unsafe fn As_Resolver(self) -> Local_Resolver { Local_Resolver::Cast_Object(self) }

    #[inline(always)]
    pub unsafe fn As_Promise(self) -> Local_Promise { Local_Promise::Cast_Object(self) }

    #[inline(always)]
    pub unsafe fn As_Proxy(self) -> Local_Proxy { Local_Proxy::Cast_Object(self) }

    #[inline(always)]
    pub unsafe fn As_RegExp(self) -> Local_RegExp { Local_RegExp::Cast_Object(self) }

    #[inline(always)]
    pub unsafe fn As_Set(self) -> Local_Set { Local_Set::Cast_Object(self) }

    #[inline(always)]
    pub unsafe fn As_SharedArrayBuffer(self) -> Local_SharedArrayBuffer { Local_SharedArrayBuffer::Cast_Object(self) }

    #[inline(always)]
    pub unsafe fn As_StringObject(self) -> Local_StringObject { Local_StringObject::Cast_Object(self) }

    #[inline(always)]
    pub unsafe fn As_TypedArray(self) -> Local_TypedArray { Local_TypedArray::Cast_Object(self) }

    #[inline(always)]
    pub unsafe fn As_WasmMemoryMapDescriptor(self) -> Local_WasmMemoryMapDescriptor {
        Local_WasmMemoryMapDescriptor::Cast_Object(self)
    }

    #[inline(always)]
    pub unsafe fn As_WasmMemoryObject(self) -> Local_WasmMemoryObject { Local_WasmMemoryObject::Cast_Object(self) }

    #[inline(always)]
    pub unsafe fn As_WasmValueObject(self) -> Local_WasmValueObject { Local_WasmValueObject::Cast_Object(self) }
}

impl Local_Primitive {
    #[inline(always)]
    pub unsafe fn As_Name(self) -> Local_Name { Local_Name::Cast_Primitive(self) }

    #[inline(always)]
    pub unsafe fn As_Value(self) -> Local_Value { Local_Value::Cast_Primitive(self) }
}

impl Local_Value {
    #[inline(always)]
    pub unsafe fn As_Array(self) -> Local_Array { Local_Array::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_ArrayBuffer(self) -> Local_ArrayBuffer { Local_ArrayBuffer::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_ArrayBufferView(self) -> Local_ArrayBufferView { Local_ArrayBufferView::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_BigInt(self) -> Local_BigInt { Local_BigInt::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_BigIntObject(self) -> Local_BigIntObject { Local_BigIntObject::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_Boolean(self) -> Local_Boolean { Local_Boolean::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_BooleanObject(self) -> Local_BooleanObject { Local_BooleanObject::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_External(self) -> Local_External { Local_External::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_Function(self) -> Local_Function { Local_Function::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_Int32(self) -> Local_Int32 { Local_Int32::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_Integer(self) -> Local_Integer { Local_Integer::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_Name(self) -> Local_Name { Local_Name::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_Number(self) -> Local_Number { Local_Number::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_NumberObject(self) -> Local_NumberObject { Local_NumberObject::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_Object(self) -> Local_Object { Local_Object::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_Primitive(self) -> Local_Primitive { Local_Primitive::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_Resolver(self) -> Local_Resolver { Local_Resolver::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_Promise(self) -> Local_Promise { Local_Promise::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_Proxy(self) -> Local_Proxy { Local_Proxy::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_String_(self) -> Local_String_ { Local_String_::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_StringObject(self) -> Local_StringObject { Local_StringObject::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_Symbol(self) -> Local_Symbol { Local_Symbol::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_SymbolObject(self) -> Local_SymbolObject { Local_SymbolObject::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_TypedArray(self) -> Local_TypedArray { Local_TypedArray::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_Uint32(self) -> Local_Uint32 { Local_Uint32::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_Value(self) -> Self { Self::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_WasmMemoryObject(self) -> Local_WasmMemoryObject { Local_WasmMemoryObject::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_AccessorPair(self) -> Local_AccessorPair { Local_AccessorPair::Cast_Value(self) }
}

impl Local_ArrayBuffer {
    #[inline(always)]
    pub unsafe fn New_PersistentBase_ArrayBuffer_ref(
        isolate: *mut Isolate,
        that: *const PersistentBase_ArrayBuffer,
    ) -> Self {
        Self::New(isolate, IndirectHandleBase::value_ArrayBuffer_1(that as *const IndirectHandleBase))
    }
}

impl Local_Context {
    #[inline(always)]
    pub unsafe fn New_PersistentBase_Context_ref(isolate: *mut Isolate, that: *const PersistentBase_Context) -> Self {
        Self::New(isolate, IndirectHandleBase::value_Context_1(that as *const IndirectHandleBase))
    }
}

impl Local_FixedArray {
    #[inline(always)]
    pub unsafe fn New_PersistentBase_FixedArray_ref(
        isolate: *mut Isolate,
        that: *const PersistentBase_FixedArray,
    ) -> Self {
        Self::New(isolate, IndirectHandleBase::value_FixedArray_1(that as *const IndirectHandleBase))
    }
}

impl Local_Function {
    #[inline(always)]
    pub unsafe fn New_PersistentBase_Function_ref(isolate: *mut Isolate, that: *const PersistentBase_Function) -> Self {
        Self::New(isolate, IndirectHandleBase::value_Function_1(that as *const IndirectHandleBase))
    }
}

impl Local_FunctionTemplate {
    #[inline(always)]
    pub unsafe fn New_PersistentBase_FunctionTemplate_ref(
        isolate: *mut Isolate,
        that: *const PersistentBase_FunctionTemplate,
    ) -> Self {
        Self::New(isolate, IndirectHandleBase::value_FunctionTemplate_1(that as *const IndirectHandleBase))
    }
}

impl Local_Module {
    #[inline(always)]
    pub unsafe fn New_PersistentBase_Module_ref(isolate: *mut Isolate, that: *const PersistentBase_Module) -> Self {
        Self::New(isolate, IndirectHandleBase::value_Module_1(that as *const IndirectHandleBase))
    }
}

impl Local_Object {
    #[inline(always)]
    pub unsafe fn New_PersistentBase_Object_ref(isolate: *mut Isolate, that: *const PersistentBase_Object) -> Self {
        Self::New(isolate, IndirectHandleBase::value_Object_1(that as *const IndirectHandleBase))
    }
}

impl Local_ObjectTemplate {
    #[inline(always)]
    pub unsafe fn New_PersistentBase_ObjectTemplate_ref(
        isolate: *mut Isolate,
        that: *const PersistentBase_ObjectTemplate,
    ) -> Self {
        Self::New(isolate, IndirectHandleBase::value_ObjectTemplate_1(that as *const IndirectHandleBase))
    }
}

impl Local_Private {
    #[inline(always)]
    pub unsafe fn New_PersistentBase_Private_ref(isolate: *mut Isolate, that: *const PersistentBase_Private) -> Self {
        Self::New(isolate, IndirectHandleBase::value_Private_1(that as *const IndirectHandleBase))
    }
}

impl Local_Resolver {
    #[inline(always)]
    pub unsafe fn New_PersistentBase_Resolver_ref(isolate: *mut Isolate, that: *const PersistentBase_Resolver) -> Self {
        Self::New(isolate, IndirectHandleBase::value_Resolver_1(that as *const IndirectHandleBase))
    }
}

impl Local_Promise {
    #[inline(always)]
    pub unsafe fn New_PersistentBase_Promise_ref(isolate: *mut Isolate, that: *const PersistentBase_Promise) -> Self {
        Self::New(isolate, IndirectHandleBase::value_Promise_1(that as *const IndirectHandleBase))
    }
}

impl Local_RegExp {
    #[inline(always)]
    pub unsafe fn New_PersistentBase_RegExp_ref(isolate: *mut Isolate, that: *const PersistentBase_RegExp) -> Self {
        Self::New(isolate, IndirectHandleBase::value_RegExp_1(that as *const IndirectHandleBase))
    }
}

impl v8_Local_Script_c65f6 {
    #[inline(always)]
    pub unsafe fn New_PersistentBase_Script_ref(
        isolate: *mut Isolate,
        that: *const v8_PersistentBase_Script_834a7,
    ) -> Self {
        Self::New(
            isolate,
            IndirectHandleBase::api_internal_value_Script_1_const_89_04d1f(that as *const IndirectHandleBase),
        )
    }
}

impl Local_String_ {
    #[inline(always)]
    pub unsafe fn New_PersistentBase_String__ref(isolate: *mut Isolate, that: *const PersistentBase_String_) -> Self {
        Self::New(isolate, IndirectHandleBase::value_String__1(that as *const IndirectHandleBase))
    }
}

impl Local_Value {
    #[inline(always)]
    pub unsafe fn New_PersistentBase_Value_ref(isolate: *mut Isolate, that: *const PersistentBase_Value) -> Self {
        Self::New(isolate, IndirectHandleBase::value_Value_1(that as *const IndirectHandleBase))
    }
}

impl Local_WasmMemoryObject {
    #[inline(always)]
    pub unsafe fn New_PersistentBase_WasmMemoryObject_ref(
        isolate: *mut Isolate,
        that: *const PersistentBase_WasmMemoryObject,
    ) -> Self {
        Self::New(isolate, IndirectHandleBase::value_WasmMemoryObject_1(that as *const IndirectHandleBase))
    }
}

impl Local_EphemeronTable {
    #[inline(always)]
    pub unsafe fn New_PersistentBase_EphemeronTable_ref(
        isolate: *mut Isolate,
        that: *const PersistentBase_EphemeronTable,
    ) -> Self {
        Self::New(isolate, IndirectHandleBase::value_EphemeronTable_1(that as *const IndirectHandleBase))
    }
}

impl v8_Local_Script_dacc5 {
    #[inline(always)]
    pub unsafe fn New_PersistentBase_Script_ref(
        isolate: *mut Isolate,
        that: *const v8_PersistentBase_Script_92194,
    ) -> Self {
        Self::New(
            isolate,
            IndirectHandleBase::api_internal_value_Script_1_const_89_879fe(that as *const IndirectHandleBase),
        )
    }
}

impl Local_ScriptSource {
    #[inline(always)]
    pub unsafe fn New_PersistentBase_ScriptSource_ref(
        isolate: *mut Isolate,
        that: *const PersistentBase_ScriptSource,
    ) -> Self {
        Self::New(isolate, IndirectHandleBase::value_ScriptSource_1(that as *const IndirectHandleBase))
    }
}

impl Local_Object {
    #[inline(always)]
    pub unsafe fn New_BasicTracedReference_Object_ref(
        isolate: *mut Isolate,
        that: *const BasicTracedReference_Object,
    ) -> Self {
        Self::New(isolate, IndirectHandleBase::value_Object_1(&raw const (*that).base.base))
    }
}

impl Local_ObjectTemplate {
    #[inline(always)]
    pub unsafe fn New_BasicTracedReference_ObjectTemplate_ref(
        isolate: *mut Isolate,
        that: *const BasicTracedReference_ObjectTemplate,
    ) -> Self {
        Self::New(isolate, IndirectHandleBase::value_ObjectTemplate_1(&raw const (*that).base.base))
    }
}

impl Local_PrimitiveArray {
    #[inline(always)]
    pub unsafe fn New_BasicTracedReference_PrimitiveArray_ref(
        isolate: *mut Isolate,
        that: *const BasicTracedReference_PrimitiveArray,
    ) -> Self {
        Self::New(isolate, IndirectHandleBase::value_PrimitiveArray_1(&raw const (*that).base.base))
    }
}

impl Local_Value {
    #[inline]
    pub unsafe fn new_no_checking_tag(do_not_check: StackAllocated_0_no_checking_tag) -> Self {
        let this = Self { base: LocalBase_Value::new() };
        _ = StackAllocated_0::new(do_not_check);
        this
    }
}

impl Local_Array {
    #[inline]
    pub unsafe fn new_Local_Array_ref(other: Self, do_not_check: StackAllocated_0_no_checking_tag) -> Self {
        let this = Self { base: other.base };
        _ = StackAllocated_0::new(do_not_check);
        this
    }
}

impl Local_Context {
    #[inline]
    pub unsafe fn new_Local_Context_ref(other: Self, do_not_check: StackAllocated_0_no_checking_tag) -> Self {
        let this = Self { base: other.base };
        _ = StackAllocated_0::new(do_not_check);
        this
    }
}

impl Local_Message {
    #[inline]
    pub unsafe fn new_Local_Message_ref(other: Self, do_not_check: StackAllocated_0_no_checking_tag) -> Self {
        let this = Self { base: other.base };
        _ = StackAllocated_0::new(do_not_check);
        this
    }
}

impl Local_Module {
    #[inline]
    pub unsafe fn new_Local_Module_ref(other: Self, do_not_check: StackAllocated_0_no_checking_tag) -> Self {
        let this = Self { base: other.base };
        _ = StackAllocated_0::new(do_not_check);
        this
    }
}

impl Local_Name {
    #[inline]
    pub unsafe fn new_Local_Name_ref(other: Self, do_not_check: StackAllocated_0_no_checking_tag) -> Self {
        let this = Self { base: other.base };
        _ = StackAllocated_0::new(do_not_check);
        this
    }
}

impl Local_Value {
    #[inline]
    pub unsafe fn new_Local_Value_ref(other: Self, do_not_check: StackAllocated_0_no_checking_tag) -> Self {
        let this = Self { base: other.base };
        _ = StackAllocated_0::new(do_not_check);
        this
    }
}

impl Local_Array {
    #[inline(always)]
    pub unsafe fn new_LocalBase_Array_ref(other: LocalBase_Array) -> Self { Self { base: other } }
}

impl Local_ArrayBuffer {
    #[inline(always)]
    pub unsafe fn new_LocalBase_ArrayBuffer_ref(other: LocalBase_ArrayBuffer) -> Self { Self { base: other } }
}

impl Local_ArrayBufferBase {
    #[inline(always)]
    pub unsafe fn new(other: LocalBase_ArrayBufferBase) -> Self { Self { base: other } }
}

impl Local_ArrayBufferView {
    #[inline(always)]
    pub unsafe fn new(other: LocalBase_ArrayBufferView) -> Self { Self { base: other } }
}

impl Local_BigInt64Array {
    #[inline(always)]
    pub unsafe fn new_LocalBase_BigInt64Array_ref(other: LocalBase_BigInt64Array) -> Self { Self { base: other } }
}

impl Local_BigInt {
    #[inline(always)]
    pub unsafe fn new_LocalBase_BigInt_ref(other: LocalBase_BigInt) -> Self { Self { base: other } }
}

impl Local_BigIntObject {
    #[inline(always)]
    pub unsafe fn new(other: LocalBase_BigIntObject) -> Self { Self { base: other } }
}

impl Local_BigUint64Array {
    #[inline(always)]
    pub unsafe fn new_LocalBase_BigUint64Array_ref(other: LocalBase_BigUint64Array) -> Self { Self { base: other } }
}

impl Local_Boolean {
    #[inline(always)]
    pub unsafe fn new(other: LocalBase_Boolean) -> Self { Self { base: other } }
}

impl Local_BooleanObject {
    #[inline(always)]
    pub unsafe fn new(other: LocalBase_BooleanObject) -> Self { Self { base: other } }
}

impl Local_CompileHintsCollector {
    #[inline(always)]
    pub unsafe fn new(other: LocalBase_CompileHintsCollector) -> Self { Self { base: other } }
}

impl Local_Context {
    #[inline(always)]
    pub unsafe fn new_LocalBase_Context_ref(other: LocalBase_Context) -> Self { Self { base: other } }
}

impl Local_CppHeapExternal {
    #[inline(always)]
    pub unsafe fn new(other: LocalBase_CppHeapExternal) -> Self { Self { base: other } }
}

impl Local_Data {
    #[inline(always)]
    pub unsafe fn new_LocalBase_Data_ref(other: LocalBase_Data) -> Self { Self { base: other } }
}

impl Local_DataView {
    #[inline(always)]
    pub unsafe fn new(other: LocalBase_DataView) -> Self { Self { base: other } }
}

impl Local_Date {
    #[inline(always)]
    pub unsafe fn new(other: LocalBase_Date) -> Self { Self { base: other } }
}

impl Local_DictionaryTemplate {
    #[inline(always)]
    pub unsafe fn new(other: LocalBase_DictionaryTemplate) -> Self { Self { base: other } }
}

impl Local_External {
    #[inline(always)]
    pub unsafe fn new(other: LocalBase_External) -> Self { Self { base: other } }
}

impl Local_FixedArray {
    #[inline(always)]
    pub unsafe fn new_LocalBase_FixedArray_ref(other: LocalBase_FixedArray) -> Self { Self { base: other } }
}

impl Local_Float16Array {
    #[inline(always)]
    pub unsafe fn new_LocalBase_Float16Array_ref(other: LocalBase_Float16Array) -> Self { Self { base: other } }
}

impl Local_Float32Array {
    #[inline(always)]
    pub unsafe fn new_LocalBase_Float32Array_ref(other: LocalBase_Float32Array) -> Self { Self { base: other } }
}

impl Local_Float64Array {
    #[inline(always)]
    pub unsafe fn new_LocalBase_Float64Array_ref(other: LocalBase_Float64Array) -> Self { Self { base: other } }
}

impl Local_Function {
    #[inline(always)]
    pub unsafe fn new_LocalBase_Function_ref(other: LocalBase_Function) -> Self { Self { base: other } }
}

impl Local_FunctionTemplate {
    #[inline(always)]
    pub unsafe fn new_LocalBase_FunctionTemplate_ref(other: LocalBase_FunctionTemplate) -> Self { Self { base: other } }
}

impl Local_Int16Array {
    #[inline(always)]
    pub unsafe fn new_LocalBase_Int16Array_ref(other: LocalBase_Int16Array) -> Self { Self { base: other } }
}

impl Local_Int32 {
    #[inline(always)]
    pub unsafe fn new_LocalBase_Int32_ref(other: LocalBase_Int32) -> Self { Self { base: other } }
}

impl Local_Int32Array {
    #[inline(always)]
    pub unsafe fn new_LocalBase_Int32Array_ref(other: LocalBase_Int32Array) -> Self { Self { base: other } }
}

impl Local_Int8Array {
    #[inline(always)]
    pub unsafe fn new_LocalBase_Int8Array_ref(other: LocalBase_Int8Array) -> Self { Self { base: other } }
}

impl Local_Integer {
    #[inline(always)]
    pub unsafe fn new_LocalBase_Integer_ref(other: LocalBase_Integer) -> Self { Self { base: other } }
}

impl Local_Map {
    #[inline(always)]
    pub unsafe fn new_LocalBase_Map_ref(other: LocalBase_Map) -> Self { Self { base: other } }
}

impl Local_Message {
    #[inline(always)]
    pub unsafe fn new_LocalBase_Message_ref(other: LocalBase_Message) -> Self { Self { base: other } }
}

impl Local_Module {
    #[inline(always)]
    pub unsafe fn new_LocalBase_Module_ref(other: LocalBase_Module) -> Self { Self { base: other } }
}

impl Local_ModuleRequest {
    #[inline(always)]
    pub unsafe fn new(other: LocalBase_ModuleRequest) -> Self { Self { base: other } }
}

impl Local_Name {
    #[inline(always)]
    pub unsafe fn new_LocalBase_Name_ref(other: LocalBase_Name) -> Self { Self { base: other } }
}

impl Local_Number {
    #[inline(always)]
    pub unsafe fn new_LocalBase_Number_ref(other: LocalBase_Number) -> Self { Self { base: other } }
}

impl Local_NumberObject {
    #[inline(always)]
    pub unsafe fn new(other: LocalBase_NumberObject) -> Self { Self { base: other } }
}

impl Local_Numeric {
    #[inline(always)]
    pub unsafe fn new_LocalBase_Numeric_ref(other: LocalBase_Numeric) -> Self { Self { base: other } }
}

impl Local_Object {
    #[inline(always)]
    pub unsafe fn new_LocalBase_Object_ref(other: LocalBase_Object) -> Self { Self { base: other } }
}

impl Local_ObjectTemplate {
    #[inline(always)]
    pub unsafe fn new_LocalBase_ObjectTemplate_ref(other: LocalBase_ObjectTemplate) -> Self { Self { base: other } }
}

impl Local_Primitive {
    #[inline(always)]
    pub unsafe fn new_LocalBase_Primitive_ref(other: LocalBase_Primitive) -> Self { Self { base: other } }
}

impl Local_PrimitiveArray {
    #[inline(always)]
    pub unsafe fn new_LocalBase_PrimitiveArray_ref(other: LocalBase_PrimitiveArray) -> Self { Self { base: other } }
}

impl Local_Private {
    #[inline(always)]
    pub unsafe fn new_LocalBase_Private_ref(other: LocalBase_Private) -> Self { Self { base: other } }
}

impl Local_Resolver {
    #[inline(always)]
    pub unsafe fn new_LocalBase_Resolver_ref(other: LocalBase_Resolver) -> Self { Self { base: other } }
}

impl Local_Promise {
    #[inline(always)]
    pub unsafe fn new_LocalBase_Promise_ref(other: LocalBase_Promise) -> Self { Self { base: other } }
}

impl Local_Proxy {
    #[inline(always)]
    pub unsafe fn new_LocalBase_Proxy_ref(other: LocalBase_Proxy) -> Self { Self { base: other } }
}

impl Local_RegExp {
    #[inline(always)]
    pub unsafe fn new_LocalBase_RegExp_ref(other: LocalBase_RegExp) -> Self { Self { base: other } }
}

impl v8_Local_Script_c65f6 {
    #[inline(always)]
    pub unsafe fn new_LocalBase_Script_ref(other: v8_LocalBase_Script_650b6) -> Self { Self { base: other } }
}

impl Local_Set {
    #[inline(always)]
    pub unsafe fn new_LocalBase_Set_ref(other: LocalBase_Set) -> Self { Self { base: other } }
}

impl Local_SharedArrayBuffer {
    #[inline(always)]
    pub unsafe fn new_LocalBase_SharedArrayBuffer_ref(other: LocalBase_SharedArrayBuffer) -> Self {
        Self { base: other }
    }
}

impl Local_Signature {
    #[inline(always)]
    pub unsafe fn new_LocalBase_Signature_ref(other: LocalBase_Signature) -> Self { Self { base: other } }
}

impl Local_StackFrame {
    #[inline(always)]
    pub unsafe fn new(other: LocalBase_StackFrame) -> Self { Self { base: other } }
}

impl Local_StackTrace {
    #[inline(always)]
    pub unsafe fn new_LocalBase_StackTrace_ref(other: LocalBase_StackTrace) -> Self { Self { base: other } }
}

impl Local_String_ {
    #[inline(always)]
    pub unsafe fn new_LocalBase_String__ref(other: LocalBase_String_) -> Self { Self { base: other } }
}

impl Local_StringObject {
    #[inline(always)]
    pub unsafe fn new(other: LocalBase_StringObject) -> Self { Self { base: other } }
}

impl Local_Symbol {
    #[inline(always)]
    pub unsafe fn new_LocalBase_Symbol_ref(other: LocalBase_Symbol) -> Self { Self { base: other } }
}

impl Local_SymbolObject {
    #[inline(always)]
    pub unsafe fn new(other: LocalBase_SymbolObject) -> Self { Self { base: other } }
}

impl Local_TypedArray {
    #[inline(always)]
    pub unsafe fn new(other: LocalBase_TypedArray) -> Self { Self { base: other } }
}

impl Local_Uint16Array {
    #[inline(always)]
    pub unsafe fn new_LocalBase_Uint16Array_ref(other: LocalBase_Uint16Array) -> Self { Self { base: other } }
}

impl Local_Uint32 {
    #[inline(always)]
    pub unsafe fn new_LocalBase_Uint32_ref(other: LocalBase_Uint32) -> Self { Self { base: other } }
}

impl Local_Uint32Array {
    #[inline(always)]
    pub unsafe fn new_LocalBase_Uint32Array_ref(other: LocalBase_Uint32Array) -> Self { Self { base: other } }
}

impl Local_Uint8Array {
    #[inline(always)]
    pub unsafe fn new_LocalBase_Uint8Array_ref(other: LocalBase_Uint8Array) -> Self { Self { base: other } }
}

impl Local_Uint8ClampedArray {
    #[inline(always)]
    pub unsafe fn new_LocalBase_Uint8ClampedArray_ref(other: LocalBase_Uint8ClampedArray) -> Self {
        Self { base: other }
    }
}

impl Local_UnboundModuleScript {
    #[inline(always)]
    pub unsafe fn new(other: LocalBase_UnboundModuleScript) -> Self { Self { base: other } }
}

impl Local_UnboundScript {
    #[inline(always)]
    pub unsafe fn new_LocalBase_UnboundScript_ref(other: LocalBase_UnboundScript) -> Self { Self { base: other } }
}

impl Local_Value {
    #[inline(always)]
    pub unsafe fn new_LocalBase_Value_ref(other: LocalBase_Value) -> Self { Self { base: other } }
}

impl Local_WasmMemoryMapDescriptor {
    #[inline(always)]
    pub unsafe fn new(other: LocalBase_WasmMemoryMapDescriptor) -> Self { Self { base: other } }
}

impl Local_WasmMemoryObject {
    #[inline(always)]
    pub unsafe fn new(other: LocalBase_WasmMemoryObject) -> Self { Self { base: other } }
}

impl Local_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn new_LocalBase_WasmModuleObject_ref(other: LocalBase_WasmModuleObject) -> Self { Self { base: other } }
}

impl Local_AccessorPair {
    #[inline(always)]
    pub unsafe fn new(other: LocalBase_AccessorPair) -> Self { Self { base: other } }
}

impl Local_EphemeronTable {
    #[inline(always)]
    pub unsafe fn new(other: LocalBase_EphemeronTable) -> Self { Self { base: other } }
}

impl Local_GeneratorObject {
    #[inline(always)]
    pub unsafe fn new(other: LocalBase_GeneratorObject) -> Self { Self { base: other } }
}

impl v8_Local_Script_dacc5 {
    #[inline(always)]
    pub unsafe fn new_LocalBase_Script_ref(other: v8_LocalBase_Script_04b9a) -> Self { Self { base: other } }
}

impl Local_ScriptSource {
    #[inline(always)]
    pub unsafe fn new(other: LocalBase_ScriptSource) -> Self { Self { base: other } }
}

impl Local_WasmScript {
    #[inline(always)]
    pub unsafe fn new(other: LocalBase_WasmScript) -> Self { Self { base: other } }
}

impl Local_WasmValueObject {
    #[inline(always)]
    pub unsafe fn new(other: LocalBase_WasmValueObject) -> Self { Self { base: other } }
}

impl Local_Array {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_LocalBase_Array_ref(LocalBase_Array::FromSlot(slot)) }
}

impl Local_ArrayBuffer {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_ArrayBuffer_ref(LocalBase_ArrayBuffer::FromSlot(slot))
    }
}

impl Local_ArrayBufferBase {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new(LocalBase_ArrayBufferBase::FromSlot(slot)) }
}

impl Local_BigInt64Array {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_BigInt64Array_ref(LocalBase_BigInt64Array::FromSlot(slot))
    }
}

impl Local_BigInt {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_BigInt_ref(LocalBase_BigInt::FromSlot(slot))
    }
}

impl Local_BigUint64Array {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_BigUint64Array_ref(LocalBase_BigUint64Array::FromSlot(slot))
    }
}

impl Local_Boolean {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new(LocalBase_Boolean::FromSlot(slot)) }
}

impl Local_CompileHintsCollector {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new(LocalBase_CompileHintsCollector::FromSlot(slot)) }
}

impl Local_Context {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_Context_ref(LocalBase_Context::FromSlot(slot))
    }
}

impl Local_CppHeapExternal {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new(LocalBase_CppHeapExternal::FromSlot(slot)) }
}

impl Local_Data {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_LocalBase_Data_ref(LocalBase_Data::FromSlot(slot)) }
}

impl Local_DataView {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new(LocalBase_DataView::FromSlot(slot)) }
}

impl Local_DictionaryTemplate {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new(LocalBase_DictionaryTemplate::FromSlot(slot)) }
}

impl Local_External {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new(LocalBase_External::FromSlot(slot)) }
}

impl Local_FixedArray {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_FixedArray_ref(LocalBase_FixedArray::FromSlot(slot))
    }
}

impl Local_Float16Array {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_Float16Array_ref(LocalBase_Float16Array::FromSlot(slot))
    }
}

impl Local_Float32Array {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_Float32Array_ref(LocalBase_Float32Array::FromSlot(slot))
    }
}

impl Local_Float64Array {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_Float64Array_ref(LocalBase_Float64Array::FromSlot(slot))
    }
}

impl Local_Function {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_Function_ref(LocalBase_Function::FromSlot(slot))
    }
}

impl Local_FunctionTemplate {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_FunctionTemplate_ref(LocalBase_FunctionTemplate::FromSlot(slot))
    }
}

impl Local_Int16Array {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_Int16Array_ref(LocalBase_Int16Array::FromSlot(slot))
    }
}

impl Local_Int32 {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_LocalBase_Int32_ref(LocalBase_Int32::FromSlot(slot)) }
}

impl Local_Int32Array {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_Int32Array_ref(LocalBase_Int32Array::FromSlot(slot))
    }
}

impl Local_Int8Array {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_Int8Array_ref(LocalBase_Int8Array::FromSlot(slot))
    }
}

impl Local_Integer {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_Integer_ref(LocalBase_Integer::FromSlot(slot))
    }
}

impl Local_Map {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_LocalBase_Map_ref(LocalBase_Map::FromSlot(slot)) }
}

impl Local_Message {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_Message_ref(LocalBase_Message::FromSlot(slot))
    }
}

impl Local_Module {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_Module_ref(LocalBase_Module::FromSlot(slot))
    }
}

impl Local_Name {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_LocalBase_Name_ref(LocalBase_Name::FromSlot(slot)) }
}

impl Local_Number {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_Number_ref(LocalBase_Number::FromSlot(slot))
    }
}

impl Local_Numeric {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_Numeric_ref(LocalBase_Numeric::FromSlot(slot))
    }
}

impl Local_Object {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_Object_ref(LocalBase_Object::FromSlot(slot))
    }
}

impl Local_ObjectTemplate {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_ObjectTemplate_ref(LocalBase_ObjectTemplate::FromSlot(slot))
    }
}

impl Local_Primitive {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_Primitive_ref(LocalBase_Primitive::FromSlot(slot))
    }
}

impl Local_PrimitiveArray {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_PrimitiveArray_ref(LocalBase_PrimitiveArray::FromSlot(slot))
    }
}

impl Local_Resolver {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_Resolver_ref(LocalBase_Resolver::FromSlot(slot))
    }
}

impl Local_Promise {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_Promise_ref(LocalBase_Promise::FromSlot(slot))
    }
}

impl Local_Proxy {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_LocalBase_Proxy_ref(LocalBase_Proxy::FromSlot(slot)) }
}

impl Local_RegExp {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_RegExp_ref(LocalBase_RegExp::FromSlot(slot))
    }
}

impl v8_Local_Script_c65f6 {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_Script_ref(v8_LocalBase_Script_650b6::FromSlot(slot))
    }
}

impl Local_Set {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_LocalBase_Set_ref(LocalBase_Set::FromSlot(slot)) }
}

impl Local_SharedArrayBuffer {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_SharedArrayBuffer_ref(LocalBase_SharedArrayBuffer::FromSlot(slot))
    }
}

impl Local_StackFrame {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new(LocalBase_StackFrame::FromSlot(slot)) }
}

impl Local_StackTrace {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_StackTrace_ref(LocalBase_StackTrace::FromSlot(slot))
    }
}

impl Local_String_ {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_String__ref(LocalBase_String_::FromSlot(slot))
    }
}

impl Local_Symbol {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_Symbol_ref(LocalBase_Symbol::FromSlot(slot))
    }
}

impl Local_Uint16Array {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_Uint16Array_ref(LocalBase_Uint16Array::FromSlot(slot))
    }
}

impl Local_Uint32 {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_Uint32_ref(LocalBase_Uint32::FromSlot(slot))
    }
}

impl Local_Uint32Array {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_Uint32Array_ref(LocalBase_Uint32Array::FromSlot(slot))
    }
}

impl Local_Uint8Array {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_Uint8Array_ref(LocalBase_Uint8Array::FromSlot(slot))
    }
}

impl Local_Uint8ClampedArray {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_Uint8ClampedArray_ref(LocalBase_Uint8ClampedArray::FromSlot(slot))
    }
}

impl Local_UnboundModuleScript {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new(LocalBase_UnboundModuleScript::FromSlot(slot)) }
}

impl Local_UnboundScript {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_UnboundScript_ref(LocalBase_UnboundScript::FromSlot(slot))
    }
}

impl Local_Value {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_LocalBase_Value_ref(LocalBase_Value::FromSlot(slot)) }
}

impl Local_WasmMemoryObject {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new(LocalBase_WasmMemoryObject::FromSlot(slot)) }
}

impl Local_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_WasmModuleObject_ref(LocalBase_WasmModuleObject::FromSlot(slot))
    }
}

impl Local_EphemeronTable {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new(LocalBase_EphemeronTable::FromSlot(slot)) }
}

impl Local_GeneratorObject {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new(LocalBase_GeneratorObject::FromSlot(slot)) }
}

impl v8_Local_Script_dacc5 {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self {
        Self::new_LocalBase_Script_ref(v8_LocalBase_Script_04b9a::FromSlot(slot))
    }
}

impl Local_ScriptSource {
    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new(LocalBase_ScriptSource::FromSlot(slot)) }
}

impl Local_Data {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, value: usize) -> Self {
        Self::new_LocalBase_Data_ref(LocalBase_Data::New(isolate, value))
    }
}

impl Local_ArrayBuffer {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut ArrayBuffer) -> Self {
        Self::new_LocalBase_ArrayBuffer_ref(LocalBase_ArrayBuffer::New_ArrayBuffer_ptr(isolate, that))
    }
}

impl Local_Context {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut Context) -> Self {
        Self::new_LocalBase_Context_ref(LocalBase_Context::New_Context_ptr(isolate, that))
    }
}

impl Local_Data {
    #[inline(always)]
    pub unsafe fn New_Data_ptr(isolate: *mut Isolate, that: *mut Data) -> Self {
        Self::new_LocalBase_Data_ref(LocalBase_Data::New_Data_ptr(isolate, that))
    }
}

impl Local_FixedArray {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut FixedArray) -> Self {
        Self::new_LocalBase_FixedArray_ref(LocalBase_FixedArray::New_FixedArray_ptr(isolate, that))
    }
}

impl Local_Function {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut Function) -> Self {
        Self::new_LocalBase_Function_ref(LocalBase_Function::New_Function_ptr(isolate, that))
    }
}

impl Local_FunctionTemplate {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut FunctionTemplate) -> Self {
        Self::new_LocalBase_FunctionTemplate_ref(LocalBase_FunctionTemplate::New_FunctionTemplate_ptr(isolate, that))
    }
}

impl Local_Module {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut Module) -> Self {
        Self::new_LocalBase_Module_ref(LocalBase_Module::New_Module_ptr(isolate, that))
    }
}

impl Local_Object {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut Object) -> Self {
        Self::new_LocalBase_Object_ref(LocalBase_Object::New_Object_ptr(isolate, that))
    }
}

impl Local_ObjectTemplate {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut ObjectTemplate) -> Self {
        Self::new_LocalBase_ObjectTemplate_ref(LocalBase_ObjectTemplate::New_ObjectTemplate_ptr(isolate, that))
    }
}

impl Local_PrimitiveArray {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut PrimitiveArray) -> Self {
        Self::new_LocalBase_PrimitiveArray_ref(LocalBase_PrimitiveArray::New_PrimitiveArray_ptr(isolate, that))
    }
}

impl Local_Private {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut Private) -> Self {
        Self::new_LocalBase_Private_ref(LocalBase_Private::New_Private_ptr(isolate, that))
    }
}

impl Local_Resolver {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut Promise_Resolver) -> Self {
        Self::new_LocalBase_Resolver_ref(LocalBase_Resolver::New_Resolver_ptr(isolate, that))
    }
}

impl Local_Promise {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut Promise) -> Self {
        Self::new_LocalBase_Promise_ref(LocalBase_Promise::New_Promise_ptr(isolate, that))
    }
}

impl Local_RegExp {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut RegExp) -> Self {
        Self::new_LocalBase_RegExp_ref(LocalBase_RegExp::New_RegExp_ptr(isolate, that))
    }
}

impl v8_Local_Script_c65f6 {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut Script) -> Self {
        Self::new_LocalBase_Script_ref(v8_LocalBase_Script_650b6::New_Script_ptr(isolate, that))
    }
}

impl Local_String_ {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut String_) -> Self {
        Self::new_LocalBase_String__ref(LocalBase_String_::New_String__ptr(isolate, that))
    }
}

impl Local_Value {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut Value) -> Self {
        Self::new_LocalBase_Value_ref(LocalBase_Value::New_Value_ptr(isolate, that))
    }
}

impl Local_WasmMemoryObject {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut WasmMemoryObject) -> Self {
        Self::new(LocalBase_WasmMemoryObject::New_WasmMemoryObject_ptr(isolate, that))
    }
}

impl Local_EphemeronTable {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut EphemeronTable) -> Self {
        Self::new(LocalBase_EphemeronTable::New_EphemeronTable_ptr(isolate, that))
    }
}

impl v8_Local_Script_dacc5 {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut crate::src::debug::debug_interface::Script) -> Self {
        Self::new_LocalBase_Script_ref(v8_LocalBase_Script_04b9a::New_Script_ptr(isolate, that))
    }
}

impl Local_ScriptSource {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut ScriptSource) -> Self {
        Self::new(LocalBase_ScriptSource::New_ScriptSource_ptr(isolate, that))
    }
}

impl Local_ArrayBufferBase {
    // Unsafe cast, should be avoided.
    #[inline(always)]
    pub unsafe fn UnsafeAs_ArrayBuffer(this: *const Self) -> Local_ArrayBuffer {
        Local_ArrayBuffer::new_LocalBase_ArrayBuffer_ref(LocalBase_ArrayBuffer::new_ArrayBufferBase((*this).base))
    }
}

impl Local_Private {
    #[inline(always)]
    pub unsafe fn UnsafeAs_Name(this: *const Self) -> Local_Name {
        Local_Name::new_LocalBase_Name_ref(LocalBase_Name::new_Private((*this).base))
    }

    #[inline(always)]
    pub unsafe fn UnsafeAs_Value(this: *const Self) -> Local_Value {
        Local_Value::new_LocalBase_Value_ref(LocalBase_Value::new_Private((*this).base))
    }
}

impl Local_Symbol {
    #[inline(always)]
    pub unsafe fn UnsafeAs_Private(this: *const Self) -> Local_Private {
        Local_Private::new_LocalBase_Private_ref(LocalBase_Private::new_Symbol((*this).base))
    }
}

impl Local_Value {
    #[inline(always)]
    pub unsafe fn UnsafeAs_Object(this: *const Self) -> Local_Object {
        Local_Object::new_LocalBase_Object_ref(LocalBase_Object::new_Value((*this).base))
    }
}

// A local variant that is suitable for off-stack allocation.
// Used internally by LocalVector<T>. Not to be used directly!
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalUnchecked_Array {
    pub base: Local_Array,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalUnchecked_Context {
    pub base: Local_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalUnchecked_Message {
    pub base: Local_Message,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalUnchecked_Module {
    pub base: Local_Module,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalUnchecked_Name {
    pub base: Local_Name,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalUnchecked_Object {
    pub base: Local_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalUnchecked_Value {
    pub base: Local_Value,
}

impl LocalUnchecked_Value {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: Local_Value::new_no_checking_tag(StackAllocated_0::do_not_check) } }
}

impl LocalUnchecked_Array {
    // Implicit conversion from Local.
    #[inline]
    pub unsafe fn new(other: Local_Array) -> Self {
        Self { base: Local_Array::new_Local_Array_ref(other, StackAllocated_0::do_not_check) }
    }
}

impl LocalUnchecked_Context {
    #[inline]
    pub unsafe fn new(other: Local_Context) -> Self {
        Self { base: Local_Context::new_Local_Context_ref(other, StackAllocated_0::do_not_check) }
    }
}

impl LocalUnchecked_Message {
    #[inline]
    pub unsafe fn new(other: Local_Message) -> Self {
        Self { base: Local_Message::new_Local_Message_ref(other, StackAllocated_0::do_not_check) }
    }
}

impl LocalUnchecked_Module {
    #[inline]
    pub unsafe fn new(other: Local_Module) -> Self {
        Self { base: Local_Module::new_Local_Module_ref(other, StackAllocated_0::do_not_check) }
    }
}

impl LocalUnchecked_Name {
    #[inline]
    pub unsafe fn new(other: Local_Name) -> Self {
        Self { base: Local_Name::new_Local_Name_ref(other, StackAllocated_0::do_not_check) }
    }
}

impl LocalUnchecked_Value {
    #[inline]
    pub unsafe fn new_Local_Value_ref(other: Local_Value) -> Self {
        Self { base: Local_Value::new_Local_Value_ref(other, StackAllocated_0::do_not_check) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalVector_Array {
    pub backing_: vector_LocalUnchecked_Array,
}

impl LocalVector_Array {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_LocalUnchecked_Array::dtor(&raw mut (*this).backing_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalVector_Context {
    pub backing_: vector_LocalUnchecked_Context,
}

impl rt::Destroy for LocalVector_Context {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalVector_Context) { LocalVector_Context::dtor(this) }
}

impl LocalVector_Context {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_LocalUnchecked_Context::dtor(&raw mut (*this).backing_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalVector_Message {
    pub backing_: vector_LocalUnchecked_Message,
}

impl rt::Destroy for LocalVector_Message {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalVector_Message) { LocalVector_Message::dtor(this) }
}

impl LocalVector_Message {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        vector_LocalUnchecked_Message::ctor(&raw mut (*this).backing_, &raw const (*p1).backing_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_LocalUnchecked_Message::dtor(&raw mut (*this).backing_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalVector_Module {
    pub backing_: vector_LocalUnchecked_Module,
}

impl rt::Destroy for LocalVector_Module {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalVector_Module) { LocalVector_Module::dtor(this) }
}

impl LocalVector_Module {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        vector_LocalUnchecked_Module::ctor(&raw mut (*this).backing_, &raw const (*p1).backing_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_LocalUnchecked_Module::dtor(&raw mut (*this).backing_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalVector_Name {
    pub backing_: vector_LocalUnchecked_Name,
}

impl rt::Destroy for LocalVector_Name {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalVector_Name) { LocalVector_Name::dtor(this) }
}

impl LocalVector_Name {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_LocalUnchecked_Name::dtor(&raw mut (*this).backing_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalVector_Object {
    pub backing_: vector_LocalUnchecked_Object,
}

impl rt::Destroy for LocalVector_Object {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalVector_Object) { LocalVector_Object::dtor(this) }
}

impl LocalVector_Object {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_LocalUnchecked_Object::dtor(&raw mut (*this).backing_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalVector_Value {
    pub backing_: vector_LocalUnchecked_Value,
}

impl rt::Destroy for LocalVector_Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalVector_Value) { LocalVector_Value::dtor(this) }
}

impl LocalVector_Value {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_LocalUnchecked_Value::dtor(&raw mut (*this).backing_); }
}

impl LocalVector_Array {
    #[inline]
    pub unsafe fn make_allocator(isolate: *mut Isolate) -> allocator_LocalUnchecked_Array {
        rt::zeroed!(allocator_LocalUnchecked_Array)
    }
}

impl LocalVector_Context {
    #[inline]
    pub unsafe fn make_allocator(isolate: *mut Isolate) -> allocator_LocalUnchecked_Context {
        rt::zeroed!(allocator_LocalUnchecked_Context)
    }
}

impl LocalVector_Message {
    #[inline]
    pub unsafe fn make_allocator(isolate: *mut Isolate) -> allocator_LocalUnchecked_Message {
        rt::zeroed!(allocator_LocalUnchecked_Message)
    }
}

impl LocalVector_Module {
    #[inline]
    pub unsafe fn make_allocator(isolate: *mut Isolate) -> allocator_LocalUnchecked_Module {
        rt::zeroed!(allocator_LocalUnchecked_Module)
    }
}

impl LocalVector_Name {
    #[inline]
    pub unsafe fn make_allocator(isolate: *mut Isolate) -> allocator_LocalUnchecked_Name {
        rt::zeroed!(allocator_LocalUnchecked_Name)
    }
}

impl LocalVector_Object {
    #[inline]
    pub unsafe fn make_allocator(isolate: *mut Isolate) -> allocator_LocalUnchecked_Object {
        rt::zeroed!(allocator_LocalUnchecked_Object)
    }
}

impl LocalVector_Value {
    #[inline]
    pub unsafe fn make_allocator(isolate: *mut Isolate) -> allocator_LocalUnchecked_Value {
        rt::zeroed!(allocator_LocalUnchecked_Value)
    }
}

impl LocalVector_Array {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        Self { backing_: vector_LocalUnchecked_Array::new(Self::make_allocator(isolate)) }
    }
}

impl LocalVector_Context {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        Self { backing_: vector_LocalUnchecked_Context::new(Self::make_allocator(isolate)) }
    }
}

impl LocalVector_Message {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        Self { backing_: vector_LocalUnchecked_Message::new(Self::make_allocator(isolate)) }
    }
}

impl LocalVector_Module {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        Self { backing_: vector_LocalUnchecked_Module::new(Self::make_allocator(isolate)) }
    }
}

impl LocalVector_Name {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        Self { backing_: vector_LocalUnchecked_Name::new(Self::make_allocator(isolate)) }
    }
}

impl LocalVector_Object {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        Self { backing_: vector_LocalUnchecked_Object::new(Self::make_allocator(isolate)) }
    }
}

impl LocalVector_Value {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        Self { backing_: vector_LocalUnchecked_Value::new(Self::make_allocator(isolate)) }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, n: usize) {
        vector_LocalUnchecked_Value::ctor(&raw mut (*this).backing_, n, Self::make_allocator(isolate));
    }
}

impl LocalVector_Array {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> WrappedIterator_6f49 {
        WrappedIterator_6f49::new(vector_LocalUnchecked_Array::begin(&raw mut (*this).backing_))
    }
}

impl LocalVector_Object {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> WrappedIterator_6d8a {
        WrappedIterator_6d8a::new(vector_LocalUnchecked_Object::begin(&raw mut (*this).backing_))
    }
}

impl LocalVector_Array {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> WrappedIterator_6f49 {
        WrappedIterator_6f49::new(vector_LocalUnchecked_Array::end(&raw mut (*this).backing_))
    }
}

impl LocalVector_Object {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> WrappedIterator_6d8a {
        WrappedIterator_6d8a::new(vector_LocalUnchecked_Object::end(&raw mut (*this).backing_))
    }
}

impl LocalVector_Array {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { vector_LocalUnchecked_Array::size(&raw const (*this).backing_) }
}

impl LocalVector_Context {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { vector_LocalUnchecked_Context::size(&raw const (*this).backing_) }
}

impl LocalVector_Message {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { vector_LocalUnchecked_Message::size(&raw const (*this).backing_) }
}

impl LocalVector_Name {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { vector_LocalUnchecked_Name::size(&raw const (*this).backing_) }
}

impl LocalVector_Value {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { vector_LocalUnchecked_Value::size(&raw const (*this).backing_) }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { vector_LocalUnchecked_Value::empty(&raw const (*this).backing_) }
}

impl LocalVector_Message {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, n: usize) {
        vector_LocalUnchecked_Message::reserve(&raw mut (*this).backing_, n);
    }
}

impl LocalVector_Module {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, n: usize) {
        vector_LocalUnchecked_Module::reserve(&raw mut (*this).backing_, n);
    }
}

impl LocalVector_Value {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, n: usize) {
        vector_LocalUnchecked_Value::reserve(&raw mut (*this).backing_, n);
    }
}

impl LocalVector_Message {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, n: usize) -> *mut Local_Message {
        vector_LocalUnchecked_Message::op_index(&raw mut (*this).backing_, n) as *mut Local_Message
    }
}

impl LocalVector_Value {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, n: usize) -> *mut Local_Value {
        vector_LocalUnchecked_Value::op_index(&raw mut (*this).backing_, n) as *mut Local_Value
    }
}

impl LocalVector_Context {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut Local_Context {
        vector_LocalUnchecked_Context::data(&raw mut (*this).backing_) as *mut Local_Context
    }
}

impl LocalVector_Name {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut Local_Name {
        vector_LocalUnchecked_Name::data(&raw mut (*this).backing_) as *mut Local_Name
    }
}

impl LocalVector_Value {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut Local_Value {
        vector_LocalUnchecked_Value::data(&raw mut (*this).backing_) as *mut Local_Value
    }
}

impl LocalVector_Array {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, x: Local_Array) {
        vector_LocalUnchecked_Array::push_back(&raw mut (*this).backing_, &mut LocalUnchecked_Array::new(x));
    }
}

impl LocalVector_Context {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, x: Local_Context) {
        vector_LocalUnchecked_Context::push_back(&raw mut (*this).backing_, &mut LocalUnchecked_Context::new(x));
    }
}

impl LocalVector_Message {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, x: Local_Message) {
        vector_LocalUnchecked_Message::push_back(&raw mut (*this).backing_, &mut LocalUnchecked_Message::new(x));
    }
}

impl LocalVector_Module {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, x: Local_Module) {
        vector_LocalUnchecked_Module::push_back(&raw mut (*this).backing_, &mut LocalUnchecked_Module::new(x));
    }
}

impl LocalVector_Name {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, x: Local_Name) {
        vector_LocalUnchecked_Name::push_back(&raw mut (*this).backing_, &mut LocalUnchecked_Name::new(x));
    }
}

impl LocalVector_Value {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, x: Local_Value) {
        vector_LocalUnchecked_Value::push_back(
            &raw mut (*this).backing_,
            &mut LocalUnchecked_Value::new_Local_Value_ref(x),
        );
    }
}

impl LocalVector_Array {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self) { vector_LocalUnchecked_Array::pop_back(&raw mut (*this).backing_); }
}

impl LocalVector_Value {
    #[inline]
    pub unsafe fn resize(this: *mut Self, n: usize) {
        vector_LocalUnchecked_Value::resize(&raw mut (*this).backing_, n);
    }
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
pub struct MaybeLocal_Array {
    pub local_: Local_Array,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeLocal_ArrayBuffer {
    pub local_: Local_ArrayBuffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeLocal_BigInt {
    pub local_: Local_BigInt,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeLocal_Context {
    pub local_: Local_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeLocal_Data {
    pub local_: Local_Data,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeLocal_Function {
    pub local_: Local_Function,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeLocal_Int32 {
    pub local_: Local_Int32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeLocal_Integer {
    pub local_: Local_Integer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeLocal_Map {
    pub local_: Local_Map,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeLocal_Message {
    pub local_: Local_Message,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeLocal_Module {
    pub local_: Local_Module,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeLocal_Number {
    pub local_: Local_Number,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeLocal_Numeric {
    pub local_: Local_Numeric,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeLocal_Object {
    pub local_: Local_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeLocal_ObjectTemplate {
    pub local_: Local_ObjectTemplate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeLocal_Primitive {
    pub local_: Local_Primitive,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeLocal_Resolver {
    pub local_: Local_Resolver,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeLocal_Promise {
    pub local_: Local_Promise,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeLocal_Proxy {
    pub local_: Local_Proxy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeLocal_RegExp {
    pub local_: Local_RegExp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_MaybeLocal_Script_d6e5f {
    pub local_: v8_Local_Script_c65f6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeLocal_Set {
    pub local_: Local_Set,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeLocal_SharedArrayBuffer {
    pub local_: Local_SharedArrayBuffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeLocal_String_ {
    pub local_: Local_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeLocal_Uint32 {
    pub local_: Local_Uint32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeLocal_UnboundScript {
    pub local_: Local_UnboundScript,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeLocal_Value {
    pub local_: Local_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeLocal_WasmModuleObject {
    pub local_: Local_WasmModuleObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_MaybeLocal_Script_4e315 {
    pub local_: v8_Local_Script_dacc5,
}

impl MaybeLocal_Array {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { local_: Local_Array::new() } }
}

impl MaybeLocal_ArrayBuffer {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { local_: Local_ArrayBuffer::new() } }
}

impl MaybeLocal_BigInt {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { local_: Local_BigInt::new() } }
}

impl MaybeLocal_Context {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { local_: Local_Context::new() } }
}

impl MaybeLocal_Data {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { local_: Local_Data::new() } }
}

impl MaybeLocal_Function {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { local_: Local_Function::new() } }
}

impl MaybeLocal_Map {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { local_: Local_Map::new() } }
}

impl MaybeLocal_Message {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { local_: Local_Message::new() } }
}

impl MaybeLocal_Module {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { local_: Local_Module::new() } }
}

impl MaybeLocal_Object {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { local_: Local_Object::new() } }
}

impl MaybeLocal_ObjectTemplate {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { local_: Local_ObjectTemplate::new() } }
}

impl MaybeLocal_Resolver {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { local_: Local_Resolver::new() } }
}

impl MaybeLocal_Promise {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { local_: Local_Promise::new() } }
}

impl MaybeLocal_Proxy {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { local_: Local_Proxy::new() } }
}

impl MaybeLocal_RegExp {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { local_: Local_RegExp::new() } }
}

impl v8_MaybeLocal_Script_d6e5f {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { local_: v8_Local_Script_c65f6::new() } }
}

impl MaybeLocal_Set {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { local_: Local_Set::new() } }
}

impl MaybeLocal_SharedArrayBuffer {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { local_: Local_SharedArrayBuffer::new() } }
}

impl MaybeLocal_String_ {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { local_: Local_String_::new() } }
}

impl MaybeLocal_Uint32 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { local_: Local_Uint32::new() } }
}

impl MaybeLocal_UnboundScript {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { local_: Local_UnboundScript::new() } }
}

impl MaybeLocal_Value {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { local_: Local_Value::new() } }
}

impl MaybeLocal_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { local_: Local_WasmModuleObject::new() } }
}

impl v8_MaybeLocal_Script_4e315 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { local_: v8_Local_Script_dacc5::new() } }
}

impl MaybeLocal_Array {
    // *
    // Implicitly construct MaybeLocal from Local.
    #[inline(always)]
    pub unsafe fn new_Array(that: Local_Array) -> Self { Self { local_: that } }
}

impl MaybeLocal_ArrayBuffer {
    #[inline(always)]
    pub unsafe fn new_ArrayBuffer(that: Local_ArrayBuffer) -> Self { Self { local_: that } }
}

impl MaybeLocal_BigInt {
    #[inline(always)]
    pub unsafe fn new_BigInt(that: Local_BigInt) -> Self { Self { local_: that } }
}

impl MaybeLocal_Context {
    #[inline(always)]
    pub unsafe fn new_Context(that: Local_Context) -> Self { Self { local_: that } }
}

impl MaybeLocal_Data {
    #[inline(always)]
    pub unsafe fn new_Data(that: Local_Data) -> Self { Self { local_: that } }
}

impl MaybeLocal_Function {
    #[inline(always)]
    pub unsafe fn new_Function(that: Local_Function) -> Self { Self { local_: that } }
}

impl MaybeLocal_Int32 {
    #[inline(always)]
    pub unsafe fn new_Int32(that: Local_Int32) -> Self { Self { local_: that } }
}

impl MaybeLocal_Integer {
    #[inline(always)]
    pub unsafe fn new_Integer(that: Local_Integer) -> Self { Self { local_: that } }
}

impl MaybeLocal_Map {
    #[inline(always)]
    pub unsafe fn new_Map(that: Local_Map) -> Self { Self { local_: that } }
}

impl MaybeLocal_Message {
    #[inline(always)]
    pub unsafe fn new_Message(that: Local_Message) -> Self { Self { local_: that } }
}

impl MaybeLocal_Module {
    #[inline(always)]
    pub unsafe fn new_Module(that: Local_Module) -> Self { Self { local_: that } }
}

impl MaybeLocal_Number {
    #[inline(always)]
    pub unsafe fn new_Number(that: Local_Number) -> Self { Self { local_: that } }
}

impl MaybeLocal_Numeric {
    #[inline(always)]
    pub unsafe fn new_Numeric(that: Local_Numeric) -> Self { Self { local_: that } }
}

impl MaybeLocal_Object {
    #[inline(always)]
    pub unsafe fn new_Object(that: Local_Object) -> Self { Self { local_: that } }
}

impl MaybeLocal_ObjectTemplate {
    #[inline(always)]
    pub unsafe fn new_ObjectTemplate(that: Local_ObjectTemplate) -> Self { Self { local_: that } }
}

impl MaybeLocal_Primitive {
    #[inline(always)]
    pub unsafe fn new_Primitive(that: Local_Primitive) -> Self { Self { local_: that } }
}

impl MaybeLocal_Resolver {
    #[inline(always)]
    pub unsafe fn new_Resolver(that: Local_Resolver) -> Self { Self { local_: that } }
}

impl MaybeLocal_Promise {
    #[inline(always)]
    pub unsafe fn new_Promise(that: Local_Promise) -> Self { Self { local_: that } }
}

impl MaybeLocal_Proxy {
    #[inline(always)]
    pub unsafe fn new_Proxy(that: Local_Proxy) -> Self { Self { local_: that } }
}

impl MaybeLocal_RegExp {
    #[inline(always)]
    pub unsafe fn new_RegExp(that: Local_RegExp) -> Self { Self { local_: that } }
}

impl v8_MaybeLocal_Script_d6e5f {
    #[inline(always)]
    pub unsafe fn new_Script(that: v8_Local_Script_c65f6) -> Self { Self { local_: that } }
}

impl MaybeLocal_Set {
    #[inline(always)]
    pub unsafe fn new_Set(that: Local_Set) -> Self { Self { local_: that } }
}

impl MaybeLocal_SharedArrayBuffer {
    #[inline(always)]
    pub unsafe fn new_SharedArrayBuffer(that: Local_SharedArrayBuffer) -> Self { Self { local_: that } }
}

impl MaybeLocal_String_ {
    #[inline(always)]
    pub unsafe fn new_String_(that: Local_String_) -> Self { Self { local_: that } }
}

impl MaybeLocal_Uint32 {
    #[inline(always)]
    pub unsafe fn new_Uint32(that: Local_Uint32) -> Self { Self { local_: that } }
}

impl MaybeLocal_UnboundScript {
    #[inline(always)]
    pub unsafe fn new_UnboundScript(that: Local_UnboundScript) -> Self { Self { local_: that } }
}

impl MaybeLocal_Value {
    #[inline(always)]
    pub unsafe fn new_Array(that: Local_Array) -> Self { Self { local_: Local_Value::new_Array(that) } }

    #[inline(always)]
    pub unsafe fn new_Number(that: Local_Number) -> Self { Self { local_: Local_Value::new_Number(that) } }

    #[inline(always)]
    pub unsafe fn new_Object(that: Local_Object) -> Self { Self { local_: Local_Value::new_Object(that) } }

    #[inline(always)]
    pub unsafe fn new_Primitive(that: Local_Primitive) -> Self { Self { local_: Local_Value::new_Primitive(that) } }

    #[inline(always)]
    pub unsafe fn new_Value(that: Local_Value) -> Self { Self { local_: that } }
}

impl MaybeLocal_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn new_WasmModuleObject(that: Local_WasmModuleObject) -> Self { Self { local_: that } }
}

impl v8_MaybeLocal_Script_4e315 {
    #[inline(always)]
    pub unsafe fn new_Script(that: v8_Local_Script_dacc5) -> Self { Self { local_: that } }
}

impl MaybeLocal_Value {
    // *
    // Implicitly up-cast MaybeLocal<S> to MaybeLocal<T> if T is a base of S.
    #[inline(always)]
    pub unsafe fn new_Object_MaybeLocal_Object(that: MaybeLocal_Object) -> Self {
        Self { local_: Local_Value::new_Object(that.local_) }
    }

    #[inline(always)]
    pub unsafe fn new_Promise_MaybeLocal_Promise(that: MaybeLocal_Promise) -> Self {
        Self { local_: Local_Value::new_Promise(that.local_) }
    }
}

impl MaybeLocal_Array {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.local_.base.base.IsEmpty() }
}

impl MaybeLocal_BigInt {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.local_.base.base.IsEmpty() }
}

impl MaybeLocal_Context {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.local_.base.base.IsEmpty() }
}

impl MaybeLocal_Function {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.local_.base.base.IsEmpty() }
}

impl MaybeLocal_Int32 {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.local_.base.base.IsEmpty() }
}

impl MaybeLocal_Integer {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.local_.base.base.IsEmpty() }
}

impl MaybeLocal_Map {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.local_.base.base.IsEmpty() }
}

impl MaybeLocal_Message {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.local_.base.base.IsEmpty() }
}

impl MaybeLocal_Module {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.local_.base.base.IsEmpty() }
}

impl MaybeLocal_Number {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.local_.base.base.IsEmpty() }
}

impl MaybeLocal_Numeric {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.local_.base.base.IsEmpty() }
}

impl MaybeLocal_Object {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.local_.base.base.IsEmpty() }
}

impl MaybeLocal_ObjectTemplate {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.local_.base.base.IsEmpty() }
}

impl MaybeLocal_Primitive {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.local_.base.base.IsEmpty() }
}

impl MaybeLocal_Resolver {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.local_.base.base.IsEmpty() }
}

impl MaybeLocal_Promise {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.local_.base.base.IsEmpty() }
}

impl MaybeLocal_Proxy {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.local_.base.base.IsEmpty() }
}

impl MaybeLocal_RegExp {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.local_.base.base.IsEmpty() }
}

impl v8_MaybeLocal_Script_d6e5f {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.local_.base.base.IsEmpty() }
}

impl MaybeLocal_Set {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.local_.base.base.IsEmpty() }
}

impl MaybeLocal_SharedArrayBuffer {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.local_.base.base.IsEmpty() }
}

impl MaybeLocal_String_ {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.local_.base.base.IsEmpty() }
}

impl MaybeLocal_Uint32 {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.local_.base.base.IsEmpty() }
}

impl MaybeLocal_UnboundScript {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.local_.base.base.IsEmpty() }
}

impl MaybeLocal_Value {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.local_.base.base.IsEmpty() }
}

impl MaybeLocal_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.local_.base.base.IsEmpty() }
}

impl v8_MaybeLocal_Script_4e315 {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.local_.base.base.IsEmpty() }
}

impl MaybeLocal_Array {
    // *
    // Converts this MaybeLocal<> to a Local<>. If this MaybeLocal<> is empty,
    // |false| is returned and |out| is assigned with nullptr.
    #[inline(always)]
    pub unsafe fn ToLocal_Array(this: *const Self, out: *mut Local_Array) -> bool {
        *out = (*this).local_;
        !(*this).IsEmpty()
    }
}

impl MaybeLocal_BigInt {
    #[inline(always)]
    pub unsafe fn ToLocal_BigInt(this: *const Self, out: *mut Local_BigInt) -> bool {
        *out = (*this).local_;
        !(*this).IsEmpty()
    }
}

impl MaybeLocal_Context {
    #[inline(always)]
    pub unsafe fn ToLocal_Context(this: *const Self, out: *mut Local_Context) -> bool {
        *out = (*this).local_;
        !(*this).IsEmpty()
    }
}

impl MaybeLocal_Function {
    #[inline(always)]
    pub unsafe fn ToLocal_Function(this: *const Self, out: *mut Local_Function) -> bool {
        *out = (*this).local_;
        !(*this).IsEmpty()
    }

    #[inline(always)]
    pub unsafe fn ToLocal_Value(this: *const Self, out: *mut Local_Value) -> bool {
        *out = Local_Value::new_Function((*this).local_);
        !(*this).IsEmpty()
    }
}

impl MaybeLocal_Int32 {
    #[inline(always)]
    pub unsafe fn ToLocal_Int32(this: *const Self, out: *mut Local_Int32) -> bool {
        *out = (*this).local_;
        !(*this).IsEmpty()
    }
}

impl MaybeLocal_Integer {
    #[inline(always)]
    pub unsafe fn ToLocal_Integer(this: *const Self, out: *mut Local_Integer) -> bool {
        *out = (*this).local_;
        !(*this).IsEmpty()
    }
}

impl MaybeLocal_Map {
    #[inline(always)]
    pub unsafe fn ToLocal_Map(this: *const Self, out: *mut Local_Map) -> bool {
        *out = (*this).local_;
        !(*this).IsEmpty()
    }
}

impl MaybeLocal_Message {
    #[inline(always)]
    pub unsafe fn ToLocal_Message(this: *const Self, out: *mut Local_Message) -> bool {
        *out = (*this).local_;
        !(*this).IsEmpty()
    }
}

impl MaybeLocal_Module {
    #[inline(always)]
    pub unsafe fn ToLocal_Module(this: *const Self, out: *mut Local_Module) -> bool {
        *out = (*this).local_;
        !(*this).IsEmpty()
    }
}

impl MaybeLocal_Number {
    #[inline(always)]
    pub unsafe fn ToLocal_Number(this: *const Self, out: *mut Local_Number) -> bool {
        *out = (*this).local_;
        !(*this).IsEmpty()
    }
}

impl MaybeLocal_Numeric {
    #[inline(always)]
    pub unsafe fn ToLocal_Numeric(this: *const Self, out: *mut Local_Numeric) -> bool {
        *out = (*this).local_;
        !(*this).IsEmpty()
    }
}

impl MaybeLocal_Object {
    #[inline(always)]
    pub unsafe fn ToLocal_Object(this: *const Self, out: *mut Local_Object) -> bool {
        *out = (*this).local_;
        !(*this).IsEmpty()
    }
}

impl MaybeLocal_Primitive {
    #[inline(always)]
    pub unsafe fn ToLocal_Primitive(this: *const Self, out: *mut Local_Primitive) -> bool {
        *out = (*this).local_;
        !(*this).IsEmpty()
    }
}

impl MaybeLocal_Resolver {
    #[inline(always)]
    pub unsafe fn ToLocal_Resolver(this: *const Self, out: *mut Local_Resolver) -> bool {
        *out = (*this).local_;
        !(*this).IsEmpty()
    }
}

impl MaybeLocal_Promise {
    #[inline(always)]
    pub unsafe fn ToLocal_Promise(this: *const Self, out: *mut Local_Promise) -> bool {
        *out = (*this).local_;
        !(*this).IsEmpty()
    }

    #[inline(always)]
    pub unsafe fn ToLocal_Value(this: *const Self, out: *mut Local_Value) -> bool {
        *out = Local_Value::new_Promise((*this).local_);
        !(*this).IsEmpty()
    }
}

impl MaybeLocal_Proxy {
    #[inline(always)]
    pub unsafe fn ToLocal_Proxy(this: *const Self, out: *mut Local_Proxy) -> bool {
        *out = (*this).local_;
        !(*this).IsEmpty()
    }
}

impl MaybeLocal_RegExp {
    #[inline(always)]
    pub unsafe fn ToLocal_RegExp(this: *const Self, out: *mut Local_RegExp) -> bool {
        *out = (*this).local_;
        !(*this).IsEmpty()
    }
}

impl v8_MaybeLocal_Script_d6e5f {
    #[inline(always)]
    pub unsafe fn ToLocal_Script(this: *const Self, out: *mut v8_Local_Script_c65f6) -> bool {
        *out = (*this).local_;
        !(*this).IsEmpty()
    }
}

impl MaybeLocal_Set {
    #[inline(always)]
    pub unsafe fn ToLocal_Set(this: *const Self, out: *mut Local_Set) -> bool {
        *out = (*this).local_;
        !(*this).IsEmpty()
    }
}

impl MaybeLocal_SharedArrayBuffer {
    #[inline(always)]
    pub unsafe fn ToLocal_SharedArrayBuffer(this: *const Self, out: *mut Local_SharedArrayBuffer) -> bool {
        *out = (*this).local_;
        !(*this).IsEmpty()
    }
}

impl MaybeLocal_String_ {
    #[inline(always)]
    pub unsafe fn ToLocal_String_(this: *const Self, out: *mut Local_String_) -> bool {
        *out = (*this).local_;
        !(*this).IsEmpty()
    }
}

impl MaybeLocal_Uint32 {
    #[inline(always)]
    pub unsafe fn ToLocal_Uint32(this: *const Self, out: *mut Local_Uint32) -> bool {
        *out = (*this).local_;
        !(*this).IsEmpty()
    }
}

impl MaybeLocal_UnboundScript {
    #[inline(always)]
    pub unsafe fn ToLocal_UnboundScript(this: *const Self, out: *mut Local_UnboundScript) -> bool {
        *out = (*this).local_;
        !(*this).IsEmpty()
    }
}

impl MaybeLocal_Value {
    #[inline(always)]
    pub unsafe fn ToLocal_Value(this: *const Self, out: *mut Local_Value) -> bool {
        *out = (*this).local_;
        !(*this).IsEmpty()
    }
}

impl MaybeLocal_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn ToLocal_Value(this: *const Self, out: *mut Local_Value) -> bool {
        *out = Local_Value::new_WasmModuleObject((*this).local_);
        !(*this).IsEmpty()
    }
}

impl v8_MaybeLocal_Script_4e315 {
    #[inline(always)]
    pub unsafe fn ToLocal_Script(this: *const Self, out: *mut v8_Local_Script_dacc5) -> bool {
        *out = (*this).local_;
        !(*this).IsEmpty()
    }
}

impl MaybeLocal_Context {
    #[inline(always)]
    pub unsafe fn ToLocalChecked(this: *mut Self) -> Local_Context {
        if (*this).IsEmpty() {
            ToLocalEmpty();
        }
        (*this).local_
    }
}

impl MaybeLocal_Function {
    #[inline(always)]
    pub unsafe fn ToLocalChecked(this: *mut Self) -> Local_Function {
        if (*this).IsEmpty() {
            ToLocalEmpty();
        }
        (*this).local_
    }
}

impl MaybeLocal_Number {
    #[inline(always)]
    pub unsafe fn ToLocalChecked(this: *mut Self) -> Local_Number {
        if (*this).IsEmpty() {
            ToLocalEmpty();
        }
        (*this).local_
    }
}

impl MaybeLocal_Object {
    #[inline(always)]
    pub unsafe fn ToLocalChecked(this: *mut Self) -> Local_Object {
        if (*this).IsEmpty() {
            ToLocalEmpty();
        }
        (*this).local_
    }
}

impl MaybeLocal_ObjectTemplate {
    #[inline(always)]
    pub unsafe fn ToLocalChecked(this: *mut Self) -> Local_ObjectTemplate {
        if (*this).IsEmpty() {
            ToLocalEmpty();
        }
        (*this).local_
    }
}

impl MaybeLocal_Resolver {
    #[inline(always)]
    pub unsafe fn ToLocalChecked(this: *mut Self) -> Local_Resolver {
        if (*this).IsEmpty() {
            ToLocalEmpty();
        }
        (*this).local_
    }
}

impl v8_MaybeLocal_Script_d6e5f {
    #[inline(always)]
    pub unsafe fn ToLocalChecked(this: *mut Self) -> v8_Local_Script_c65f6 {
        if (*this).IsEmpty() {
            ToLocalEmpty();
        }
        (*this).local_
    }
}

impl MaybeLocal_String_ {
    #[inline(always)]
    pub unsafe fn ToLocalChecked(this: *mut Self) -> Local_String_ {
        if (*this).IsEmpty() {
            ToLocalEmpty();
        }
        (*this).local_
    }
}

impl MaybeLocal_Value {
    #[inline(always)]
    pub unsafe fn ToLocalChecked(this: *mut Self) -> Local_Value {
        if (*this).IsEmpty() {
            ToLocalEmpty();
        }
        (*this).local_
    }
}

impl MaybeLocal_String_ {
    // *
    // Converts this MaybeLocal<> to a Local<>, using a default value if this
    // MaybeLocal<> is empty.
    #[inline(always)]
    pub unsafe fn FromMaybe_String_(self, default_value: Local_String_) -> Local_String_ {
        if self.IsEmpty() { default_value } else { self.local_ }
    }
}

impl MaybeLocal_Value {
    #[inline(always)]
    pub unsafe fn FromMaybe_Value(self, default_value: Local_Value) -> Local_Value {
        if self.IsEmpty() { default_value } else { self.local_ }
    }
}

impl MaybeLocal_Int32 {
    // *
    // Cast a handle to a subclass, e.g. MaybeLocal<Value> to MaybeLocal<Object>.
    // This is only valid if the handle actually refers to a value of the target
    // type or if the handle is empty.
    #[inline(always)]
    pub unsafe fn Cast_Value(that: MaybeLocal_Value) -> Self { Self::new_Int32(Local_Int32::Cast_Value(that.local_)) }
}

impl MaybeLocal_Integer {
    #[inline(always)]
    pub unsafe fn Cast_Value(that: MaybeLocal_Value) -> Self {
        Self::new_Integer(Local_Integer::Cast_Value(that.local_))
    }
}

impl MaybeLocal_Number {
    #[inline(always)]
    pub unsafe fn Cast_Value(that: MaybeLocal_Value) -> Self { Self::new_Number(Local_Number::Cast_Value(that.local_)) }
}

impl MaybeLocal_Numeric {
    #[inline(always)]
    pub unsafe fn Cast_Value(that: MaybeLocal_Value) -> Self {
        Self::new_Numeric(Local_Numeric::Cast_Value(that.local_))
    }
}

impl MaybeLocal_Primitive {
    #[inline(always)]
    pub unsafe fn Cast_Value(that: MaybeLocal_Value) -> Self {
        Self::new_Primitive(Local_Primitive::Cast_Value(that.local_))
    }
}

impl MaybeLocal_Uint32 {
    #[inline(always)]
    pub unsafe fn Cast_Value(that: MaybeLocal_Value) -> Self { Self::new_Uint32(Local_Uint32::Cast_Value(that.local_)) }
}

impl MaybeLocal_Value {
    // *
    // Calling this is equivalent to MaybeLocal<S>::Cast().
    // In particular, this is only valid if the handle actually refers to a value
    // of the target type or if the handle is empty.
    #[inline(always)]
    pub unsafe fn As_Int32(self) -> MaybeLocal_Int32 { MaybeLocal_Int32::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_Integer(self) -> MaybeLocal_Integer { MaybeLocal_Integer::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_Number(self) -> MaybeLocal_Number { MaybeLocal_Number::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_Numeric(self) -> MaybeLocal_Numeric { MaybeLocal_Numeric::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_Primitive(self) -> MaybeLocal_Primitive { MaybeLocal_Primitive::Cast_Value(self) }

    #[inline(always)]
    pub unsafe fn As_Uint32(self) -> MaybeLocal_Uint32 { MaybeLocal_Uint32::Cast_Value(self) }
}

// *
// A HandleScope which first allocates a handle in the current scope
// which will be later filled with the escape value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapableHandleScopeBase {
    pub base: HandleScope,
    pub escape_slot_: *mut usize,
}

impl EscapableHandleScopeBase {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) { HandleScope::dtor(this as *mut HandleScope); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapableHandleScope {
    pub base: EscapableHandleScopeBase,
}

impl rt::Destroy for EscapableHandleScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut EscapableHandleScope) { EscapableHandleScope::dtor(this) }
}

impl EscapableHandleScope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        EscapableHandleScopeBase::ctor(this as *mut EscapableHandleScopeBase, isolate);
    }

    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) { EscapableHandleScopeBase::dtor(this as *mut EscapableHandleScopeBase); }

    #[inline(always)]
    pub unsafe fn Escape_Context(this: *mut Self, mut value: Local_Context) -> Local_Context {
        if value.base.base.IsEmpty() {
            return value;
        }
        Local_Context::FromSlot(EscapableHandleScopeBase::EscapeSlot(
            this as *mut EscapableHandleScopeBase,
            *IndirectHandleBase::slot(&raw mut value.base.base),
        ))
    }

    #[inline(always)]
    pub unsafe fn Escape_Object(this: *mut Self, mut value: Local_Object) -> Local_Object {
        if value.base.base.IsEmpty() {
            return value;
        }
        Local_Object::FromSlot(EscapableHandleScopeBase::EscapeSlot(
            this as *mut EscapableHandleScopeBase,
            *IndirectHandleBase::slot(&raw mut value.base.base),
        ))
    }

    #[inline(always)]
    pub unsafe fn Escape_ObjectTemplate(this: *mut Self, mut value: Local_ObjectTemplate) -> Local_ObjectTemplate {
        if value.base.base.IsEmpty() {
            return value;
        }
        Local_ObjectTemplate::FromSlot(EscapableHandleScopeBase::EscapeSlot(
            this as *mut EscapableHandleScopeBase,
            *IndirectHandleBase::slot(&raw mut value.base.base),
        ))
    }

    #[inline(always)]
    pub unsafe fn Escape_Value(this: *mut Self, mut value: Local_Value) -> Local_Value {
        if value.base.base.IsEmpty() {
            return value;
        }
        Local_Value::FromSlot(EscapableHandleScopeBase::EscapeSlot(
            this as *mut EscapableHandleScopeBase,
            *IndirectHandleBase::slot(&raw mut value.base.base),
        ))
    }
}

// *
// A SealHandleScope acts like a handle scope in which no handle allocations
// are allowed. It can be useful for debugging handle leaks.
// Handles can be allocated within inner normal HandleScopes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SealHandleScope {
    pub i_isolate_: *mut crate::src::execution::isolate::Isolate,
    pub prev_limit_: *mut usize,
    pub prev_sealed_level_: i32,
}

impl rt::Destroy for SealHandleScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SealHandleScope) { SealHandleScope::dtor(this) }
}
