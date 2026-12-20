// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-persistent-handle.h

use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_internal::HandleHelper;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local_ArrayBuffer, Local_Message, Local_SharedArrayBuffer, Local_WasmModuleObject};
use crate::include::v8_persistent_handle::{
    Global_Context, Global_Function, Global_Promise, Global_Resolver, Global_SharedArrayBuffer, Global_Value,
    Global_WasmModuleObject, PersistentBase_ArrayBuffer, PersistentBase_Context, PersistentBase_Function,
    PersistentBase_FunctionTemplate, PersistentBase_Message, PersistentBase_Module, PersistentBase_ObjectTemplate,
    PersistentBase_Private, PersistentBase_Promise, PersistentBase_SharedArrayBuffer, PersistentBase_Value,
    PersistentBase_WasmModuleObject, Persistent_ObjectTemplate,
};
use crate::src::api::api::{AnnotateStrongRetainer, MoveGlobalReference};

impl PersistentBase_Message {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local_Message {
        Local_Message::New_PersistentBase_Message_ref(isolate, this)
    }
}

impl PersistentBase_Module {
    #[inline(always)]
    pub unsafe fn op_eq_Module(this: *const Self, that: *const Self) -> bool {
        HandleHelper::EqualHandles_28af(this, that)
    }
}

impl PersistentBase_ArrayBuffer {
    #[inline(always)]
    pub unsafe fn op_eq_ArrayBuffer(this: *const Self, that: *const Local_ArrayBuffer) -> bool {
        HandleHelper::EqualHandles_90ed(this, that)
    }
}

impl PersistentBase_SharedArrayBuffer {
    #[inline(always)]
    pub unsafe fn op_eq_SharedArrayBuffer(this: *const Self, that: *const Local_SharedArrayBuffer) -> bool {
        HandleHelper::EqualHandles_e879(this, that)
    }
}

impl PersistentBase_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn op_eq_WasmModuleObject(this: *const Self, that: *const Local_WasmModuleObject) -> bool {
        HandleHelper::EqualHandles_ed34(this, that)
    }
}

impl PersistentBase_Message {
    #[inline(always)]
    pub unsafe fn new(location: *mut usize) -> Self { Self { base: IndirectHandleBase::new_usize_ptr(location) } }
}

impl PersistentBase_SharedArrayBuffer {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

impl PersistentBase_WasmModuleObject {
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
pub struct NonCopyablePersistentTraits_Function {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonCopyablePersistentTraits_FunctionTemplate {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonCopyablePersistentTraits_Private {
    pub _empty: u8,
}

impl NonCopyablePersistentTraits_Function {
    pub const kResetInDestructor: bool = false;
}

impl NonCopyablePersistentTraits_FunctionTemplate {
    pub const kResetInDestructor: bool = false;
}

impl NonCopyablePersistentTraits_Private {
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
pub struct Persistent_Function {
    pub base: PersistentBase_Function,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Persistent_FunctionTemplate {
    pub base: PersistentBase_FunctionTemplate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Persistent_Private {
    pub base: PersistentBase_Private,
}

impl Persistent_Function {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: PersistentBase_Function::new() } }
}

impl Persistent_FunctionTemplate {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: PersistentBase_FunctionTemplate::new() } }
}

impl Persistent_ObjectTemplate {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: PersistentBase_ObjectTemplate::new() } }
}

impl Persistent_Private {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: PersistentBase_Private::new() } }
}

impl Persistent_Function {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        if NonCopyablePersistentTraits_Function::kResetInDestructor {
            PersistentBase_Function::Reset(this as *mut PersistentBase_Function);
        }
    }
}

impl Persistent_FunctionTemplate {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        if NonCopyablePersistentTraits_FunctionTemplate::kResetInDestructor {
            PersistentBase_FunctionTemplate::Reset(this as *mut PersistentBase_FunctionTemplate);
        }
    }
}

impl Persistent_Private {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        if NonCopyablePersistentTraits_Private::kResetInDestructor {
            PersistentBase_Private::Reset(this as *mut PersistentBase_Private);
        }
    }
}

// *
// A PersistentBase which has move semantics.
//
// Note: Persistent class hierarchy is subject to future changes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Global_Message {
    pub base: PersistentBase_Message,
}

impl rt::Destroy for Global_Message {
    #[inline(always)]
    unsafe fn destroy(this: *mut Global_Message) { Global_Message::dtor(this) }
}

impl rt::Destroy for Global_Resolver {
    #[inline(always)]
    unsafe fn destroy(this: *mut Global_Resolver) { Global_Resolver::dtor(this) }
}

impl Global_Message {
    // *
    // Construct a Global from a Local with automatic up casting.
    // When the Local is non-empty, a new storage cell is created
    // pointing to the same object, and no flags are set.
    #[inline(always)]
    pub unsafe fn new_Message(isolate: *mut Isolate, that: Local_Message) -> Self {
        Self {
            base: PersistentBase_Message::new(PersistentBase_Message::New(
                isolate,
                IndirectHandleBase::value_Message_0(&raw const that.base.base),
            )),
        }
    }
}

