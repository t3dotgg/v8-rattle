// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-persistent-handle.h

use crate::include::v8_array_buffer::{ArrayBuffer, SharedArrayBuffer};
use crate::include::v8_context::Context;
use crate::include::v8_data::FixedArray;
use crate::include::v8_function::Function;
use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_internal::{HandleHelper, Internals, ValueHelper};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    Local_ArrayBuffer, Local_Context, Local_EphemeronTable, Local_FixedArray, Local_Function, Local_FunctionTemplate,
    Local_Module, Local_Object, Local_ObjectTemplate, Local_Private, Local_Promise, Local_RegExp, Local_Resolver,
    Local_ScriptSource, Local_String_, Local_Value, Local_WasmMemoryObject, v8_Local_Script_c65f6,
    v8_Local_Script_dacc5,
};
use crate::include::v8_message::Message;
use crate::include::v8_object::{Object, Private};
use crate::include::v8_primitive::String_;
use crate::include::v8_promise::{Promise, Promise_Resolver};
use crate::include::v8_regexp::RegExp;
use crate::include::v8_script::{Module, Script};
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate};
use crate::include::v8_value::Value;
use crate::include::v8_wasm::{WasmMemoryObject, WasmModuleObject};
use crate::include::v8_weak_callback_info::{
    WeakCallbackInfo_Sample, WeakCallbackInfo_ScriptData, WeakCallbackInfo_V8DebuggerScript,
    WeakCallbackInfo_WeakCallbackData, WeakCallbackInfo_isize, WeakCallbackInfo_void, WeakCallbackType,
};
use crate::src::api::api::{
    AnnotateStrongRetainer, ClearWeak, DisposeGlobal, GlobalizeReference, MakeWeak, MakeWeak_usize_ptr,
    MoveGlobalReference,
};
use crate::src::debug::debug_interface::{EphemeronTable, ScriptSource};
use crate::src::inspector::inspected_context::InspectedContext_WeakCallbackData;
use crate::src::inspector::v8_debugger_script::V8DebuggerScript;
use crate::src::profiler::allocation_tracker::AllocationTracker_ScriptData;
use crate::src::profiler::sampling_heap_profiler::SamplingHeapProfiler_Sample;

