// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-js/cpp-marking-state.h

use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::lib::__memory::unique_ptr::unique_ptr_MarkingStateBase;
use crate::src::heap::base::worklist::Worklist_Local;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marking_state::{MarkingStateBase, MarkingStateBase_vtable};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppMarkingState {
    pub owned_marking_state_: unique_ptr_MarkingStateBase,
    pub marking_state_: *mut MarkingStateBase,
}

impl CppMarkingState {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_MarkingStateBase::__Cr_dtor_aaf88(&raw mut (*this).owned_marking_state_);
    }

    #[inline]
    pub unsafe fn new(main_thread_marking_state: *mut MarkingStateBase) -> Self {
        Self {
            owned_marking_state_: unique_ptr_MarkingStateBase::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            marking_state_: main_thread_marking_state,
        }
    }

    #[inline]
    pub unsafe fn new_unique_ptr_MarkingStateBase(mut concurrent_marking_state: unique_ptr_MarkingStateBase) -> Self {
        let _concurrent_marking_state = rt::guard(&raw mut concurrent_marking_state);
        let mut this = Self {
            owned_marking_state_: unique_ptr_MarkingStateBase::new(&raw mut concurrent_marking_state),
            marking_state_: std::ptr::null_mut::<MarkingStateBase>(),
        };
        this.marking_state_ = this.owned_marking_state_.op_deref();
        this
    }

    #[inline]
    pub unsafe fn Publish(this: *mut Self) {
        ((**((*this).marking_state_ as *const *const MarkingStateBase_vtable)).Publish)((*this).marking_state_);
    }

    #[inline(always)]
    pub unsafe fn MarkAndPush(this: *mut Self, instance: *mut rt::c_void) {
        MarkingStateBase::MarkAndPush(
            (*this).marking_state_,
            HeapObjectHeader::internal_FromObject_void_ptr_e86a1(instance),
        );
    }

    #[inline]
    pub unsafe fn IsLocalEmpty(this: *const Self) -> bool {
        Worklist_Local::<TraceDescriptor, 512>::IsLocalEmpty(MarkingStateBase::marking_worklist((*this).marking_state_))
    }
}
