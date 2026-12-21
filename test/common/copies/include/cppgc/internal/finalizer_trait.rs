// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/finalizer-trait.h

use crate::include::cppgc::internal::finalizer_trait::{FinalizerTrait, FinalizerTraitImplDestructor};
use crate::test_::inspector::devtools_session::DevToolsSession;
use rt::{Place as _, Ptr, Text as _};

impl FinalizerTraitImplDestructor<DevToolsSession> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<DevToolsSession>().dyn_destroy(); }
}

impl FinalizerTrait<DevToolsSession> {
    pub unsafe fn finalize_plain_dev_tools_session(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}