// *
// An object reference that is independent of any handle scope.  Where
// a Local handle only lives as long as the HandleScope in which it was
// allocated, a PersistentBase handle remains valid until it is explicitly
// disposed using Reset().
//
// A persistent handle contains a reference to a storage cell within
// the V8 engine which holds an object value and which is updated by
// the garbage collector whenever the object is moved.  A new storage
// cell can be created using the constructor or PersistentBase::Reset and
// existing handles can be disposed using PersistentBase::Reset.
//
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentBase_ArrayBuffer {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentBase_Context {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentBase_FixedArray {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentBase_Function {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentBase_FunctionTemplate {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentBase_Message {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentBase_Module {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentBase_Object {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentBase_ObjectTemplate {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentBase_Private {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentBase_Resolver {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentBase_Promise {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentBase_RegExp {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_PersistentBase_Script_834a7 {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentBase_SharedArrayBuffer {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentBase_String_ {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentBase_Value {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentBase_WasmMemoryObject {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentBase_WasmModuleObject {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentBase_EphemeronTable {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_PersistentBase_Script_92194 {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentBase_ScriptSource {
    pub base: IndirectHandleBase,
}

impl PersistentBase_Context {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local_Context {
        Local_Context::New_PersistentBase_Context_ref(isolate, this)
    }
}

impl PersistentBase_FixedArray {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local_FixedArray {
        Local_FixedArray::New_PersistentBase_FixedArray_ref(isolate, this)
    }
}

impl PersistentBase_Function {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local_Function {
        Local_Function::New_PersistentBase_Function_ref(isolate, this)
    }
}

impl PersistentBase_FunctionTemplate {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local_FunctionTemplate {
        Local_FunctionTemplate::New_PersistentBase_FunctionTemplate_ref(isolate, this)
    }
}

impl PersistentBase_Module {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local_Module {
        Local_Module::New_PersistentBase_Module_ref(isolate, this)
    }
}

impl PersistentBase_Object {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local_Object {
        Local_Object::New_PersistentBase_Object_ref(isolate, this)
    }
}

impl PersistentBase_ObjectTemplate {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local_ObjectTemplate {
        Local_ObjectTemplate::New_PersistentBase_ObjectTemplate_ref(isolate, this)
    }
}

impl PersistentBase_Private {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local_Private {
        Local_Private::New_PersistentBase_Private_ref(isolate, this)
    }
}

impl PersistentBase_Resolver {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local_Resolver {
        Local_Resolver::New_PersistentBase_Resolver_ref(isolate, this)
    }
}

impl PersistentBase_Promise {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local_Promise {
        Local_Promise::New_PersistentBase_Promise_ref(isolate, this)
    }
}

impl PersistentBase_RegExp {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local_RegExp {
        Local_RegExp::New_PersistentBase_RegExp_ref(isolate, this)
    }
}

impl v8_PersistentBase_Script_834a7 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> v8_Local_Script_c65f6 {
        v8_Local_Script_c65f6::New_PersistentBase_Script_ref(isolate, this)
    }
}

impl PersistentBase_String_ {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local_String_ {
        Local_String_::New_PersistentBase_String__ref(isolate, this)
    }
}

impl PersistentBase_Value {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local_Value {
        Local_Value::New_PersistentBase_Value_ref(isolate, this)
    }
}

impl PersistentBase_WasmMemoryObject {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local_WasmMemoryObject {
        Local_WasmMemoryObject::New_PersistentBase_WasmMemoryObject_ref(isolate, this)
    }
}

impl PersistentBase_EphemeronTable {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local_EphemeronTable {
        Local_EphemeronTable::New_PersistentBase_EphemeronTable_ref(isolate, this)
    }
}

impl v8_PersistentBase_Script_92194 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> v8_Local_Script_dacc5 {
        v8_Local_Script_dacc5::New_PersistentBase_Script_ref(isolate, this)
    }
}

impl PersistentBase_ScriptSource {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local_ScriptSource {
        Local_ScriptSource::New_PersistentBase_ScriptSource_ref(isolate, this)
    }
}

impl PersistentBase_Context {
    #[inline(always)]
    pub unsafe fn op_eq_Context(this: *const Self, that: *const Local_Context) -> bool {
        HandleHelper::EqualHandles_a223(this, that)
    }

    #[inline(always)]
    pub unsafe fn op_ne_Context(this: *const Self, that: *const Local_Context) -> bool {
        !Self::op_eq_Context(this, that)
    }

    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl PersistentBase_FixedArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl PersistentBase_Function {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl PersistentBase_FunctionTemplate {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl PersistentBase_Module {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl PersistentBase_Object {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl PersistentBase_ObjectTemplate {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl PersistentBase_Private {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl PersistentBase_Resolver {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl PersistentBase_Promise {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl PersistentBase_RegExp {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl PersistentBase_String_ {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl PersistentBase_Value {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl PersistentBase_WasmMemoryObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl PersistentBase_EphemeronTable {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl v8_PersistentBase_Script_92194 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl PersistentBase_ScriptSource {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl PersistentBase_ArrayBuffer {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl PersistentBase_Context {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl PersistentBase_Function {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl PersistentBase_Module {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl PersistentBase_Object {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl PersistentBase_Resolver {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl PersistentBase_Promise {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl v8_PersistentBase_Script_834a7 {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl PersistentBase_String_ {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl PersistentBase_Value {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl v8_PersistentBase_Script_92194 {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

// *
// Default traits for Persistent. This class does not allow
// use of the copy constructor or assignment operator.
// At present kResetInDestructor is not set, but that will change in a future
// version.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonCopyablePersistentTraits_Context {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonCopyablePersistentTraits_ObjectTemplate {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonCopyablePersistentTraits_Resolver {
    pub _empty: u8,
}

impl NonCopyablePersistentTraits_Context {
    pub const kResetInDestructor: bool = false;
}

impl NonCopyablePersistentTraits_ObjectTemplate {
    pub const kResetInDestructor: bool = false;
}

impl NonCopyablePersistentTraits_Resolver {
    pub const kResetInDestructor: bool = false;
}

// *
// A PersistentBase which allows copy and assignment.
//
// Copy, assignment and destructor behavior is controlled by the traits
// class M.
//
// CAVEAT: Persistent objects do not have proper destruction behavior by default
// and as such will leak the object without explicit clear. Consider using
// `v8::Global` instead which has proper destruction and move semantics.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Persistent_Context {
    pub base: PersistentBase_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Persistent_ObjectTemplate {
    pub base: PersistentBase_ObjectTemplate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Persistent_Resolver {
    pub base: PersistentBase_Resolver,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Persistent_Value {
    pub base: PersistentBase_Value,
}

impl Persistent_Context {
    // *
    // Construct a Persistent from a Local with automatic up casting.
    // When the Local is non-empty, a new storage cell is created
    // pointing to the same object, and no flags are set.
    #[inline(always)]
    pub unsafe fn new_Context(isolate: *mut Isolate, that: Local_Context) -> Self {
        Self {
            base: PersistentBase_Context::new_usize_ptr(PersistentBase_Context::New(
                isolate,
                IndirectHandleBase::value_Context_0(&raw const that.base.base),
            )),
        }
    }
}

impl Persistent_Resolver {
    #[inline(always)]
    pub unsafe fn new_Resolver(isolate: *mut Isolate, that: Local_Resolver) -> Self {
        Self {
            base: PersistentBase_Resolver::new_usize_ptr(PersistentBase_Resolver::New(
                isolate,
                IndirectHandleBase::value_Resolver_0(&raw const that.base.base),
            )),
        }
    }
}

impl Persistent_Context {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        if NonCopyablePersistentTraits_Context::kResetInDestructor {
            PersistentBase_Context::Reset(this as *mut PersistentBase_Context);
        }
    }
}

impl Persistent_ObjectTemplate {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        if NonCopyablePersistentTraits_ObjectTemplate::kResetInDestructor {
            PersistentBase_ObjectTemplate::Reset(this as *mut PersistentBase_ObjectTemplate);
        }
    }
}

impl Persistent_Resolver {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        if NonCopyablePersistentTraits_Resolver::kResetInDestructor {
            PersistentBase_Resolver::Reset(this as *mut PersistentBase_Resolver);
        }
    }
}

// *
// A PersistentBase which has move semantics.
//
// Note: Persistent class hierarchy is subject to future changes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Global_ArrayBuffer {
    pub base: PersistentBase_ArrayBuffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Global_Context {
    pub base: PersistentBase_Context,
}

impl rt::Destroy for Global_Context {
    #[inline(always)]
    unsafe fn destroy(this: *mut Global_Context) { Global_Context::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Global_FixedArray {
    pub base: PersistentBase_FixedArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Global_Function {
    pub base: PersistentBase_Function,
}

impl rt::Destroy for Global_Function {
    #[inline(always)]
    unsafe fn destroy(this: *mut Global_Function) { Global_Function::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Global_FunctionTemplate {
    pub base: PersistentBase_FunctionTemplate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Global_Module {
    pub base: PersistentBase_Module,
}

impl rt::Destroy for Global_Module {
    #[inline(always)]
    unsafe fn destroy(this: *mut Global_Module) { Global_Module::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Global_Object {
    pub base: PersistentBase_Object,
}

impl rt::Destroy for Global_Object {
    #[inline(always)]
    unsafe fn destroy(this: *mut Global_Object) { Global_Object::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Global_ObjectTemplate {
    pub base: PersistentBase_ObjectTemplate,
}

impl rt::Destroy for Global_ObjectTemplate {
    #[inline(always)]
    unsafe fn destroy(this: *mut Global_ObjectTemplate) { Global_ObjectTemplate::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Global_Resolver {
    pub base: PersistentBase_Resolver,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Global_Promise {
    pub base: PersistentBase_Promise,
}

impl rt::Destroy for Global_Promise {
    #[inline(always)]
    unsafe fn destroy(this: *mut Global_Promise) { Global_Promise::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Global_RegExp {
    pub base: PersistentBase_RegExp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_Global_Script_b5d96 {
    pub base: v8_PersistentBase_Script_834a7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Global_SharedArrayBuffer {
    pub base: PersistentBase_SharedArrayBuffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Global_String_ {
    pub base: PersistentBase_String_,
}

impl rt::Destroy for Global_String_ {
    #[inline(always)]
    unsafe fn destroy(this: *mut Global_String_) { Global_String_::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Global_Value {
    pub base: PersistentBase_Value,
}

impl rt::Destroy for Global_Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut Global_Value) { Global_Value::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Global_WasmMemoryObject {
    pub base: PersistentBase_WasmMemoryObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Global_WasmModuleObject {
    pub base: PersistentBase_WasmModuleObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Global_EphemeronTable {
    pub base: PersistentBase_EphemeronTable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_Global_Script_12db9 {
    pub base: v8_PersistentBase_Script_92194,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Global_ScriptSource {
    pub base: PersistentBase_ScriptSource,
}

impl Global_Context {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: PersistentBase_Context::new() } }
}

impl Global_FixedArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: PersistentBase_FixedArray::new() } }
}

impl Global_Function {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: PersistentBase_Function::new() } }
}

impl Global_FunctionTemplate {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: PersistentBase_FunctionTemplate::new() } }
}

impl Global_Module {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: PersistentBase_Module::new() } }
}

impl Global_Object {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: PersistentBase_Object::new() } }
}

impl Global_ObjectTemplate {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: PersistentBase_ObjectTemplate::new() } }
}

impl Global_Resolver {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: PersistentBase_Resolver::new() } }
}

impl Global_Promise {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: PersistentBase_Promise::new() } }
}

impl Global_RegExp {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: PersistentBase_RegExp::new() } }
}

impl Global_String_ {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: PersistentBase_String_::new() } }
}

impl Global_Value {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: PersistentBase_Value::new() } }
}

impl Global_WasmMemoryObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: PersistentBase_WasmMemoryObject::new() } }
}

impl Global_EphemeronTable {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: PersistentBase_EphemeronTable::new() } }
}

impl v8_Global_Script_12db9 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: v8_PersistentBase_Script_92194::new() } }
}

impl Global_ScriptSource {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: PersistentBase_ScriptSource::new() } }
}

impl Global_ArrayBuffer {
    // *
    // Construct a Global from a Local with automatic up casting.
    // When the Local is non-empty, a new storage cell is created
    // pointing to the same object, and no flags are set.
    #[inline(always)]
    pub unsafe fn new_ArrayBuffer(isolate: *mut Isolate, that: Local_ArrayBuffer) -> Self {
        Self {
            base: PersistentBase_ArrayBuffer::new_usize_ptr(PersistentBase_ArrayBuffer::New(
                isolate,
                IndirectHandleBase::value_ArrayBuffer_0(&raw const that.base.base),
            )),
        }
    }
}

impl Global_Context {
    #[inline(always)]
    pub unsafe fn new_Context(isolate: *mut Isolate, that: Local_Context) -> Self {
        Self {
            base: PersistentBase_Context::new_usize_ptr(PersistentBase_Context::New(
                isolate,
                IndirectHandleBase::value_Context_0(&raw const that.base.base),
            )),
        }
    }
}

impl Global_Function {
    #[inline(always)]
    pub unsafe fn new_Function(isolate: *mut Isolate, that: Local_Function) -> Self {
        Self {
            base: PersistentBase_Function::new_usize_ptr(PersistentBase_Function::New(
                isolate,
                IndirectHandleBase::value_Function_0(&raw const that.base.base),
            )),
        }
    }
}

impl Global_Module {
    #[inline(always)]
    pub unsafe fn new_Module(isolate: *mut Isolate, that: Local_Module) -> Self {
        Self {
            base: PersistentBase_Module::new_usize_ptr(PersistentBase_Module::New(
                isolate,
                IndirectHandleBase::value_Module_0(&raw const that.base.base),
            )),
        }
    }
}

impl Global_Object {
    #[inline(always)]
    pub unsafe fn new_Object(isolate: *mut Isolate, that: Local_Object) -> Self {
        Self {
            base: PersistentBase_Object::new_usize_ptr(PersistentBase_Object::New(
                isolate,
                IndirectHandleBase::value_Object_0(&raw const that.base.base),
            )),
        }
    }
}

impl Global_Resolver {
    #[inline(always)]
    pub unsafe fn new_Resolver(isolate: *mut Isolate, that: Local_Resolver) -> Self {
        Self {
            base: PersistentBase_Resolver::new_usize_ptr(PersistentBase_Resolver::New(
                isolate,
                IndirectHandleBase::value_Resolver_0(&raw const that.base.base),
            )),
        }
    }
}

impl Global_Promise {
    #[inline(always)]
    pub unsafe fn new_Promise(isolate: *mut Isolate, that: Local_Promise) -> Self {
        Self {
            base: PersistentBase_Promise::new_usize_ptr(PersistentBase_Promise::New(
                isolate,
                IndirectHandleBase::value_Promise_0(&raw const that.base.base),
            )),
        }
    }
}

impl v8_Global_Script_b5d96 {
    #[inline(always)]
    pub unsafe fn new_Script(isolate: *mut Isolate, that: v8_Local_Script_c65f6) -> Self {
        Self {
            base: v8_PersistentBase_Script_834a7::new_usize_ptr(v8_PersistentBase_Script_834a7::New(
                isolate,
                IndirectHandleBase::api_internal_value_Script_0_const_89_101e2(&raw const that.base.base),
            )),
        }
    }
}

impl Global_String_ {
    #[inline(always)]
    pub unsafe fn new_String_(isolate: *mut Isolate, that: Local_String_) -> Self {
        Self {
            base: PersistentBase_String_::new_usize_ptr(PersistentBase_String_::New(
                isolate,
                IndirectHandleBase::value_String__0(&raw const that.base.base),
            )),
        }
    }
}

impl Global_Value {
    #[inline(always)]
    pub unsafe fn new_Value(isolate: *mut Isolate, that: Local_Value) -> Self {
        Self {
            base: PersistentBase_Value::new_usize_ptr(PersistentBase_Value::New(
                isolate,
                IndirectHandleBase::value_Value_0(&raw const that.base.base),
            )),
        }
    }
}

impl v8_Global_Script_12db9 {
    #[inline(always)]
    pub unsafe fn new_Script(isolate: *mut Isolate, that: v8_Local_Script_dacc5) -> Self {
        Self {
            base: v8_PersistentBase_Script_92194::new_usize_ptr(v8_PersistentBase_Script_92194::New(
                isolate,
                IndirectHandleBase::api_internal_value_Script_0_const_89_f0a64(&raw const that.base.base),
            )),
        }
    }
}

impl Global_ArrayBuffer {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) { PersistentBase_ArrayBuffer::Reset(this as *mut PersistentBase_ArrayBuffer); }
}

impl Global_Context {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) { PersistentBase_Context::Reset(this as *mut PersistentBase_Context); }
}

impl Global_FixedArray {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) { PersistentBase_FixedArray::Reset(this as *mut PersistentBase_FixedArray); }
}

impl Global_Function {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) { PersistentBase_Function::Reset(this as *mut PersistentBase_Function); }
}

impl Global_FunctionTemplate {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        PersistentBase_FunctionTemplate::Reset(this as *mut PersistentBase_FunctionTemplate);
    }
}

impl Global_Module {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) { PersistentBase_Module::Reset(this as *mut PersistentBase_Module); }
}

impl Global_Object {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) { PersistentBase_Object::Reset(this as *mut PersistentBase_Object); }
}

impl Global_ObjectTemplate {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        PersistentBase_ObjectTemplate::Reset(this as *mut PersistentBase_ObjectTemplate);
    }
}

impl Global_Resolver {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) { PersistentBase_Resolver::Reset(this as *mut PersistentBase_Resolver); }
}

impl Global_Promise {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) { PersistentBase_Promise::Reset(this as *mut PersistentBase_Promise); }
}

impl Global_RegExp {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) { PersistentBase_RegExp::Reset(this as *mut PersistentBase_RegExp); }
}

impl v8_Global_Script_b5d96 {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        v8_PersistentBase_Script_834a7::Reset(this as *mut v8_PersistentBase_Script_834a7);
    }
}

impl Global_SharedArrayBuffer {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        PersistentBase_SharedArrayBuffer::Reset(this as *mut PersistentBase_SharedArrayBuffer);
    }
}

impl Global_String_ {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) { PersistentBase_String_::Reset(this as *mut PersistentBase_String_); }
}

impl Global_Value {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) { PersistentBase_Value::Reset(this as *mut PersistentBase_Value); }
}

impl Global_WasmMemoryObject {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        PersistentBase_WasmMemoryObject::Reset(this as *mut PersistentBase_WasmMemoryObject);
    }
}

impl Global_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        PersistentBase_WasmModuleObject::Reset(this as *mut PersistentBase_WasmModuleObject);
    }
}

impl Global_EphemeronTable {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        PersistentBase_EphemeronTable::Reset(this as *mut PersistentBase_EphemeronTable);
    }
}

impl v8_Global_Script_12db9 {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        v8_PersistentBase_Script_92194::Reset(this as *mut v8_PersistentBase_Script_92194);
    }
}

impl Global_ScriptSource {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        PersistentBase_ScriptSource::Reset(this as *mut PersistentBase_ScriptSource);
    }
}

// *
// Interface for iterating through all the persistent handles in the heap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandleVisitor_vtable {
    pub destroy: unsafe fn(*mut PersistentHandleVisitor),
    pub delete: unsafe fn(*mut PersistentHandleVisitor),
    pub VisitPersistentHandle: unsafe fn(*mut PersistentHandleVisitor, *mut Persistent_Value, u16),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandleVisitor {
    pub vptr: *const rt::Table,
}

pub static PersistentHandleVisitor_VTABLE: rt::Const<(rt::VTable<PersistentHandleVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PersistentHandleVisitor_vtable {
            destroy: PersistentHandleVisitor::dtor,
            delete: |p0| unsafe {
                PersistentHandleVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitPersistentHandle: PersistentHandleVisitor::VisitPersistentHandle,
        },
    },));

impl PersistentHandleVisitor {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const PersistentHandleVisitor_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn VisitPersistentHandle(this: *mut Self, value: *mut Persistent_Value, class_id: u16) {}
}

impl PersistentBase_ArrayBuffer {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut ArrayBuffer) -> *mut usize {
        if ValueHelper::IsEmpty_ArrayBuffer(that) {
            return std::ptr::null_mut::<usize>();
        }
        GlobalizeReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::ValueAsAddress_ArrayBuffer(that),
        )
    }
}

impl PersistentBase_Context {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut Context) -> *mut usize {
        if ValueHelper::IsEmpty_Context(that) {
            return std::ptr::null_mut::<usize>();
        }
        GlobalizeReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::ValueAsAddress_Context(that),
        )
    }
}

impl PersistentBase_FixedArray {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut FixedArray) -> *mut usize {
        if ValueHelper::IsEmpty_FixedArray(that) {
            return std::ptr::null_mut::<usize>();
        }
        GlobalizeReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::ValueAsAddress_FixedArray(that),
        )
    }
}

impl PersistentBase_Function {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut Function) -> *mut usize {
        if ValueHelper::IsEmpty_Function(that) {
            return std::ptr::null_mut::<usize>();
        }
        GlobalizeReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::ValueAsAddress_Function(that),
        )
    }
}

impl PersistentBase_FunctionTemplate {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut FunctionTemplate) -> *mut usize {
        if ValueHelper::IsEmpty_FunctionTemplate(that) {
            return std::ptr::null_mut::<usize>();
        }
        GlobalizeReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::ValueAsAddress_FunctionTemplate(that),
        )
    }
}

