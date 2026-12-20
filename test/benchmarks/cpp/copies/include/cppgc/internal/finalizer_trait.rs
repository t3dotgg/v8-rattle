// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/finalizer-trait.h

use crate::include::cppgc::internal::finalizer_trait::{FinalizerTrait, FinalizerTraitImpl, FinalizerTraitImplDestructor};
use crate::test_::benchmarks::cpp::bindings::{
    ManagedGlobalWrappable, ManagedGlobalWrappableVtable, ManagedWrappableValue, ManagedWrappableValueVtable,
};

impl FinalizerTraitImplDestructor<ManagedGlobalWrappable> {
    #[inline]
    pub unsafe fn call_managed_global_wrappable(obj: *mut rt::c_void) {
        ((**(obj as *const *const ManagedGlobalWrappableVtable)).destroy)(obj as *mut ManagedGlobalWrappable);
    }
}

impl FinalizerTraitImplDestructor<ManagedWrappableValue> {
    #[inline]
    pub unsafe fn call_managed_wrappable_value(obj: *mut rt::c_void) {
        ((**(obj as *const *const ManagedWrappableValueVtable)).destroy)(obj as *mut ManagedWrappableValue);
    }
}

impl FinalizerTraitImpl<ManagedGlobalWrappable> {
    #[inline]
    pub unsafe fn finalize_managed_global_wrappable(obj: *mut rt::c_void) {
        FinalizerTraitImplDestructor::<ManagedGlobalWrappable>::call_managed_global_wrappable(obj);
    }
}

impl FinalizerTraitImpl<ManagedWrappableValue> {
    #[inline]
    pub unsafe fn finalize_managed_wrappable_value(obj: *mut rt::c_void) {
        FinalizerTraitImplDestructor::<ManagedWrappableValue>::call_managed_wrappable_value(obj);
    }
}

impl FinalizerTrait<ManagedGlobalWrappable> {
    #[inline]
    pub unsafe fn finalize_managed_global_wrappable(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<ManagedGlobalWrappable>::finalize_managed_global_wrappable(obj);
    }
}

impl FinalizerTrait<ManagedWrappableValue> {
    #[inline]
    pub unsafe fn finalize_managed_wrappable_value(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<ManagedWrappableValue>::finalize_managed_wrappable_value(obj);
    }
}
