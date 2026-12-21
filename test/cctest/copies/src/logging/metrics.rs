// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/metrics.h

use std::ptr;
use crate::include::v8_metrics::{RecorderContextId, WasmModuleDecoded, WasmModulesPerIsolate};
use crate::src::logging::metrics::{DelayedEvent, DelayedEventBase, DelayedEventVtable, Recorder};
use rt::{Place as _, Ptr, Text as _};

impl DelayedEvent<WasmModuleDecoded> {
    #[inline]
    pub unsafe fn new(event: Ptr<WasmModuleDecoded>, id: RecorderContextId) -> Self {
        let mut this = Self { base: DelayedEventBase::new(), event: *event, id };
        this.vptr = Ptr::new(rt::table!(DELAYED_EVENT_VTABLE));
        this
    }
}

impl Recorder {
    #[inline]
    pub unsafe fn add_thread_safe_event(&self, event: Ptr<WasmModulesPerIsolate>) {
        if self.embedder_recorder.to_bool() {
            self.embedder_recorder.dyn_add_thread_safe_event(event);
        }
    }
}

pub static DELAYED_EVENT_VTABLE: rt::Const<(rt::VTable<DelayedEventVtable<WasmModuleDecoded>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DelayedEventVtable::<WasmModuleDecoded> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
        },
    },));
