// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/write-barrier.h

use crate::include::cppgc::internal::base_page_handle::BasePageHandle;
use crate::include::cppgc::internal::caged_heap::CagedHeapBase;
use crate::include::cppgc::internal::caged_heap_local_data::{AgeTableAge, CagedHeapLocalData};
use crate::include::cppgc::internal::member_storage::CompressedPointer;
use crate::include::cppgc::internal::write_barrier::{
    ValueModeDispatchValuePresent, WriteBarrier, WriteBarrierParams, WriteBarrierType,
    WriteBarrierTypeForCagedHeapPolicy, set_and_return_type,
};
use rt::{Place as _, Ptr, Text as _};

impl WriteBarrierTypeForCagedHeapPolicy {
    #[inline(always)]
    pub unsafe fn get_value_value_present(
        slot: Ptr<rt::c_void>,
        value: CompressedPointer,
        params: Ptr<WriteBarrierParams>,
        callback: impl Fn() + Copy,
    ) -> WriteBarrierType {
        ValueModeDispatchValuePresent::get(slot, value, params, callback)
    }

    #[inline(always)]
    pub unsafe fn get(
        value: Ptr<rt::c_void>,
        params: Ptr<WriteBarrierParams>,
        callback: impl Fn() + Copy,
    ) -> WriteBarrierType {
        Self::get_no_slot(value, params, callback)
    }

    #[inline(always)]
    pub unsafe fn get_no_slot(
        value: Ptr<rt::c_void>,
        params: Ptr<WriteBarrierParams>,
        p3: impl Fn() + Copy,
    ) -> WriteBarrierType {
        let within_cage = CagedHeapBase::is_within_cage(value);
        if !within_cage {
            return WriteBarrierType::None;
        }
        // We know that |value| points either within the normal page or to the
        // beginning of large-page, so extract the page header by bitmasking.
        let page = BasePageHandle::from_payload_mut(value);
        let heap_handle = page.heap_handle_mut();
        if heap_handle.is_incremental_marking_in_progress() {
            return set_and_return_type::<{ WriteBarrierType::Marking as u8 }>(params);
        }
        set_and_return_type::<{ WriteBarrierType::None as u8 }>(params)
    }
}

impl ValueModeDispatchValuePresent {
    #[inline(always)]
    pub unsafe fn get(
        slot: Ptr<rt::c_void>,
        storage: CompressedPointer,
        params: Ptr<WriteBarrierParams>,
        p4: impl Fn() + Copy,
    ) -> WriteBarrierType {
        if !WriteBarrier::is_enabled() {
            return set_and_return_type::<{ WriteBarrierType::None as u8 }>(params);
        }
        Self::barrier_enabled_get(slot, storage.load(), params)
    }
}

impl WriteBarrier {
    /// Returns the required write barrier for a given `slot` and `value`.
    #[inline(always)]
    pub unsafe fn get_write_barrier_type_compressed_pointer(
        slot: Ptr<rt::c_void>,
        value: CompressedPointer,
        params: Ptr<WriteBarrierParams>,
    ) -> WriteBarrierType {
        WriteBarrierTypeForCagedHeapPolicy::get_value_value_present(slot, value, params, || {})
    }

    #[inline(always)]
    pub unsafe fn generational_barrier_imprecise_slot(params: Ptr<WriteBarrierParams>, slot: Ptr<rt::c_void>) {
        let local_data = CagedHeapLocalData::get();
        let age_table = local_data.age_table.p();
        // Bail out if the slot (precise or imprecise) is in young generation.
        if matches!(age_table.get_age(params.slot_offset), AgeTableAge::Young) {
            return;
        }
        // Dispatch between different types of barriers.
        // TODO(chromium:1029379): Consider reload local_data in the slow path to
        // reduce register pressure.
        Self::generational_barrier_for_source_object_slow(local_data, slot, params.heap);
    }
}
