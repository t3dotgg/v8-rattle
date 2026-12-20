// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/metrics.h

use crate::include::v8_metrics;
use crate::include::v8_metrics::{RecorderContextId, WasmModuleDecoded, WasmModulesPerIsolate};
use crate::lib::memory::shared_ptr;
use crate::src::logging::metrics::{DelayedEvent, DelayedEventBase, DelayedEventVtable, Recorder};

impl DelayedEvent<WasmModuleDecoded> {
    #[inline]
    pub unsafe fn new(event: *const WasmModuleDecoded, id: RecorderContextId) -> Self {
        let mut this = Self { base: DelayedEventBase::new(), event: *event, id };
        this.base.vptr = rt::table!(DELAYED_EVENT_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, recorder: *const shared_ptr<Recorder>) {
        Recorder::add_main_thread_event::<WasmModuleDecoded>((*recorder).arrow(), &raw const (*this).event, (*this).id);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DelayedEventBase::destroy(this as *mut DelayedEventBase); }
}

impl Recorder {
    #[inline]
    pub unsafe fn add_thread_safe_event(this: *mut Self, event: *const WasmModulesPerIsolate) {
        if (*this).embedder_recorder.to_bool() {
            v8_metrics::Recorder::dyn_add_thread_safe_event((*this).embedder_recorder.arrow(), event);
        }
    }
}

pub static DELAYED_EVENT_VTABLE: rt::Const<(rt::VTable<DelayedEventVtable<WasmModuleDecoded>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DelayedEventVtable::<WasmModuleDecoded> {
            destroy: DelayedEvent::<WasmModuleDecoded>::destroy,
            delete: |p0| unsafe {
                DelayedEvent::<WasmModuleDecoded>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: DelayedEvent::<WasmModuleDecoded>::run,
        },
    },));
