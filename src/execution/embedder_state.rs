// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/embedder-state.cc, src/execution/embedder-state.h

use crate::include::v8_isolate;
use crate::include::v8_context::Context;
use crate::include::v8_embedder_state_scope::EmbedderStateTag;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::Dtor;
use crate::src::api::api::Utils;
use crate::src::execution::isolate::Isolate;
use crate::src::objects::contexts;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderState {
    pub isolate: *mut Isolate,
    pub tag: EmbedderStateTag,
    pub native_context_address: usize,
    pub previous_embedder_state: *mut EmbedderState,
}

impl EmbedderState {
    #[inline]
    pub unsafe fn get_state(this: *const Self) -> EmbedderStateTag { (*this).tag }

    #[inline]
    pub unsafe fn native_context_address(this: *const Self) -> usize { (*this).native_context_address }
}

impl rt::Destroy for EmbedderState {
    #[inline(always)]
    unsafe fn destroy(this: *mut EmbedderState) { EmbedderState::destroy(this) }
}

impl EmbedderState {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut v8_isolate::Isolate,
        context: Local<Context>,
        tag: EmbedderStateTag,
    ) {
        (*this).isolate = isolate as *mut Isolate;
        (*this).tag = tag;
        (*this).native_context_address = NULL_ADDRESS;
        (*this).previous_embedder_state = Isolate::current_embedder_state((*this).isolate);
        if !context.base.base.is_empty() {
            (*this).native_context_address = contexts::Context::native_context(
                Utils::open_direct_handle_context(Local::deref(&raw const context)).arrow().arrow().arrow()
                    as *const contexts::Context,
            )
            .base
            .address();
        }
        rt::dcheck!(this != Isolate::current_embedder_state((*this).isolate));
        Isolate::set_current_embedder_state((*this).isolate, this);
    }

    pub unsafe fn destroy(this: *mut Self) {
        rt::dcheck!(this == Isolate::current_embedder_state((*this).isolate));
        Isolate::set_current_embedder_state((*this).isolate, (*this).previous_embedder_state);
    }
}

rt::forward!(EmbedderState as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

impl EmbedderState {
    pub unsafe fn on_move_event(this: *mut Self, from: usize, to: usize) {
        let mut state = this;
        loop {
            if (*state).native_context_address == from {
                (*this).native_context_address = to;
            }
            state = (*state).previous_embedder_state;
            if state.is_null() {
                break;
            }
        }
    }
}
