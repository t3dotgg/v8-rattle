// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/finalizer-trait.h

use crate::include::cppgc::internal::finalizer_trait::{FinalizerTrait, FinalizerTraitImpl, FinalizerTraitImpl_Destructor};
use crate::test_::cctest::test_api_array_buffer::{
    TestArrayBuffer_DetachCallback_Wrapped_Wrapper, TestArrayBuffer_DetachCallback_Wrapped_Wrapper_vtable,
};

impl FinalizerTraitImpl_Destructor<TestArrayBuffer_DetachCallback_Wrapped_Wrapper> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_90e78(obj: *mut rt::c_void) {
        ((**(obj as *const *const TestArrayBuffer_DetachCallback_Wrapped_Wrapper_vtable)).destroy)(
            obj as *mut TestArrayBuffer_DetachCallback_Wrapped_Wrapper,
        );
    }
}

impl FinalizerTraitImpl<TestArrayBuffer_DetachCallback_Wrapped_Wrapper> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_39559(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<TestArrayBuffer_DetachCallback_Wrapped_Wrapper>::internal_Call_void_ptr_90e78(
            obj,
        );
    }
}

impl FinalizerTrait<TestArrayBuffer_DetachCallback_Wrapped_Wrapper> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_b8f57(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<TestArrayBuffer_DetachCallback_Wrapped_Wrapper>::internal_Finalize_void_ptr_39559(obj);
    }
}
