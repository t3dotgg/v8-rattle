// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/finalizer-trait.h

use crate::include::cppgc::internal::finalizer_trait::{FinalizerTrait, FinalizerTraitImpl};
use crate::test_::cctest::test_api_array_buffer::TestArrayBufferDetachCallbackWrappedWrapper;

impl FinalizerTrait<TestArrayBufferDetachCallbackWrappedWrapper> {
    #[inline]
    pub unsafe fn finalize_test_array_buffer_detach_callback_wrapped_wrapper(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<TestArrayBufferDetachCallbackWrappedWrapper>::finalize(obj);
    }
}
