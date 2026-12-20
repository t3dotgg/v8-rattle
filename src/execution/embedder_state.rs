// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/embedder-state.cc, src/execution/embedder-state.h

use crate::include::v8_context::Context;
use crate::include::v8_embedder_state_scope::EmbedderStateTag;
use crate::include::v8_internal::kNullAddress;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::src::api::api::Utils;

impl EmbedderState {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, context: Local<Context>, tag: EmbedderStateTag) {
        (*this).isolate_ = isolate as *mut crate::src::execution::isolate::Isolate;
        (*this).tag_ = tag;
        (*this).native_context_address_ = kNullAddress;
        (*this).previous_embedder_state_ =
            crate::src::execution::isolate::Isolate::current_embedder_state((*this).isolate_);
        if !context.base.base.IsEmpty() {
            (*this).native_context_address_ = crate::src::objects::contexts::Context::native_context(
                Utils::OpenDirectHandle_Context_ptr(Local::<Context>::op_deref(&raw const context), false)
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow() as *const crate::src::objects::contexts::Context,
            )
            .base
            .address();
        }
        crate::src::execution::isolate::Isolate::set_current_embedder_state((*this).isolate_, this);
    }

    pub unsafe fn dtor(this: *mut Self) {
        crate::src::execution::isolate::Isolate::set_current_embedder_state(
            (*this).isolate_,
            (*this).previous_embedder_state_,
        );
    }

    pub unsafe fn OnMoveEvent(this: *mut Self, from: usize, to: usize) {
        let mut state = this;
        loop {
            if (*state).native_context_address_ == from {
                (*this).native_context_address_ = to;
            }
            state = (*state).previous_embedder_state_;
            if state.is_null() {
                break;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderState {
    pub isolate_: *mut crate::src::execution::isolate::Isolate,
    pub tag_: EmbedderStateTag,
    pub native_context_address_: usize,
    pub previous_embedder_state_: *mut EmbedderState,
}

impl rt::Destroy for EmbedderState {
    #[inline(always)]
    unsafe fn destroy(this: *mut EmbedderState) { EmbedderState::dtor(this) }
}

impl EmbedderState {
    #[inline]
    pub unsafe fn GetState(this: *const Self) -> EmbedderStateTag { (*this).tag_ }

    #[inline]
    pub unsafe fn native_context_address(this: *const Self) -> usize { (*this).native_context_address_ }
}
