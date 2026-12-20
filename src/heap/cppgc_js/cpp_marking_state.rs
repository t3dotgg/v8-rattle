// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-js/cpp-marking-state.h

use std::ptr;
use crate::include::v8_maybe::Dtor;
use crate::lib::memory::{NewWithNativeModule, default_delete, unique_ptr};
use crate::src::heap::base::worklist::WorklistLocal;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marking_state::MarkingStateBase;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppMarkingState {
    pub owned_marking_state: unique_ptr<MarkingStateBase, default_delete<MarkingStateBase>>,
    pub marking_state: *mut MarkingStateBase,
}

impl CppMarkingState {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { unique_ptr::destroy::<(), (), ()>(&raw mut (*this).owned_marking_state); }
}

rt::forward!(CppMarkingState as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

impl CppMarkingState {
    #[inline]
    pub unsafe fn new(main_thread_marking_state: *mut MarkingStateBase) -> Self {
        Self {
            owned_marking_state: unique_ptr::from_mutrtcvoid(ptr::null_mut()),
            marking_state: main_thread_marking_state,
        }
    }

    #[inline]
    pub unsafe fn from_unique_ptr(
        mut concurrent_marking_state: unique_ptr<MarkingStateBase, default_delete<MarkingStateBase>>,
    ) -> Self {
        let _concurrent_marking_state = rt::guard(&raw mut concurrent_marking_state);
        let mut this = Self {
            owned_marking_state: unique_ptr::new_move(&raw mut concurrent_marking_state),
            marking_state: ptr::null_mut(),
        };
        this.marking_state = this.owned_marking_state.deref();
        this
    }

    #[inline]
    pub unsafe fn publish(this: *mut Self) { MarkingStateBase::dyn_publish((*this).marking_state); }

    #[inline(always)]
    pub unsafe fn mark_and_push(this: *mut Self, instance: *mut rt::c_void) {
        MarkingStateBase::mark_and_push((*this).marking_state, HeapObjectHeader::from_object_mut(instance));
    }

    #[inline]
    pub unsafe fn is_local_empty(this: *const Self) -> bool {
        WorklistLocal::is_local_empty(MarkingStateBase::marking_worklist((*this).marking_state))
    }
}

rt::forward!(CppMarkingState as NewWithNativeModule<unique_ptr<MarkingStateBase, default_delete<MarkingStateBase>>>: new(concurrent_marking_state: unique_ptr<MarkingStateBase, default_delete<MarkingStateBase>>) -> Self = Self::from_unique_ptr);