impl PersistentBase_Message {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut Message) -> *mut usize {
        if ValueHelper::IsEmpty_Message(that) {
            return std::ptr::null_mut::<usize>();
        }
        GlobalizeReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::ValueAsAddress_Message(that),
        )
    }
}

impl PersistentBase_Module {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut Module) -> *mut usize {
        if ValueHelper::IsEmpty_Module(that) {
            return std::ptr::null_mut::<usize>();
        }
        GlobalizeReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::ValueAsAddress_Module(that),
        )
    }
}

impl PersistentBase_Object {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut Object) -> *mut usize {
        if ValueHelper::IsEmpty_Object(that) {
            return std::ptr::null_mut::<usize>();
        }
        GlobalizeReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::ValueAsAddress_Object(that),
        )
    }
}

impl PersistentBase_ObjectTemplate {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut ObjectTemplate) -> *mut usize {
        if ValueHelper::IsEmpty_ObjectTemplate(that) {
            return std::ptr::null_mut::<usize>();
        }
        GlobalizeReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::ValueAsAddress_ObjectTemplate(that),
        )
    }
}

impl PersistentBase_Private {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut Private) -> *mut usize {
        if ValueHelper::IsEmpty_Private(that) {
            return std::ptr::null_mut::<usize>();
        }
        GlobalizeReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::ValueAsAddress_Private(that),
        )
    }
}

