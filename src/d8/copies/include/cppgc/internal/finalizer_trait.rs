// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/finalizer-trait.h

use crate::include::cppgc::internal::finalizer_trait::{FinalizerTrait, FinalizerTraitImpl, FinalizerTraitImplDestructor};
use crate::src::d8::d8_console::{D8Console, D8ConsoleVtable};

impl FinalizerTraitImplDestructor<D8Console> {
    #[inline]
    pub unsafe fn call_d8_console(obj: *mut rt::c_void) {
        ((**(obj as *const *const D8ConsoleVtable)).destroy)(obj as *mut D8Console);
    }
}

impl FinalizerTraitImpl<D8Console> {
    #[inline]
    pub unsafe fn finalize_d8_console(obj: *mut rt::c_void) {
        FinalizerTraitImplDestructor::<D8Console>::call_d8_console(obj);
    }
}

impl FinalizerTrait<D8Console> {
    #[inline]
    pub unsafe fn finalize_d8_console(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<D8Console>::finalize_d8_console(obj);
    }
}
