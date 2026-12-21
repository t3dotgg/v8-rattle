// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/finalizer-trait.h

use crate::include::cppgc::internal::finalizer_trait::{FinalizerTrait, FinalizerTraitImplDestructor};
use crate::src::d8::d8_console::D8Console;
use rt::{Place as _, Ptr, Text as _};

impl FinalizerTraitImplDestructor<D8Console> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<D8Console>().dyn_destroy(); }
}

impl FinalizerTrait<D8Console> {
    pub unsafe fn finalize_plain_d8_console(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}
