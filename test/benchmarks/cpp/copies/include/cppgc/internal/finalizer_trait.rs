// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/finalizer-trait.h

use crate::test_::benchmarks::cpp::bindings::{
    ManagedGlobalWrappable, ManagedGlobalWrappable_vtable, ManagedWrappableValue, ManagedWrappableValue_vtable,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_ManagedGlobalWrappable_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_ManagedWrappableValue_1 {
    pub _empty: u8,
}

// Dispatch to regular destructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_ManagedGlobalWrappable_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_ManagedWrappableValue_1_Destructor {
    pub _empty: u8,
}

impl FinalizerTraitImpl_ManagedGlobalWrappable_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) {
        ((**(obj as *const *const ManagedGlobalWrappable_vtable)).destroy)(obj as *mut ManagedGlobalWrappable);
    }
}

impl FinalizerTraitImpl_ManagedWrappableValue_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) {
        ((**(obj as *const *const ManagedWrappableValue_vtable)).destroy)(obj as *mut ManagedWrappableValue);
    }
}

impl FinalizerTraitImpl_ManagedGlobalWrappable_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_ManagedGlobalWrappable_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_ManagedWrappableValue_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_ManagedWrappableValue_1_Destructor::Call(obj); }
}

// The FinalizerTrait is used to determine if a type requires finalization and
// what finalization means.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_ManagedGlobalWrappable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_ManagedWrappableValue {
    pub _empty: u8,
}

impl FinalizerTrait_ManagedGlobalWrappable {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_ManagedGlobalWrappable_1::Finalize(obj); }
}

impl FinalizerTrait_ManagedWrappableValue {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_ManagedWrappableValue_1::Finalize(obj); }
}
