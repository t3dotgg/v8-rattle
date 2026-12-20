// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/finalizer-trait.h

use crate::include::cppgc::internal::finalizer_trait::{FinalizerTrait, FinalizerTraitImpl};
use crate::test_::inspector::devtools_session::DevToolsSession;

impl FinalizerTrait<DevToolsSession> {
    #[inline]
    pub unsafe fn finalize_dev_tools_session(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<DevToolsSession>::finalize(obj);
    }
}