impl PersistentBase_Resolver {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut Promise_Resolver) -> *mut usize {
        if ValueHelper::IsEmpty_Resolver(that) {
            return std::ptr::null_mut::<usize>();
        }
        GlobalizeReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::ValueAsAddress_Resolver(that),
        )
    }
}

impl PersistentBase_Promise {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut Promise) -> *mut usize {
        if ValueHelper::IsEmpty_Promise(that) {
            return std::ptr::null_mut::<usize>();
        }
        GlobalizeReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::ValueAsAddress_Promise(that),
        )
    }
}

impl PersistentBase_RegExp {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut RegExp) -> *mut usize {
        if ValueHelper::IsEmpty_RegExp(that) {
            return std::ptr::null_mut::<usize>();
        }
        GlobalizeReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::ValueAsAddress_RegExp(that),
        )
    }
}

impl v8_PersistentBase_Script_834a7 {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut Script) -> *mut usize {
        if ValueHelper::internal_IsEmpty_Script_Script_ptr_1801_ef36f(that) {
            return std::ptr::null_mut::<usize>();
        }
        GlobalizeReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::internal_ValueAsAddress_Script_Script_ptr_1842_58a85(that),
        )
    }
}

impl PersistentBase_SharedArrayBuffer {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut SharedArrayBuffer) -> *mut usize {
        if ValueHelper::IsEmpty_SharedArrayBuffer(that) {
            return std::ptr::null_mut::<usize>();
        }
        GlobalizeReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::ValueAsAddress_SharedArrayBuffer(that),
        )
    }
}

impl PersistentBase_String_ {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut String_) -> *mut usize {
        if ValueHelper::IsEmpty_String_(that) {
            return std::ptr::null_mut::<usize>();
        }
        GlobalizeReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::ValueAsAddress_String_(that),
        )
    }
}

impl PersistentBase_Value {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut Value) -> *mut usize {
        if ValueHelper::IsEmpty_Value(that) {
            return std::ptr::null_mut::<usize>();
        }
        GlobalizeReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::ValueAsAddress_Value(that),
        )
    }
}

impl PersistentBase_WasmMemoryObject {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut WasmMemoryObject) -> *mut usize {
        if ValueHelper::IsEmpty_WasmMemoryObject(that) {
            return std::ptr::null_mut::<usize>();
        }
        GlobalizeReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::ValueAsAddress_WasmMemoryObject(that),
        )
    }
}

impl PersistentBase_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut WasmModuleObject) -> *mut usize {
        if ValueHelper::IsEmpty_WasmModuleObject(that) {
            return std::ptr::null_mut::<usize>();
        }
        GlobalizeReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::ValueAsAddress_WasmModuleObject(that),
        )
    }
}

