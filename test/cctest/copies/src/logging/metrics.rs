// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/metrics.h

use crate::include::v8_metrics::{Recorder_ContextId, Recorder_vtable, WasmModuleDecoded, WasmModulesPerIsolate};
use crate::lib::__memory::shared_ptr::__Cr_shared_ptr_Recorder_807f7;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_DelayedEventBase;
use crate::src::logging::metrics::{Recorder, Recorder_DelayedEventBase};
use crate::test_::cctest::copies::lib::__memory::unique_ptr::make_unique_0d18;

impl Recorder {
    #[inline]
    pub unsafe fn DelayMainThreadEvent_WasmModuleDecoded(
        this: *mut Self,
        event: *const WasmModuleDecoded,
        id: Recorder_ContextId,
    ) {
        if !(*this).embedder_recorder_.to_bool() {
            return;
        }
        Self::Delay(
            this,
            &mut rt::scoped(unique_ptr_DelayedEventBase::new_8602(&mut rt::scoped(make_unique_0d18(event, id)).0)).0,
        );
    }

    #[inline]
    pub unsafe fn AddThreadSafeEvent_WasmModulesPerIsolate(this: *mut Self, event: *const WasmModulesPerIsolate) {
        if (*this).embedder_recorder_.to_bool() {
            let this_1 = (*this).embedder_recorder_.op_arrow();
            ((**(this_1 as *const *const Recorder_vtable)).AddThreadSafeEvent)(this_1, event);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Recorder_DelayedEvent_WasmModuleDecoded {
    pub base: Recorder_DelayedEventBase,
    pub event_: WasmModuleDecoded,
    pub id_: Recorder_ContextId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Recorder_DelayedEvent_WasmModuleDecoded_vtable {
    pub destroy: unsafe fn(*mut Recorder_DelayedEvent_WasmModuleDecoded),
    pub delete: unsafe fn(*mut Recorder_DelayedEvent_WasmModuleDecoded),
    pub Run: unsafe fn(*mut Recorder_DelayedEvent_WasmModuleDecoded, *const __Cr_shared_ptr_Recorder_807f7),
}

pub static Recorder_DelayedEvent_WasmModuleDecoded_VTABLE: rt::Const<(
    rt::VTable<Recorder_DelayedEvent_WasmModuleDecoded_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Recorder_DelayedEvent_WasmModuleDecoded_vtable {
        destroy: Recorder_DelayedEvent_WasmModuleDecoded::dtor,
        delete: |p0| unsafe {
            Recorder_DelayedEvent_WasmModuleDecoded::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: Recorder_DelayedEvent_WasmModuleDecoded::Run,
    },
},));

impl Recorder_DelayedEvent_WasmModuleDecoded {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Recorder_DelayedEventBase::dtor(this as *mut Recorder_DelayedEventBase); }

    #[inline]
    pub unsafe fn new(event: *const WasmModuleDecoded, id: Recorder_ContextId) -> Self {
        let mut this = Self { base: Recorder_DelayedEventBase::new(), event_: *event, id_: id };
        this.base.vptr = &raw const Recorder_DelayedEvent_WasmModuleDecoded_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, recorder: *const __Cr_shared_ptr_Recorder_807f7) {
        Recorder::AddMainThreadEvent_WasmModuleDecoded((*recorder).op_arrow(), &raw const (*this).event_, (*this).id_);
    }
}
