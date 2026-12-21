// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/finalizer-trait.h

use crate::include::cppgc::internal::finalizer_trait::{FinalizerTrait, FinalizerTraitImplDestructor};
use crate::test_::cctest::test_api_array_buffer::TestArrayBufferDetachCallbackWrappedWrapper;
use rt::{Place as _, Ptr, Text as _};

impl FinalizerTraitImplDestructor<TestArrayBufferDetachCallbackWrappedWrapper> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) {
        obj.cast::<TestArrayBufferDetachCallbackWrappedWrapper>().dyn_destroy();
    }
}

impl FinalizerTrait<TestArrayBufferDetachCallbackWrappedWrapper> {
    pub unsafe fn finalize_plain_test_array_buffer_detach_callback_wrapped_wrapper(p0: *mut rt::c_void) {
        Self::finalize(Ptr::new(p0))
    }
}