impl PersistentBase_EphemeronTable {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut EphemeronTable) -> *mut usize {
        if ValueHelper::IsEmpty_EphemeronTable(that) {
            return std::ptr::null_mut::<usize>();
        }
        GlobalizeReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::ValueAsAddress_EphemeronTable(that),
        )
    }
}

impl v8_PersistentBase_Script_92194 {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut crate::src::debug::debug_interface::Script) -> *mut usize {
        if ValueHelper::internal_IsEmpty_Script_Script_ptr_1801_824f9(that) {
            return std::ptr::null_mut::<usize>();
        }
        GlobalizeReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::internal_ValueAsAddress_Script_Script_ptr_1842_49151(that),
        )
    }
}

impl PersistentBase_ScriptSource {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut ScriptSource) -> *mut usize {
        if ValueHelper::IsEmpty_ScriptSource(that) {
            return std::ptr::null_mut::<usize>();
        }
        GlobalizeReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::ValueAsAddress_ScriptSource(that),
        )
    }
}

impl PersistentBase_Promise {
    #[inline(always)]
    pub unsafe fn IsWeak(this: *const Self) -> bool {
        if (*this).base.IsEmpty() {
            return false;
        }
        Internals::GetNodeState(*IndirectHandleBase::slot_const(this as *const IndirectHandleBase)) as i32
            == Internals::kNodeStateIsWeakValue
    }
}

impl PersistentBase_ArrayBuffer {
    #[inline(always)]
    pub unsafe fn Reset(this: *mut Self) {
        if (*this).base.IsEmpty() {
            return;
        }
        DisposeGlobal(*IndirectHandleBase::slot(this as *mut IndirectHandleBase));
        IndirectHandleBase::Clear(this as *mut IndirectHandleBase);
    }
}

impl PersistentBase_Context {
    #[inline(always)]
    pub unsafe fn Reset(this: *mut Self) {
        if (*this).base.IsEmpty() {
            return;
        }
        DisposeGlobal(*IndirectHandleBase::slot(this as *mut IndirectHandleBase));
        IndirectHandleBase::Clear(this as *mut IndirectHandleBase);
    }
}

impl PersistentBase_FixedArray {
    #[inline(always)]
    pub unsafe fn Reset(this: *mut Self) {
        if (*this).base.IsEmpty() {
            return;
        }
        DisposeGlobal(*IndirectHandleBase::slot(this as *mut IndirectHandleBase));
        IndirectHandleBase::Clear(this as *mut IndirectHandleBase);
    }
}

impl PersistentBase_Function {
    #[inline(always)]
    pub unsafe fn Reset(this: *mut Self) {
        if (*this).base.IsEmpty() {
            return;
        }
        DisposeGlobal(*IndirectHandleBase::slot(this as *mut IndirectHandleBase));
        IndirectHandleBase::Clear(this as *mut IndirectHandleBase);
    }
}

impl PersistentBase_FunctionTemplate {
    #[inline(always)]
    pub unsafe fn Reset(this: *mut Self) {
        if (*this).base.IsEmpty() {
            return;
        }
        DisposeGlobal(*IndirectHandleBase::slot(this as *mut IndirectHandleBase));
        IndirectHandleBase::Clear(this as *mut IndirectHandleBase);
    }
}

impl PersistentBase_Message {
    #[inline(always)]
    pub unsafe fn Reset(this: *mut Self) {
        if (*this).base.IsEmpty() {
            return;
        }
        DisposeGlobal(*IndirectHandleBase::slot(this as *mut IndirectHandleBase));
        IndirectHandleBase::Clear(this as *mut IndirectHandleBase);
    }
}

impl PersistentBase_Module {
    #[inline(always)]
    pub unsafe fn Reset(this: *mut Self) {
        if (*this).base.IsEmpty() {
            return;
        }
        DisposeGlobal(*IndirectHandleBase::slot(this as *mut IndirectHandleBase));
        IndirectHandleBase::Clear(this as *mut IndirectHandleBase);
    }
}

impl PersistentBase_Object {
    #[inline(always)]
    pub unsafe fn Reset(this: *mut Self) {
        if (*this).base.IsEmpty() {
            return;
        }
        DisposeGlobal(*IndirectHandleBase::slot(this as *mut IndirectHandleBase));
        IndirectHandleBase::Clear(this as *mut IndirectHandleBase);
    }
}

impl PersistentBase_ObjectTemplate {
    #[inline(always)]
    pub unsafe fn Reset(this: *mut Self) {
        if (*this).base.IsEmpty() {
            return;
        }
        DisposeGlobal(*IndirectHandleBase::slot(this as *mut IndirectHandleBase));
        IndirectHandleBase::Clear(this as *mut IndirectHandleBase);
    }
}

impl PersistentBase_Private {
    #[inline(always)]
    pub unsafe fn Reset(this: *mut Self) {
        if (*this).base.IsEmpty() {
            return;
        }
        DisposeGlobal(*IndirectHandleBase::slot(this as *mut IndirectHandleBase));
        IndirectHandleBase::Clear(this as *mut IndirectHandleBase);
    }
}

impl PersistentBase_Resolver {
    #[inline(always)]
    pub unsafe fn Reset(this: *mut Self) {
        if (*this).base.IsEmpty() {
            return;
        }
        DisposeGlobal(*IndirectHandleBase::slot(this as *mut IndirectHandleBase));
        IndirectHandleBase::Clear(this as *mut IndirectHandleBase);
    }
}

impl PersistentBase_Promise {
    #[inline(always)]
    pub unsafe fn Reset(this: *mut Self) {
        if (*this).base.IsEmpty() {
            return;
        }
        DisposeGlobal(*IndirectHandleBase::slot(this as *mut IndirectHandleBase));
        IndirectHandleBase::Clear(this as *mut IndirectHandleBase);
    }
}

impl PersistentBase_RegExp {
    #[inline(always)]
    pub unsafe fn Reset(this: *mut Self) {
        if (*this).base.IsEmpty() {
            return;
        }
        DisposeGlobal(*IndirectHandleBase::slot(this as *mut IndirectHandleBase));
        IndirectHandleBase::Clear(this as *mut IndirectHandleBase);
    }
}

impl v8_PersistentBase_Script_834a7 {
    #[inline(always)]
    pub unsafe fn Reset(this: *mut Self) {
        if (*this).base.IsEmpty() {
            return;
        }
        DisposeGlobal(*IndirectHandleBase::slot(this as *mut IndirectHandleBase));
        IndirectHandleBase::Clear(this as *mut IndirectHandleBase);
    }
}

impl PersistentBase_SharedArrayBuffer {
    #[inline(always)]
    pub unsafe fn Reset(this: *mut Self) {
        if (*this).base.IsEmpty() {
            return;
        }
        DisposeGlobal(*IndirectHandleBase::slot(this as *mut IndirectHandleBase));
        IndirectHandleBase::Clear(this as *mut IndirectHandleBase);
    }
}

impl PersistentBase_String_ {
    #[inline(always)]
    pub unsafe fn Reset(this: *mut Self) {
        if (*this).base.IsEmpty() {
            return;
        }
        DisposeGlobal(*IndirectHandleBase::slot(this as *mut IndirectHandleBase));
        IndirectHandleBase::Clear(this as *mut IndirectHandleBase);
    }
}

