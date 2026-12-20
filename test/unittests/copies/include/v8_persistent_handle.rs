// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-persistent-handle.h

use crate::include::v8_array_buffer::ArrayBufferBase;
use crate::include::v8_cpp_heap_external::CppHeapExternal;
use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_internal::{Internals, ValueHelper};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    Local_ArrayBuffer, Local_ArrayBufferBase, Local_CppHeapExternal, Local_Message, Local_Number, Local_Object,
    Local_SharedArrayBuffer, Local_String_, Local_UnboundScript, Local_Value, Local_WasmModuleObject,
};
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::{
    Global_ArrayBuffer, Global_FixedArray, Global_SharedArrayBuffer, Global_WasmModuleObject,
    PersistentBase_ArrayBuffer, PersistentBase_FixedArray, PersistentBase_Message, PersistentBase_Object,
    PersistentBase_RegExp, PersistentBase_SharedArrayBuffer, PersistentBase_String_, PersistentBase_Value,
    PersistentBase_WasmModuleObject, v8_Global_Script_b5d96, v8_PersistentBase_Script_834a7,
    v8_PersistentBase_Script_92194,
};
use crate::include::v8_primitive::Number;
use crate::include::v8_script::UnboundScript;
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::{WeakCallbackInfo_void, WeakCallbackType};
use crate::src::api::api::{DisposeGlobal, Eternalize, GlobalizeReference, MakeWeak, MakeWeak_usize_ptr};
use crate::test_::unittests::copies::include::v8_weak_callback_info::WeakCallbackInfo_FlagAndHandles;
use crate::test_::unittests::heap::global_handles_unittest::FlagAndHandles;

// *
// Eternal handles are set-once handles that live for the lifetime of the
// isolate.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Eternal_Object {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Eternal_Value {
    pub base: IndirectHandleBase,
}

impl Eternal_Value {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl Eternal_Object {
    // *
    // Constructor for handling automatic up casting.
    #[inline(always)]
    pub unsafe fn ctor_Object(this: *mut Self, isolate: *mut Isolate, handle: Local_Object) {
        *(this as *mut IndirectHandleBase) = IndirectHandleBase::new();
        Self::Set_Object(this, isolate, handle);
    }

    #[inline(always)]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local_Object {
        // The eternal handle will never go away, so as with the roots, we don't
        // even need to open a handle.
        Local_Object::FromSlot(*IndirectHandleBase::slot_const(this as *const IndirectHandleBase))
    }
}

impl Eternal_Value {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local_Value {
        // The eternal handle will never go away, so as with the roots, we don't
        // even need to open a handle.
        Local_Value::FromSlot(*IndirectHandleBase::slot_const(this as *const IndirectHandleBase))
    }
}

impl Eternal_Object {
    #[inline]
    pub unsafe fn Set_Object(this: *mut Self, isolate: *mut Isolate, handle: Local_Object) {
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) =
            Eternalize(isolate, Local_Value::op_deref(&Local_Object::UnsafeAs_Value(&raw const handle)));
    }
}

