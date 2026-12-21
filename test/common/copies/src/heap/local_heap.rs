// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/local-heap-inl.h

use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::ParkedScope;
use crate::test_::inspector::task_runner::GetNextClosure;
use rt::{Place as _, Ptr, Text as _};

impl LocalHeap {
    #[inline(always)]
    pub unsafe fn park_and_execute_callback_get_next_closure(&self, callback: GetNextClosure) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call();
    }
}