impl PersistentBase_Value {
    #[inline(always)]
    pub unsafe fn Reset(this: *mut Self) {
        if (*this).base.IsEmpty() {
            return;
        }
        DisposeGlobal(*IndirectHandleBase::slot(this as *mut IndirectHandleBase));
        IndirectHandleBase::Clear(this as *mut IndirectHandleBase);
    }
}

impl PersistentBase_WasmMemoryObject {
    #[inline(always)]
    pub unsafe fn Reset(this: *mut Self) {
        if (*this).base.IsEmpty() {
            return;
        }
        DisposeGlobal(*IndirectHandleBase::slot(this as *mut IndirectHandleBase));
        IndirectHandleBase::Clear(this as *mut IndirectHandleBase);
    }
}

impl PersistentBase_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn Reset(this: *mut Self) {
        if (*this).base.IsEmpty() {
            return;
        }
        DisposeGlobal(*IndirectHandleBase::slot(this as *mut IndirectHandleBase));
        IndirectHandleBase::Clear(this as *mut IndirectHandleBase);
    }
}

impl PersistentBase_EphemeronTable {
    #[inline(always)]
    pub unsafe fn Reset(this: *mut Self) {
        if (*this).base.IsEmpty() {
            return;
        }
        DisposeGlobal(*IndirectHandleBase::slot(this as *mut IndirectHandleBase));
        IndirectHandleBase::Clear(this as *mut IndirectHandleBase);
    }
}

impl v8_PersistentBase_Script_92194 {
    #[inline(always)]
    pub unsafe fn Reset(this: *mut Self) {
        if (*this).base.IsEmpty() {
            return;
        }
        DisposeGlobal(*IndirectHandleBase::slot(this as *mut IndirectHandleBase));
        IndirectHandleBase::Clear(this as *mut IndirectHandleBase);
    }
}

impl PersistentBase_ScriptSource {
    #[inline(always)]
    pub unsafe fn Reset(this: *mut Self) {
        if (*this).base.IsEmpty() {
            return;
        }
        DisposeGlobal(*IndirectHandleBase::slot(this as *mut IndirectHandleBase));
        IndirectHandleBase::Clear(this as *mut IndirectHandleBase);
    }
}

impl PersistentBase_Context {
    #[inline(always)]
    pub unsafe fn Reset_Context(this: *mut Self, isolate: *mut Isolate, other: *const Local_Context) {
        Self::Reset(this);
        if (*other).base.base.IsEmpty() {
            return;
        }
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) = Self::New(isolate, Local_Context::op_deref(other));
    }
}

impl PersistentBase_FixedArray {
    #[inline(always)]
    pub unsafe fn Reset_FixedArray(this: *mut Self, isolate: *mut Isolate, other: *const Local_FixedArray) {
        Self::Reset(this);
        if (*other).base.base.IsEmpty() {
            return;
        }
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) =
            Self::New(isolate, Local_FixedArray::op_deref(other));
    }
}

impl PersistentBase_Function {
    #[inline(always)]
    pub unsafe fn Reset_Function(this: *mut Self, isolate: *mut Isolate, other: *const Local_Function) {
        Self::Reset(this);
        if (*other).base.base.IsEmpty() {
            return;
        }
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) =
            Self::New(isolate, Local_Function::op_deref(other));
    }
}

impl PersistentBase_FunctionTemplate {
    #[inline(always)]
    pub unsafe fn Reset_FunctionTemplate(this: *mut Self, isolate: *mut Isolate, other: *const Local_FunctionTemplate) {
        Self::Reset(this);
        if (*other).base.base.IsEmpty() {
            return;
        }
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) =
            Self::New(isolate, Local_FunctionTemplate::op_deref(other));
    }
}

impl PersistentBase_Module {
    #[inline(always)]
    pub unsafe fn Reset_Module(this: *mut Self, isolate: *mut Isolate, other: *const Local_Module) {
        Self::Reset(this);
        if (*other).base.base.IsEmpty() {
            return;
        }
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) = Self::New(isolate, Local_Module::op_deref(other));
    }
}

impl PersistentBase_Object {
    #[inline(always)]
    pub unsafe fn Reset_Object(this: *mut Self, isolate: *mut Isolate, other: *const Local_Object) {
        Self::Reset(this);
        if (*other).base.base.IsEmpty() {
            return;
        }
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) = Self::New(isolate, Local_Object::op_deref(other));
    }
}

impl PersistentBase_ObjectTemplate {
    #[inline(always)]
    pub unsafe fn Reset_ObjectTemplate(this: *mut Self, isolate: *mut Isolate, other: *const Local_ObjectTemplate) {
        Self::Reset(this);
        if (*other).base.base.IsEmpty() {
            return;
        }
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) =
            Self::New(isolate, Local_ObjectTemplate::op_deref(other));
    }
}

impl PersistentBase_Private {
    #[inline(always)]
    pub unsafe fn Reset_Private(this: *mut Self, isolate: *mut Isolate, other: *const Local_Private) {
        Self::Reset(this);
        if (*other).base.base.IsEmpty() {
            return;
        }
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) = Self::New(isolate, Local_Private::op_deref(other));
    }
}

impl PersistentBase_Resolver {
    #[inline(always)]
    pub unsafe fn Reset_Resolver(this: *mut Self, isolate: *mut Isolate, other: *const Local_Resolver) {
        Self::Reset(this);
        if (*other).base.base.IsEmpty() {
            return;
        }
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) =
            Self::New(isolate, Local_Resolver::op_deref(other));
    }
}

impl PersistentBase_Promise {
    #[inline(always)]
    pub unsafe fn Reset_Promise(this: *mut Self, isolate: *mut Isolate, other: *const Local_Promise) {
        Self::Reset(this);
        if (*other).base.base.IsEmpty() {
            return;
        }
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) = Self::New(isolate, Local_Promise::op_deref(other));
    }
}

impl PersistentBase_RegExp {
    #[inline(always)]
    pub unsafe fn Reset_RegExp(this: *mut Self, isolate: *mut Isolate, other: *const Local_RegExp) {
        Self::Reset(this);
        if (*other).base.base.IsEmpty() {
            return;
        }
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) = Self::New(isolate, Local_RegExp::op_deref(other));
    }
}

impl PersistentBase_String_ {
    #[inline(always)]
    pub unsafe fn Reset_String_(this: *mut Self, isolate: *mut Isolate, other: *const Local_String_) {
        Self::Reset(this);
        if (*other).base.base.IsEmpty() {
            return;
        }
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) = Self::New(isolate, Local_String_::op_deref(other));
    }
}

impl PersistentBase_Value {
    #[inline(always)]
    pub unsafe fn Reset_Object(this: *mut Self, isolate: *mut Isolate, other: *const Local_Object) {
        Self::Reset(this);
        if (*other).base.base.IsEmpty() {
            return;
        }
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) =
            Self::New(isolate, Local_Object::op_deref(other) as *mut Value);
    }

    #[inline(always)]
    pub unsafe fn Reset_Value(this: *mut Self, isolate: *mut Isolate, other: *const Local_Value) {
        Self::Reset(this);
        if (*other).base.base.IsEmpty() {
            return;
        }
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) = Self::New(isolate, Local_Value::op_deref(other));
    }
}

