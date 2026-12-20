// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/finalizer-trait.h

use crate::include::cppgc::internal::finalizer_trait::{FinalizerTrait, FinalizerTraitImpl, FinalizerTraitImpl_Destructor};
use crate::test_::benchmarks::cpp::bindings::{
    ManagedGlobalWrappable, ManagedGlobalWrappable_vtable, ManagedWrappableValue, ManagedWrappableValue_vtable,
};

impl FinalizerTraitImpl_Destructor<ManagedGlobalWrappable> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_e9e77(obj: *mut rt::c_void) {
        ((**(obj as *const *const ManagedGlobalWrappable_vtable)).destroy)(obj as *mut ManagedGlobalWrappable);
    }
}

impl FinalizerTraitImpl_Destructor<ManagedWrappableValue> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_269d1(obj: *mut rt::c_void) {
        ((**(obj as *const *const ManagedWrappableValue_vtable)).destroy)(obj as *mut ManagedWrappableValue);
    }
}

impl FinalizerTraitImpl<ManagedGlobalWrappable> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_b96e3(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<ManagedGlobalWrappable>::internal_Call_void_ptr_e9e77(obj);
    }
}

impl FinalizerTraitImpl<ManagedWrappableValue> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_2adc4(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<ManagedWrappableValue>::internal_Call_void_ptr_269d1(obj);
    }
}

impl FinalizerTrait<ManagedGlobalWrappable> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_f5f53(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<ManagedGlobalWrappable>::internal_Finalize_void_ptr_b96e3(obj);
    }
}

impl FinalizerTrait<ManagedWrappableValue> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_2b601(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<ManagedWrappableValue>::internal_Finalize_void_ptr_2adc4(obj);
    }
}