impl Eternal_Value {
    #[inline]
    pub unsafe fn Set_Number(this: *mut Self, isolate: *mut Isolate, handle: Local_Number) {
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) =
            Eternalize(isolate, Local_Value::op_deref(&Local_Number::UnsafeAs_Value(&raw const handle)));
    }

    #[inline]
    pub unsafe fn Set_Object(this: *mut Self, isolate: *mut Isolate, handle: Local_Object) {
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) =
            Eternalize(isolate, Local_Value::op_deref(&Local_Object::UnsafeAs_Value(&raw const handle)));
    }
}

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
pub struct PersistentBase_ArrayBufferBase {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentBase_CppHeapExternal {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentBase_Number {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentBase_UnboundScript {
    pub base: IndirectHandleBase,
}

impl PersistentBase_ArrayBuffer {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local_ArrayBuffer {
        Local_ArrayBuffer::New_PersistentBase_ArrayBuffer_ref(isolate, this)
    }
}

impl PersistentBase_SharedArrayBuffer {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local_SharedArrayBuffer {
        Local_SharedArrayBuffer::New_PersistentBase_SharedArrayBuffer_ref(isolate, this)
    }
}

impl PersistentBase_UnboundScript {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local_UnboundScript {
        Local_UnboundScript::New_PersistentBase_UnboundScript_ref(isolate, this)
    }
}

impl PersistentBase_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local_WasmModuleObject {
        Local_WasmModuleObject::New_PersistentBase_WasmModuleObject_ref(isolate, this)
    }
}

impl PersistentBase_ArrayBuffer {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl v8_PersistentBase_Script_834a7 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl PersistentBase_SharedArrayBuffer {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl PersistentBase_UnboundScript {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl PersistentBase_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }
}

impl PersistentBase_ArrayBufferBase {
    #[inline(always)]
    pub unsafe fn new(location: *mut usize) -> Self { Self { base: IndirectHandleBase::new_usize_ptr(location) } }
}

impl PersistentBase_CppHeapExternal {
    #[inline(always)]
    pub unsafe fn new(location: *mut usize) -> Self { Self { base: IndirectHandleBase::new_usize_ptr(location) } }
}

impl PersistentBase_Number {
    #[inline(always)]
    pub unsafe fn new(location: *mut usize) -> Self { Self { base: IndirectHandleBase::new_usize_ptr(location) } }
}

// *
// Default traits for Persistent. This class does not allow
// use of the copy constructor or assignment operator.
// At present kResetInDestructor is not set, but that will change in a future
// version.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonCopyablePersistentTraits_FixedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonCopyablePersistentTraits_Message {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonCopyablePersistentTraits_RegExp {
    pub _empty: u8,
}

impl NonCopyablePersistentTraits_FixedArray {
    pub const kResetInDestructor: bool = false;
}

impl NonCopyablePersistentTraits_Message {
    pub const kResetInDestructor: bool = false;
}

impl NonCopyablePersistentTraits_RegExp {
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
pub struct Persistent_FixedArray {
    pub base: PersistentBase_FixedArray,
}

impl rt::Destroy for Persistent_FixedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut Persistent_FixedArray) { Persistent_FixedArray::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Persistent_Message {
    pub base: PersistentBase_Message,
}

impl rt::Destroy for Persistent_Message {
    #[inline(always)]
    unsafe fn destroy(this: *mut Persistent_Message) { Persistent_Message::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Persistent_RegExp {
    pub base: PersistentBase_RegExp,
}

impl Persistent_FixedArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: PersistentBase_FixedArray::new() } }
}

impl Persistent_RegExp {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: PersistentBase_RegExp::new() } }
}

impl Persistent_FixedArray {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        if NonCopyablePersistentTraits_FixedArray::kResetInDestructor {
            PersistentBase_FixedArray::Reset(this as *mut PersistentBase_FixedArray);
        }
    }
}

impl Persistent_Message {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        if NonCopyablePersistentTraits_Message::kResetInDestructor {
            PersistentBase_Message::Reset(this as *mut PersistentBase_Message);
        }
    }
}

impl Persistent_RegExp {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        if NonCopyablePersistentTraits_RegExp::kResetInDestructor {
            PersistentBase_RegExp::Reset(this as *mut PersistentBase_RegExp);
        }
    }
}

// *
// A PersistentBase which has move semantics.
//
// Note: Persistent class hierarchy is subject to future changes.
impl rt::Destroy for Global_ArrayBuffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Global_ArrayBuffer) { Global_ArrayBuffer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Global_ArrayBufferBase {
    pub base: PersistentBase_ArrayBufferBase,
}

impl rt::Destroy for Global_ArrayBufferBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut Global_ArrayBufferBase) { Global_ArrayBufferBase::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Global_CppHeapExternal {
    pub base: PersistentBase_CppHeapExternal,
}

impl rt::Destroy for Global_CppHeapExternal {
    #[inline(always)]
    unsafe fn destroy(this: *mut Global_CppHeapExternal) { Global_CppHeapExternal::dtor(this) }
}

impl rt::Destroy for Global_FixedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut Global_FixedArray) { Global_FixedArray::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Global_Number {
    pub base: PersistentBase_Number,
}

impl rt::Destroy for Global_Number {
    #[inline(always)]
    unsafe fn destroy(this: *mut Global_Number) { Global_Number::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Global_UnboundScript {
    pub base: PersistentBase_UnboundScript,
}

impl rt::Destroy for Global_UnboundScript {
    #[inline(always)]
    unsafe fn destroy(this: *mut Global_UnboundScript) { Global_UnboundScript::dtor(this) }
}

impl rt::Destroy for Global_WasmModuleObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut Global_WasmModuleObject) { Global_WasmModuleObject::dtor(this) }
}

impl Global_ArrayBuffer {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: PersistentBase_ArrayBuffer::new() } }
}

impl v8_Global_Script_b5d96 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: v8_PersistentBase_Script_834a7::new() } }
}

impl Global_SharedArrayBuffer {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: PersistentBase_SharedArrayBuffer::new() } }
}

impl Global_UnboundScript {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: PersistentBase_UnboundScript::new() } }
}

impl Global_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: PersistentBase_WasmModuleObject::new() } }
}