impl PersistentBase_WasmMemoryObject {
    #[inline(always)]
    pub unsafe fn Reset_WasmMemoryObject(this: *mut Self, isolate: *mut Isolate, other: *const Local_WasmMemoryObject) {
        Self::Reset(this);
        if (*other).base.base.IsEmpty() {
            return;
        }
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) =
            Self::New(isolate, Local_WasmMemoryObject::op_deref(other));
    }
}

impl PersistentBase_EphemeronTable {
    #[inline(always)]
    pub unsafe fn Reset_EphemeronTable(this: *mut Self, isolate: *mut Isolate, other: *const Local_EphemeronTable) {
        Self::Reset(this);
        if (*other).base.base.IsEmpty() {
            return;
        }
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) =
            Self::New(isolate, Local_EphemeronTable::op_deref(other));
    }
}

impl v8_PersistentBase_Script_92194 {
    #[inline(always)]
    pub unsafe fn Reset_Script(this: *mut Self, isolate: *mut Isolate, other: *const v8_Local_Script_dacc5) {
        Self::Reset(this);
        if (*other).base.base.IsEmpty() {
            return;
        }
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) =
            Self::New(isolate, v8_Local_Script_dacc5::op_deref(other));
    }
}

impl PersistentBase_ScriptSource {
    #[inline(always)]
    pub unsafe fn Reset_ScriptSource(this: *mut Self, isolate: *mut Isolate, other: *const Local_ScriptSource) {
        Self::Reset(this);
        if (*other).base.base.IsEmpty() {
            return;
        }
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) =
            Self::New(isolate, Local_ScriptSource::op_deref(other));
    }
}

impl PersistentBase_Context {
    #[inline(always)]
    pub unsafe fn SetWeak_WeakCallbackData(
        this: *mut Self,
        parameter: *mut InspectedContext_WeakCallbackData,
        callback: Option<unsafe fn(*const WeakCallbackInfo_WeakCallbackData)>,
        type_: WeakCallbackType,
    ) {
        MakeWeak_usize_ptr(
            *IndirectHandleBase::slot(this as *mut IndirectHandleBase),
            parameter as *mut rt::c_void,
            rt::bit_cast(callback),
            type_,
        );
    }

    #[inline(always)]
    pub unsafe fn SetWeak_void(
        this: *mut Self,
        parameter: *mut rt::c_void,
        callback: Option<unsafe fn(*const WeakCallbackInfo_void)>,
        type_: WeakCallbackType,
    ) {
        MakeWeak_usize_ptr(*IndirectHandleBase::slot(this as *mut IndirectHandleBase), parameter, callback, type_);
    }
}

impl PersistentBase_Promise {
    #[inline(always)]
    pub unsafe fn SetWeak_isize(
        this: *mut Self,
        parameter: *mut isize,
        callback: Option<unsafe fn(*const WeakCallbackInfo_isize)>,
        type_: WeakCallbackType,
    ) {
        MakeWeak_usize_ptr(
            *IndirectHandleBase::slot(this as *mut IndirectHandleBase),
            parameter as *mut rt::c_void,
            rt::bit_cast(callback),
            type_,
        );
    }
}

impl PersistentBase_Value {
    #[inline(always)]
    pub unsafe fn SetWeak_Sample(
        this: *mut Self,
        parameter: *mut SamplingHeapProfiler_Sample,
        callback: Option<unsafe fn(*const WeakCallbackInfo_Sample)>,
        type_: WeakCallbackType,
    ) {
        MakeWeak_usize_ptr(
            *IndirectHandleBase::slot(this as *mut IndirectHandleBase),
            parameter as *mut rt::c_void,
            rt::bit_cast(callback),
            type_,
        );
    }
}

impl v8_PersistentBase_Script_92194 {
    #[inline(always)]
    pub unsafe fn SetWeak_ScriptData(
        this: *mut Self,
        parameter: *mut AllocationTracker_ScriptData,
        callback: Option<unsafe fn(*const WeakCallbackInfo_ScriptData)>,
        type_: WeakCallbackType,
    ) {
        MakeWeak_usize_ptr(
            *IndirectHandleBase::slot(this as *mut IndirectHandleBase),
            parameter as *mut rt::c_void,
            rt::bit_cast(callback),
            type_,
        );
    }

    #[inline(always)]
    pub unsafe fn SetWeak_V8DebuggerScript(
        this: *mut Self,
        parameter: *mut V8DebuggerScript,
        callback: Option<unsafe fn(*const WeakCallbackInfo_V8DebuggerScript)>,
        type_: WeakCallbackType,
    ) {
        MakeWeak_usize_ptr(
            *IndirectHandleBase::slot(this as *mut IndirectHandleBase),
            parameter as *mut rt::c_void,
            rt::bit_cast(callback),
            type_,
        );
    }
}

impl PersistentBase_Context {
    #[inline(always)]
    pub unsafe fn SetWeak(this: *mut Self) { MakeWeak(IndirectHandleBase::slot(this as *mut IndirectHandleBase)); }
}

impl PersistentBase_Promise {
    #[inline(always)]
    pub unsafe fn SetWeak(this: *mut Self) { MakeWeak(IndirectHandleBase::slot(this as *mut IndirectHandleBase)); }
}

impl PersistentBase_WasmMemoryObject {
    #[inline(always)]
    pub unsafe fn SetWeak(this: *mut Self) { MakeWeak(IndirectHandleBase::slot(this as *mut IndirectHandleBase)); }
}

impl PersistentBase_Promise {
    #[inline(always)]
    pub unsafe fn ClearWeak_void(this: *mut Self) -> *mut rt::c_void {
        ClearWeak(*IndirectHandleBase::slot(this as *mut IndirectHandleBase))
    }
}

impl v8_PersistentBase_Script_92194 {
    #[inline(always)]
    pub unsafe fn ClearWeak_void(this: *mut Self) -> *mut rt::c_void {
        ClearWeak(*IndirectHandleBase::slot(this as *mut IndirectHandleBase))
    }
}

impl PersistentBase_Object {
    #[inline(always)]
    pub unsafe fn AnnotateStrongRetainer(this: *mut Self, label: *const i8) {
        AnnotateStrongRetainer(*IndirectHandleBase::slot(this as *mut IndirectHandleBase), label);
    }
}

impl PersistentBase_Resolver {
    #[inline(always)]
    pub unsafe fn AnnotateStrongRetainer(this: *mut Self, label: *const i8) {
        AnnotateStrongRetainer(*IndirectHandleBase::slot(this as *mut IndirectHandleBase), label);
    }
}

impl PersistentBase_Value {
    #[inline(always)]
    pub unsafe fn AnnotateStrongRetainer(this: *mut Self, label: *const i8) {
        AnnotateStrongRetainer(*IndirectHandleBase::slot(this as *mut IndirectHandleBase), label);
    }
}

