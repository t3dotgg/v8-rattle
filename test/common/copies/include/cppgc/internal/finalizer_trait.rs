// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/finalizer-trait.h

use crate::include::cppgc::internal::finalizer_trait::{FinalizerTrait, FinalizerTraitImpl, FinalizerTraitImpl_Destructor};
use crate::test_::inspector::devtools_session::{DevToolsSession, DevToolsSession_vtable};

impl FinalizerTraitImpl_Destructor<DevToolsSession> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_5ff5c(obj: *mut rt::c_void) {
        ((**(obj as *const *const DevToolsSession_vtable)).destroy)(obj as *mut DevToolsSession);
    }
}

impl FinalizerTraitImpl<DevToolsSession> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_c45fa(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<DevToolsSession>::internal_Call_void_ptr_5ff5c(obj);
    }
}

impl FinalizerTrait<DevToolsSession> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_9c402(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<DevToolsSession>::internal_Finalize_void_ptr_c45fa(obj);
    }
}