impl Global_ArrayBufferBase {
    // *
    // Construct a Global from a Local with automatic up casting.
    // When the Local is non-empty, a new storage cell is created
    // pointing to the same object, and no flags are set.
    #[inline(always)]
    pub unsafe fn new_ArrayBufferBase(isolate: *mut Isolate, that: Local_ArrayBufferBase) -> Self {
        Self {
            base: PersistentBase_ArrayBufferBase::new(PersistentBase_ArrayBufferBase::New(
                isolate,
                IndirectHandleBase::value_ArrayBufferBase_0(&raw const that.base.base),
            )),
        }
    }
}

impl Global_CppHeapExternal {
    #[inline(always)]
    pub unsafe fn new_CppHeapExternal(isolate: *mut Isolate, that: Local_CppHeapExternal) -> Self {
        Self {
            base: PersistentBase_CppHeapExternal::new(PersistentBase_CppHeapExternal::New(
                isolate,
                IndirectHandleBase::value_CppHeapExternal_0(&raw const that.base.base),
            )),
        }
    }
}

impl Global_Number {
    #[inline(always)]
    pub unsafe fn new_Number(isolate: *mut Isolate, that: Local_Number) -> Self {
        Self {
            base: PersistentBase_Number::new(PersistentBase_Number::New(
                isolate,
                IndirectHandleBase::value_Number_0(&raw const that.base.base),
            )),
        }
    }
}

impl Global_ArrayBufferBase {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        PersistentBase_ArrayBufferBase::Reset(this as *mut PersistentBase_ArrayBufferBase);
    }
}

impl Global_CppHeapExternal {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        PersistentBase_CppHeapExternal::Reset(this as *mut PersistentBase_CppHeapExternal);
    }
}

impl Global_Number {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) { PersistentBase_Number::Reset(this as *mut PersistentBase_Number); }
}

impl Global_UnboundScript {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        PersistentBase_UnboundScript::Reset(this as *mut PersistentBase_UnboundScript);
    }
}

impl PersistentBase_ArrayBufferBase {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut ArrayBufferBase) -> *mut usize {
        if ValueHelper::IsEmpty_ArrayBufferBase(that) {
            return std::ptr::null_mut::<usize>();
        }
        GlobalizeReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::ValueAsAddress_ArrayBufferBase(that),
        )
    }
}

impl PersistentBase_CppHeapExternal {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut CppHeapExternal) -> *mut usize {
        if ValueHelper::IsEmpty_CppHeapExternal(that) {
            return std::ptr::null_mut::<usize>();
        }
        GlobalizeReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::ValueAsAddress_CppHeapExternal(that),
        )
    }
}

impl PersistentBase_Number {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut Number) -> *mut usize {
        if ValueHelper::IsEmpty_Number(that) {
            return std::ptr::null_mut::<usize>();
        }
        GlobalizeReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::ValueAsAddress_Number(that),
        )
    }
}

impl PersistentBase_UnboundScript {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut UnboundScript) -> *mut usize {
        if ValueHelper::IsEmpty_UnboundScript(that) {
            return std::ptr::null_mut::<usize>();
        }
        GlobalizeReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::ValueAsAddress_UnboundScript(that),
        )
    }
}

impl PersistentBase_String_ {
    #[inline(always)]
    pub unsafe fn IsWeak(this: *const Self) -> bool {
        if (*this).base.IsEmpty() {
            return false;
        }
        Internals::GetNodeState(*IndirectHandleBase::slot_const(this as *const IndirectHandleBase)) as i32
            == Internals::kNodeStateIsWeakValue
    }
}

impl PersistentBase_ArrayBufferBase {
    #[inline(always)]
    pub unsafe fn Reset(this: *mut Self) {
        if (*this).base.IsEmpty() {
            return;
        }
        DisposeGlobal(*IndirectHandleBase::slot(this as *mut IndirectHandleBase));
        IndirectHandleBase::Clear(this as *mut IndirectHandleBase);
    }
}

impl PersistentBase_CppHeapExternal {
    #[inline(always)]
    pub unsafe fn Reset(this: *mut Self) {
        if (*this).base.IsEmpty() {
            return;
        }
        DisposeGlobal(*IndirectHandleBase::slot(this as *mut IndirectHandleBase));
        IndirectHandleBase::Clear(this as *mut IndirectHandleBase);
    }
}

impl PersistentBase_Number {
    #[inline(always)]
    pub unsafe fn Reset(this: *mut Self) {
        if (*this).base.IsEmpty() {
            return;
        }
        DisposeGlobal(*IndirectHandleBase::slot(this as *mut IndirectHandleBase));
        IndirectHandleBase::Clear(this as *mut IndirectHandleBase);
    }
}

