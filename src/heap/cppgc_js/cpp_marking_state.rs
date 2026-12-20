// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-js/cpp-marking-state.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::v8_inspector::New;
use crate::lib::memory::UniquePtrMarkingStateBase;
use crate::src::heap::base::worklist::WorklistLocal;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marking_state::{MarkingStateBase, MarkingStateBaseVtable};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppMarkingState {
    pub owned_marking_state: UniquePtrMarkingStateBase,
    pub marking_state: *mut MarkingStateBase,
}

impl CppMarkingState {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrMarkingStateBase::destroy::<(), (), ()>(&raw mut (*this).owned_marking_state);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for CppMarkingState {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CppMarkingState::destroy(this) }
}

impl CppMarkingState {
    #[inline]
    pub unsafe fn new(main_thread_marking_state: *mut MarkingStateBase) -> Self {
        Self {
            owned_marking_state: UniquePtrMarkingStateBase::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            marking_state: main_thread_marking_state,
        }
    }

    #[inline]
    pub unsafe fn from_unique_ptr(mut concurrent_marking_state: UniquePtrMarkingStateBase) -> Self {
        let _concurrent_marking_state = rt::guard(&raw mut concurrent_marking_state);
        let mut this = Self {
            owned_marking_state: UniquePtrMarkingStateBase::new_move(&raw mut concurrent_marking_state),
            marking_state: std::ptr::null_mut::<MarkingStateBase>(),
        };
        this.marking_state = this.owned_marking_state.deref();
        this
    }

    #[inline]
    pub unsafe fn publish(this: *mut Self) {
        ((**((*this).marking_state as *const *const MarkingStateBaseVtable)).publish)((*this).marking_state);
    }

    #[inline(always)]
    pub unsafe fn mark_and_push(this: *mut Self, instance: *mut rt::c_void) {
        MarkingStateBase::mark_and_push((*this).marking_state, HeapObjectHeader::from_object(instance));
    }

    #[inline]
    pub unsafe fn is_local_empty(this: *const Self) -> bool {
        WorklistLocal::<TraceDescriptor, 512>::is_local_empty(MarkingStateBase::marking_worklist((*this).marking_state))
    }
}

impl New<UniquePtrMarkingStateBase> for CppMarkingState {
    #[inline(always)]
    unsafe fn new(concurrent_marking_state: UniquePtrMarkingStateBase) -> Self {
        CppMarkingState::from_unique_ptr(concurrent_marking_state)
    }
}
