// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/finalizer-trait.h

use crate::include::cppgc::internal::finalizer_trait::{FinalizerTrait, FinalizerTraitImpl, FinalizerTraitImpl_Destructor};
use crate::samples::cppgc::hello_world::Rope;

impl FinalizerTraitImpl_Destructor<Rope> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_81fb4(obj: *mut rt::c_void) { Rope::dtor(obj as *mut Rope); }
}

impl FinalizerTraitImpl<Rope> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_6e97f(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<Rope>::internal_Call_void_ptr_81fb4(obj);
    }
}

impl FinalizerTrait<Rope> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_2e09a(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<Rope>::internal_Finalize_void_ptr_6e97f(obj);
    }
}
