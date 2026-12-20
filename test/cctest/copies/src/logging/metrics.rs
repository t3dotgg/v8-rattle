// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/metrics.h

use crate::include::v8_metrics::{Recorder_ContextId, Recorder_vtable, WasmModuleDecoded, WasmModulesPerIsolate};
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_DelayedEventBase};
use crate::src::logging::metrics::{
    Recorder, Recorder_DelayedEvent, Recorder_DelayedEventBase, Recorder_DelayedEvent_vtable,
};

impl Recorder {
    #[inline]
    pub unsafe fn DelayMainThreadEvent_WasmModuleDecoded(
        this: *mut Self,
        event: *const WasmModuleDecoded,
        id: Recorder_ContextId,
    ) {
        if !(*this).embedder_recorder_.__Cr_to_bool_const_8afed() {
            return;
        }
        Self::Delay(
            this,
            &mut rt::scoped(unique_ptr_DelayedEventBase::__Cr_new_T_192_5224d::<
                Recorder_DelayedEvent<WasmModuleDecoded>,
            >(
                &mut rt::scoped(make_unique_T_712::<Recorder_DelayedEvent<WasmModuleDecoded>>(
                    Recorder_DelayedEvent::<WasmModuleDecoded>::new(event, id),
                ))
                .0,
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn AddThreadSafeEvent_WasmModulesPerIsolate(this: *mut Self, event: *const WasmModulesPerIsolate) {
        if (*this).embedder_recorder_.__Cr_to_bool_const_8afed() {
            let this_1 = (*this).embedder_recorder_.op_arrow();
            ((**(this_1 as *const *const Recorder_vtable)).AddThreadSafeEvent)(this_1, event);
        }
    }
}

pub static Recorder_DelayedEvent_WasmModuleDecoded_VTABLE: rt::Const<(
    rt::VTable<Recorder_DelayedEvent_vtable<WasmModuleDecoded>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Recorder_DelayedEvent_vtable::<WasmModuleDecoded> {
        destroy: Recorder_DelayedEvent::<WasmModuleDecoded>::metrics_dtor_48a4e,
        delete: |p0| unsafe {
            Recorder_DelayedEvent::<WasmModuleDecoded>::metrics_dtor_48a4e(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: Recorder_DelayedEvent::<WasmModuleDecoded>::metrics_Run_shared_ptr_Recorder_ref_80a43,
    },
},));

impl Recorder_DelayedEvent<WasmModuleDecoded> {
    #[inline]
    pub unsafe fn metrics_dtor_48a4e(this: *mut Self) {
        Recorder_DelayedEventBase::dtor(this as *mut Recorder_DelayedEventBase);
    }

    #[inline]
    pub unsafe fn new(event: *const WasmModuleDecoded, id: Recorder_ContextId) -> Self {
        let mut this = Self { base: Recorder_DelayedEventBase::new(), event_: *event, id_: id };
        this.base.vptr = &raw const Recorder_DelayedEvent_WasmModuleDecoded_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn metrics_Run_shared_ptr_Recorder_ref_80a43(
        this: *mut Self,
        recorder: *const shared_ptr<Recorder, *mut Recorder>,
    ) {
        Recorder::AddMainThreadEvent_WasmModuleDecoded((*recorder).op_arrow(), &raw const (*this).event_, (*this).id_);
    }
}
