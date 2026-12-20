// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/finalizer-trait.h

use crate::include::cppgc::internal::finalizer_trait::{FinalizerTrait, FinalizerTraitImpl};
use crate::test_::benchmarks::cpp::bindings::{ManagedGlobalWrappable, ManagedWrappableValue};

impl FinalizerTrait<ManagedGlobalWrappable> {
    #[inline]
    pub unsafe fn finalize_managed_global_wrappable(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<ManagedGlobalWrappable>::finalize(obj);
    }
}

impl FinalizerTrait<ManagedWrappableValue> {
    #[inline]
    pub unsafe fn finalize_managed_wrappable_value(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<ManagedWrappableValue>::finalize(obj);
    }
}
