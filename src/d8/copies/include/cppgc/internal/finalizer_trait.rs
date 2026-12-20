// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/finalizer-trait.h

use crate::include::cppgc::internal::finalizer_trait::{FinalizerTrait, FinalizerTraitImpl, FinalizerTraitImpl_Destructor};
use crate::src::d8::d8_console::{D8Console, D8Console_vtable};

impl FinalizerTraitImpl_Destructor<D8Console> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_8aad4(obj: *mut rt::c_void) {
        ((**(obj as *const *const D8Console_vtable)).destroy)(obj as *mut D8Console);
    }
}

impl FinalizerTraitImpl<D8Console> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_ef595(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<D8Console>::internal_Call_void_ptr_8aad4(obj);
    }
}

impl FinalizerTrait<D8Console> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_0daa4(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<D8Console>::internal_Finalize_void_ptr_ef595(obj);
    }
}
