// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-persistent-handle.h

use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local_Object, v8_Local_Script_c65f6};
use crate::include::v8_persistent_handle::{
    PersistentBase_Context, PersistentBase_Object, PersistentBase_String_, PersistentBase_Value, Persistent_Context,
    Persistent_Value, v8_Global_Script_b5d96, v8_PersistentBase_Script_834a7,
};
use crate::src::api::api::MakeWeak;

// *
// Default traits for Persistent. This class does not allow
// use of the copy constructor or assignment operator.
// At present kResetInDestructor is not set, but that will change in a future
// version.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonCopyablePersistentTraits_Object {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonCopyablePersistentTraits_String_ {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonCopyablePersistentTraits_Value {
    pub _empty: u8,
}

impl NonCopyablePersistentTraits_Object {
    pub const kResetInDestructor: bool = false;
}

impl NonCopyablePersistentTraits_String_ {
    pub const kResetInDestructor: bool = false;
}

impl NonCopyablePersistentTraits_Value {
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
impl rt::Destroy for Persistent_Context {
    #[inline(always)]
    unsafe fn destroy(this: *mut Persistent_Context) { Persistent_Context::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Persistent_Object {
    pub base: PersistentBase_Object,
}

impl rt::Destroy for Persistent_Object {
    #[inline(always)]
    unsafe fn destroy(this: *mut Persistent_Object) { Persistent_Object::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Persistent_String_ {
    pub base: PersistentBase_String_,
}

impl rt::Destroy for Persistent_String_ {
    #[inline(always)]
    unsafe fn destroy(this: *mut Persistent_String_) { Persistent_String_::dtor(this) }
}

impl rt::Destroy for Persistent_Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut Persistent_Value) { Persistent_Value::dtor(this) }
}

impl Persistent_Context {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: PersistentBase_Context::new() } }
}

impl Persistent_String_ {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: PersistentBase_String_::new() } }
}

impl Persistent_Value {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: PersistentBase_Value::new() } }
}

impl Persistent_Object {
    // *
    // Construct a Persistent from a Local with automatic up casting.
    // When the Local is non-empty, a new storage cell is created
    // pointing to the same object, and no flags are set.
    #[inline(always)]
    pub unsafe fn new_Object(isolate: *mut Isolate, that: Local_Object) -> Self {
        Self {
            base: PersistentBase_Object::new_usize_ptr(PersistentBase_Object::New(
                isolate,
                IndirectHandleBase::value_Object_0(&raw const that.base.base),
            )),
        }
    }

    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        if NonCopyablePersistentTraits_Object::kResetInDestructor {
            PersistentBase_Object::Reset(this as *mut PersistentBase_Object);
        }
    }
}

impl Persistent_String_ {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        if NonCopyablePersistentTraits_String_::kResetInDestructor {
            PersistentBase_String_::Reset(this as *mut PersistentBase_String_);
        }
    }
}

impl Persistent_Value {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        if NonCopyablePersistentTraits_Value::kResetInDestructor {
            PersistentBase_Value::Reset(this as *mut PersistentBase_Value);
        }
    }
}

// *
// A PersistentBase which has move semantics.
//
// Note: Persistent class hierarchy is subject to future changes.
impl rt::Destroy for v8_Global_Script_b5d96 {
    #[inline(always)]
    unsafe fn destroy(this: *mut v8_Global_Script_b5d96) { v8_Global_Script_b5d96::dtor(this) }
}

impl v8_PersistentBase_Script_834a7 {
    #[inline(always)]
    pub unsafe fn Reset_Script(this: *mut Self, isolate: *mut Isolate, other: *const v8_Local_Script_c65f6) {
        Self::Reset(this);
        if (*other).base.base.IsEmpty() {
            return;
        }
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) =
            Self::New(isolate, v8_Local_Script_c65f6::op_deref(other));
    }
}

impl PersistentBase_Object {
    #[inline(always)]
    pub unsafe fn SetWeak(this: *mut Self) { MakeWeak(IndirectHandleBase::slot(this as *mut IndirectHandleBase)); }
}
