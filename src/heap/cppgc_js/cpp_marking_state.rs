// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-js/cpp-marking-state.h

use crate::lib::memory::{NewWithNativeModule, default_delete, unique_ptr};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marking_state::MarkingStateBase;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppMarkingState {
    pub owned_marking_state: unique_ptr<MarkingStateBase, default_delete<MarkingStateBase>>,
    pub marking_state: Ptr<MarkingStateBase>,
}

impl CppMarkingState {
    #[inline]
    pub unsafe fn destroy(&self) { self.owned_marking_state.destroy::<(), (), (), ()>(); }

    #[inline]
    pub unsafe fn new(main_thread_marking_state: Ptr<MarkingStateBase>) -> Self {
        Self { owned_marking_state: unique_ptr::from_ptrrtcvoid(Ptr::null()), marking_state: main_thread_marking_state }
    }

    #[inline]
    pub unsafe fn from_unique_ptr(
        mut concurrent_marking_state: unique_ptr<MarkingStateBase, default_delete<MarkingStateBase>>,
    ) -> Self {
        let _concurrent_marking_state = rt::guard(concurrent_marking_state.p());
        let mut this = Self {
            owned_marking_state: unique_ptr::new_move(concurrent_marking_state.p()),
            marking_state: Ptr::null(),
        };
        this.marking_state = this.owned_marking_state.deref();
        this
    }

    #[inline]
    pub unsafe fn publish(&self) { self.marking_state.dyn_publish(); }

    #[inline(always)]
    pub unsafe fn mark_and_push(&self, instance: Ptr<rt::c_void>) {
        self.marking_state.mark_and_push(HeapObjectHeader::from_object_mut(instance));
    }

    #[inline]
    pub unsafe fn is_local_empty(&self) -> bool { self.marking_state.marking_worklist().is_local_empty() }
}

rt::forward!(CppMarkingState as NewWithNativeModule<unique_ptr<MarkingStateBase, default_delete<MarkingStateBase>>>: new(concurrent_marking_state: unique_ptr<MarkingStateBase, default_delete<MarkingStateBase>>) -> Self = Self::from_unique_ptr);