impl v8_PersistentBase_Script_92194 {
    #[inline(always)]
    pub unsafe fn AnnotateStrongRetainer(this: *mut Self, label: *const i8) {
        AnnotateStrongRetainer(*IndirectHandleBase::slot(this as *mut IndirectHandleBase), label);
    }
}

impl PersistentBase_ScriptSource {
    #[inline(always)]
    pub unsafe fn AnnotateStrongRetainer(this: *mut Self, label: *const i8) {
        AnnotateStrongRetainer(*IndirectHandleBase::slot(this as *mut IndirectHandleBase), label);
    }
}

impl Global_ArrayBuffer {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, other: *mut Self) {
        *(this as *mut PersistentBase_ArrayBuffer) =
            PersistentBase_ArrayBuffer::new_usize_ptr(*IndirectHandleBase::slot(&raw mut (*other).base.base));
        if !(*other).base.base.IsEmpty() {
            MoveGlobalReference(
                IndirectHandleBase::slot(&raw mut (*other).base.base),
                IndirectHandleBase::slot(&raw mut (*this).base.base),
            );
            IndirectHandleBase::Clear(&raw mut (*other).base.base);
        }
    }
}

impl Global_Context {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, other: *mut Self) {
        *(this as *mut PersistentBase_Context) =
            PersistentBase_Context::new_usize_ptr(*IndirectHandleBase::slot(&raw mut (*other).base.base));
        if !(*other).base.base.IsEmpty() {
            MoveGlobalReference(
                IndirectHandleBase::slot(&raw mut (*other).base.base),
                IndirectHandleBase::slot(&raw mut (*this).base.base),
            );
            IndirectHandleBase::Clear(&raw mut (*other).base.base);
        }
    }
}

impl Global_Function {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, other: *mut Self) {
        *(this as *mut PersistentBase_Function) =
            PersistentBase_Function::new_usize_ptr(*IndirectHandleBase::slot(&raw mut (*other).base.base));
        if !(*other).base.base.IsEmpty() {
            MoveGlobalReference(
                IndirectHandleBase::slot(&raw mut (*other).base.base),
                IndirectHandleBase::slot(&raw mut (*this).base.base),
            );
            IndirectHandleBase::Clear(&raw mut (*other).base.base);
        }
    }
}

impl Global_Module {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, other: *mut Self) {
        *(this as *mut PersistentBase_Module) =
            PersistentBase_Module::new_usize_ptr(*IndirectHandleBase::slot(&raw mut (*other).base.base));
        if !(*other).base.base.IsEmpty() {
            MoveGlobalReference(
                IndirectHandleBase::slot(&raw mut (*other).base.base),
                IndirectHandleBase::slot(&raw mut (*this).base.base),
            );
            IndirectHandleBase::Clear(&raw mut (*other).base.base);
        }
    }
}

impl Global_Object {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, other: *mut Self) {
        *(this as *mut PersistentBase_Object) =
            PersistentBase_Object::new_usize_ptr(*IndirectHandleBase::slot(&raw mut (*other).base.base));
        if !(*other).base.base.IsEmpty() {
            MoveGlobalReference(
                IndirectHandleBase::slot(&raw mut (*other).base.base),
                IndirectHandleBase::slot(&raw mut (*this).base.base),
            );
            IndirectHandleBase::Clear(&raw mut (*other).base.base);
        }
    }
}

impl Global_Promise {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, other: *mut Self) {
        *(this as *mut PersistentBase_Promise) =
            PersistentBase_Promise::new_usize_ptr(*IndirectHandleBase::slot(&raw mut (*other).base.base));
        if !(*other).base.base.IsEmpty() {
            MoveGlobalReference(
                IndirectHandleBase::slot(&raw mut (*other).base.base),
                IndirectHandleBase::slot(&raw mut (*this).base.base),
            );
            IndirectHandleBase::Clear(&raw mut (*other).base.base);
        }
    }
}

impl Global_String_ {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, other: *mut Self) {
        *(this as *mut PersistentBase_String_) =
            PersistentBase_String_::new_usize_ptr(*IndirectHandleBase::slot(&raw mut (*other).base.base));
        if !(*other).base.base.IsEmpty() {
            MoveGlobalReference(
                IndirectHandleBase::slot(&raw mut (*other).base.base),
                IndirectHandleBase::slot(&raw mut (*this).base.base),
            );
            IndirectHandleBase::Clear(&raw mut (*other).base.base);
        }
    }
}

impl Global_Value {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, other: *mut Self) {
        *(this as *mut PersistentBase_Value) =
            PersistentBase_Value::new_usize_ptr(*IndirectHandleBase::slot(&raw mut (*other).base.base));
        if !(*other).base.base.IsEmpty() {
            MoveGlobalReference(
                IndirectHandleBase::slot(&raw mut (*other).base.base),
                IndirectHandleBase::slot(&raw mut (*this).base.base),
            );
            IndirectHandleBase::Clear(&raw mut (*other).base.base);
        }
    }
}

impl v8_Global_Script_12db9 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, other: *mut Self) {
        *(this as *mut v8_PersistentBase_Script_92194) =
            v8_PersistentBase_Script_92194::new_usize_ptr(*IndirectHandleBase::slot(&raw mut (*other).base.base));
        if !(*other).base.base.IsEmpty() {
            MoveGlobalReference(
                IndirectHandleBase::slot(&raw mut (*other).base.base),
                IndirectHandleBase::slot(&raw mut (*this).base.base),
            );
            IndirectHandleBase::Clear(&raw mut (*other).base.base);
        }
    }
}

impl Global_Context {
    #[inline(always)]
    pub unsafe fn op_assign_Context(this: *mut Self, rhs: *mut Self) -> *mut Self {
        if this != rhs {
            PersistentBase_Context::Reset(this as *mut PersistentBase_Context);
            if !(*rhs).base.base.IsEmpty() {
                *IndirectHandleBase::slot(&raw mut (*this).base.base) =
                    *IndirectHandleBase::slot(&raw mut (*rhs).base.base);
                MoveGlobalReference(
                    IndirectHandleBase::slot(&raw mut (*rhs).base.base),
                    IndirectHandleBase::slot(&raw mut (*this).base.base),
                );
                IndirectHandleBase::Clear(&raw mut (*rhs).base.base);
            }
        }
        this
    }
}

impl Global_Object {
    #[inline(always)]
    pub unsafe fn op_assign_Object(this: *mut Self, rhs: *mut Self) -> *mut Self {
        if this != rhs {
            PersistentBase_Object::Reset(this as *mut PersistentBase_Object);
            if !(*rhs).base.base.IsEmpty() {
                *IndirectHandleBase::slot(&raw mut (*this).base.base) =
                    *IndirectHandleBase::slot(&raw mut (*rhs).base.base);
                MoveGlobalReference(
                    IndirectHandleBase::slot(&raw mut (*rhs).base.base),
                    IndirectHandleBase::slot(&raw mut (*this).base.base),
                );
                IndirectHandleBase::Clear(&raw mut (*rhs).base.base);
            }
        }
        this
    }
}