impl PersistentBase_UnboundScript {
    #[inline(always)]
    pub unsafe fn Reset(this: *mut Self) {
        if (*this).base.IsEmpty() {
            return;
        }
        DisposeGlobal(*IndirectHandleBase::slot(this as *mut IndirectHandleBase));
        IndirectHandleBase::Clear(this as *mut IndirectHandleBase);
    }
}

impl PersistentBase_ArrayBuffer {
    #[inline(always)]
    pub unsafe fn Reset_ArrayBuffer(this: *mut Self, isolate: *mut Isolate, other: *const Local_ArrayBuffer) {
        Self::Reset(this);
        if (*other).base.base.IsEmpty() {
            return;
        }
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) =
            Self::New(isolate, Local_ArrayBuffer::op_deref(other));
    }
}

impl PersistentBase_Message {
    #[inline(always)]
    pub unsafe fn Reset_Message(this: *mut Self, isolate: *mut Isolate, other: *const Local_Message) {
        Self::Reset(this);
        if (*other).base.base.IsEmpty() {
            return;
        }
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) = Self::New(isolate, Local_Message::op_deref(other));
    }
}

impl PersistentBase_Object {
    #[inline(always)]
    pub unsafe fn Reset_WasmModuleObject(this: *mut Self, isolate: *mut Isolate, other: *const Local_WasmModuleObject) {
        Self::Reset(this);
        if (*other).base.base.IsEmpty() {
            return;
        }
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) =
            Self::New(isolate, Local_WasmModuleObject::op_deref(other) as *mut Object);
    }
}

impl PersistentBase_SharedArrayBuffer {
    #[inline(always)]
    pub unsafe fn Reset_SharedArrayBuffer(
        this: *mut Self,
        isolate: *mut Isolate,
        other: *const Local_SharedArrayBuffer,
    ) {
        Self::Reset(this);
        if (*other).base.base.IsEmpty() {
            return;
        }
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) =
            Self::New(isolate, Local_SharedArrayBuffer::op_deref(other));
    }
}

impl PersistentBase_UnboundScript {
    #[inline(always)]
    pub unsafe fn Reset_UnboundScript(this: *mut Self, isolate: *mut Isolate, other: *const Local_UnboundScript) {
        Self::Reset(this);
        if (*other).base.base.IsEmpty() {
            return;
        }
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) =
            Self::New(isolate, Local_UnboundScript::op_deref(other));
    }
}

impl PersistentBase_Value {
    #[inline(always)]
    pub unsafe fn Reset_Number(this: *mut Self, isolate: *mut Isolate, other: *const Local_Number) {
        Self::Reset(this);
        if (*other).base.base.IsEmpty() {
            return;
        }
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) =
            Self::New(isolate, Local_Number::op_deref(other) as *mut Value);
    }

    #[inline(always)]
    pub unsafe fn Reset_String_(this: *mut Self, isolate: *mut Isolate, other: *const Local_String_) {
        Self::Reset(this);
        if (*other).base.base.IsEmpty() {
            return;
        }
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) =
            Self::New(isolate, Local_String_::op_deref(other) as *mut Value);
    }
}

impl PersistentBase_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn Reset_WasmModuleObject(this: *mut Self, isolate: *mut Isolate, other: *const Local_WasmModuleObject) {
        Self::Reset(this);
        if (*other).base.base.IsEmpty() {
            return;
        }
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) =
            Self::New(isolate, Local_WasmModuleObject::op_deref(other));
    }
}

impl PersistentBase_Number {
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

impl PersistentBase_Object {
    #[inline(always)]
    pub unsafe fn SetWeak_FlagAndHandles(
        this: *mut Self,
        parameter: *mut FlagAndHandles,
        callback: Option<unsafe fn(*const WeakCallbackInfo_FlagAndHandles)>,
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

impl PersistentBase_FixedArray {
    #[inline(always)]
    pub unsafe fn SetWeak(this: *mut Self) { MakeWeak(IndirectHandleBase::slot(this as *mut IndirectHandleBase)); }
}

impl PersistentBase_String_ {
    #[inline(always)]
    pub unsafe fn SetWeak(this: *mut Self) { MakeWeak(IndirectHandleBase::slot(this as *mut IndirectHandleBase)); }
}

impl v8_PersistentBase_Script_92194 {
    #[inline(always)]
    pub unsafe fn SetWeak(this: *mut Self) { MakeWeak(IndirectHandleBase::slot(this as *mut IndirectHandleBase)); }
}
