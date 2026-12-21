// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/finalizer-trait.h

use crate::include::cppgc::internal::finalizer_trait::{FinalizerTrait, FinalizerTraitImplDestructor};
use crate::test_::benchmarks::cpp::bindings::{ManagedGlobalWrappable, ManagedWrappableValue};
use rt::{Place as _, Ptr, Text as _};

impl FinalizerTraitImplDestructor<ManagedGlobalWrappable> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<ManagedGlobalWrappable>().dyn_destroy(); }
}

impl FinalizerTraitImplDestructor<ManagedWrappableValue> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<ManagedWrappableValue>().dyn_destroy(); }
}

impl FinalizerTrait<ManagedGlobalWrappable> {
    pub unsafe fn finalize_plain_managed_global_wrappable(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<ManagedWrappableValue> {
    pub unsafe fn finalize_plain_managed_wrappable_value(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}
