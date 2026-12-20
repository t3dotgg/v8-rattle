// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-persistent-handle.h

use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local_Context, Local_Function, Local_Value};
use crate::include::v8_persistent_handle::{
    Global_Module, PersistentBase_Module, PersistentBase_ObjectTemplate, PersistentBase_Private,
};
use crate::src::api::api::{Eternalize, MoveGlobalReference};

// *
// Eternal handles are set-once handles that live for the lifetime of the
// isolate.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Eternal_Context {
    pub base: IndirectHandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Eternal_Function {
    pub base: IndirectHandleBase,
}

impl Eternal_Context {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }

    // *
    // Constructor for handling automatic up casting.
    #[inline(always)]
    pub unsafe fn ctor_Context(this: *mut Self, isolate: *mut Isolate, handle: Local_Context) {
        *(this as *mut IndirectHandleBase) = IndirectHandleBase::new();
        Self::Set_Context(this, isolate, handle);
    }
}

impl Eternal_Function {
    #[inline(always)]
    pub unsafe fn ctor_Function(this: *mut Self, isolate: *mut Isolate, handle: Local_Function) {
        *(this as *mut IndirectHandleBase) = IndirectHandleBase::new();
        Self::Set_Function(this, isolate, handle);
    }
}

impl Eternal_Context {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local_Context {
        // The eternal handle will never go away, so as with the roots, we don't
        // even need to open a handle.
        Local_Context::FromSlot(*IndirectHandleBase::slot_const(this as *const IndirectHandleBase))
    }
}

impl Eternal_Function {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local_Function {
        // The eternal handle will never go away, so as with the roots, we don't
        // even need to open a handle.
        Local_Function::FromSlot(*IndirectHandleBase::slot_const(this as *const IndirectHandleBase))
    }
}

impl Eternal_Context {
    #[inline]
    pub unsafe fn Set_Context(this: *mut Self, isolate: *mut Isolate, handle: Local_Context) {
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) =
            Eternalize(isolate, Local_Value::op_deref(&Local_Context::UnsafeAs_Value(&raw const handle)));
    }
}

impl Eternal_Function {
    #[inline]
    pub unsafe fn Set_Function(this: *mut Self, isolate: *mut Isolate, handle: Local_Function) {
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) =
            Eternalize(isolate, Local_Value::op_deref(&Local_Function::UnsafeAs_Value(&raw const handle)));
    }
}

impl PersistentBase_ObjectTemplate {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location) }
    }
}

// *
// A PersistentBase which has move semantics.
//
// Note: Persistent class hierarchy is subject to future changes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Global_Private {
    pub base: PersistentBase_Private,
}

impl Global_Private {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: PersistentBase_Private::new() } }

    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) { PersistentBase_Private::Reset(this as *mut PersistentBase_Private); }
}

impl Global_Module {
    #[inline(always)]
    pub unsafe fn op_assign_Module(this: *mut Self, rhs: *mut Self) -> *mut Self {
        if this != rhs {
            PersistentBase_Module::Reset(this as *mut PersistentBase_Module);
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