impl Global_SharedArrayBuffer {
    #[inline(always)]
    pub unsafe fn new_SharedArrayBuffer(isolate: *mut Isolate, that: Local_SharedArrayBuffer) -> Self {
        Self {
            base: PersistentBase_SharedArrayBuffer::new_usize_ptr(PersistentBase_SharedArrayBuffer::New(
                isolate,
                IndirectHandleBase::value_SharedArrayBuffer_0(&raw const that.base.base),
            )),
        }
    }
}

impl Global_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn new_WasmModuleObject(isolate: *mut Isolate, that: Local_WasmModuleObject) -> Self {
        Self {
            base: PersistentBase_WasmModuleObject::new_usize_ptr(PersistentBase_WasmModuleObject::New(
                isolate,
                IndirectHandleBase::value_WasmModuleObject_0(&raw const that.base.base),
            )),
        }
    }
}

impl Global_Context {
    // *
    // Construct a Global from a PersistentBase with automatic up casting.
    // When the Persistent is non-empty, a new storage cell is created
    // pointing to the same object, and no flags are set.
    #[inline(always)]
    pub unsafe fn new_Context_PersistentBase_Context_ref(
        isolate: *mut Isolate,
        that: *const PersistentBase_Context,
    ) -> Self {
        Self {
            base: PersistentBase_Context::new_usize_ptr(PersistentBase_Context::New(
                isolate,
                IndirectHandleBase::value_Context_0(that as *const IndirectHandleBase),
            )),
        }
    }
}

impl Global_Message {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) { PersistentBase_Message::Reset(this as *mut PersistentBase_Message); }
}

impl PersistentBase_Context {
    #[inline(always)]
    pub unsafe fn Reset_Context_PersistentBase_Context_ref(this: *mut Self, isolate: *mut Isolate, other: *const Self) {
        Self::Reset(this);
        if (*other).base.IsEmpty() {
            return;
        }
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) =
            Self::New(isolate, IndirectHandleBase::value_Context_0(other as *const IndirectHandleBase));
    }

    #[inline(always)]
    pub unsafe fn AnnotateStrongRetainer(this: *mut Self, label: *const i8) {
        AnnotateStrongRetainer(*IndirectHandleBase::slot(this as *mut IndirectHandleBase), label);
    }
}

impl Global_Message {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, other: *mut Self) {
        *(this as *mut PersistentBase_Message) =
            PersistentBase_Message::new(*IndirectHandleBase::slot(&raw mut (*other).base.base));
        if !(*other).base.base.IsEmpty() {
            MoveGlobalReference(
                IndirectHandleBase::slot(&raw mut (*other).base.base),
                IndirectHandleBase::slot(&raw mut (*this).base.base),
            );
            IndirectHandleBase::Clear(&raw mut (*other).base.base);
        }
    }
}

impl Global_SharedArrayBuffer {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, other: *mut Self) {
        *(this as *mut PersistentBase_SharedArrayBuffer) =
            PersistentBase_SharedArrayBuffer::new_usize_ptr(*IndirectHandleBase::slot(&raw mut (*other).base.base));
        if !(*other).base.base.IsEmpty() {
            MoveGlobalReference(
                IndirectHandleBase::slot(&raw mut (*other).base.base),
                IndirectHandleBase::slot(&raw mut (*this).base.base),
            );
            IndirectHandleBase::Clear(&raw mut (*other).base.base);
        }
    }
}

impl Global_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, other: *mut Self) {
        *(this as *mut PersistentBase_WasmModuleObject) =
            PersistentBase_WasmModuleObject::new_usize_ptr(*IndirectHandleBase::slot(&raw mut (*other).base.base));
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
    pub unsafe fn op_assign_Function(this: *mut Self, rhs: *mut Self) -> *mut Self {
        if this != rhs {
            PersistentBase_Function::Reset(this as *mut PersistentBase_Function);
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

impl Global_Message {
    #[inline(always)]
    pub unsafe fn op_assign_Message(this: *mut Self, rhs: *mut Self) -> *mut Self {
        if this != rhs {
            PersistentBase_Message::Reset(this as *mut PersistentBase_Message);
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

impl Global_Promise {
    #[inline(always)]
    pub unsafe fn op_assign_Promise(this: *mut Self, rhs: *mut Self) -> *mut Self {
        if this != rhs {
            PersistentBase_Promise::Reset(this as *mut PersistentBase_Promise);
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

impl Global_Value {
    #[inline(always)]
    pub unsafe fn op_assign_Value(this: *mut Self, rhs: *mut Self) -> *mut Self {
        if this != rhs {
            PersistentBase_Value::Reset(this as *mut PersistentBase_Value);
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
