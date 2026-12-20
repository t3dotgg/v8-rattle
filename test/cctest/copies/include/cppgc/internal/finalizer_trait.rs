// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/finalizer-trait.h

use crate::test_::cctest::test_api_array_buffer::{
    TestArrayBuffer_DetachCallback_Wrapped_Wrapper, TestArrayBuffer_DetachCallback_Wrapped_Wrapper_vtable,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_Wrapper_1 {
    pub _empty: u8,
}

// Dispatch to regular destructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_Wrapper_1_Destructor {
    pub _empty: u8,
}

impl FinalizerTraitImpl_Wrapper_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) {
        ((**(obj as *const *const TestArrayBuffer_DetachCallback_Wrapped_Wrapper_vtable)).destroy)(
            obj as *mut TestArrayBuffer_DetachCallback_Wrapped_Wrapper,
        );
    }
}

impl FinalizerTraitImpl_Wrapper_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_Wrapper_1_Destructor::Call(obj); }
}

// The FinalizerTrait is used to determine if a type requires finalization and
// what finalization means.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_Wrapper {
    pub _empty: u8,
}

impl FinalizerTrait_Wrapper {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_Wrapper_1::Finalize(obj); }
}
