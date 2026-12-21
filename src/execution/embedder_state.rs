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
use crate::src::api::api::Utils;
use crate::src::execution::isolate::Isolate;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderState {
    pub isolate: Ptr<Isolate>,
    pub tag: EmbedderStateTag,
    pub native_context_address: usize,
    pub previous_embedder_state: Ptr<EmbedderState>,
}

impl EmbedderState {
    #[inline]
    pub unsafe fn get_state(&self) -> EmbedderStateTag { self.tag }

    #[inline]
    pub unsafe fn native_context_address(&self) -> usize { self.native_context_address }
}

impl rt::Destroy for EmbedderState {
    #[inline(always)]
    unsafe fn destroy(this: *mut EmbedderState) { EmbedderState::destroy(&*this) }
}

impl EmbedderState {
    pub unsafe fn construct(&self, isolate: Ptr<v8_isolate::Isolate>, context: Local<Context>, tag: EmbedderStateTag) {
        self.m().isolate = isolate.cast();
        self.m().tag = tag;
        self.m().native_context_address = NULL_ADDRESS;
        self.m().previous_embedder_state = self.isolate.current_embedder_state();
        if !context.base.is_empty() {
            self.m().native_context_address =
                Utils::open_direct_handle_context(context.deref()).native_context().base.address();
        }
        rt::dcheck!(self.p() != self.isolate.current_embedder_state());
        self.isolate.set_current_embedder_state(self.p());
    }

    pub unsafe fn destroy(&self) {
        rt::dcheck!(self.p() == self.isolate.current_embedder_state());
        self.isolate.set_current_embedder_state(self.previous_embedder_state);
    }

    pub unsafe fn on_move_event(&self, from: usize, to: usize) {
        let mut state = self.p();
        loop {
            if state.native_context_address == from {
                self.m().native_context_address = to;
            }
            state = state.previous_embedder_state;
            if state.is_null() {
                break;
            }
        }
    }
}
