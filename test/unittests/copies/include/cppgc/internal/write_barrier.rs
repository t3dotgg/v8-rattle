// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/write-barrier.h

use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::cppgc::internal::base_page_handle::BasePageHandle;
use crate::include::cppgc::internal::caged_heap::CagedHeapBase;
use crate::include::cppgc::internal::caged_heap_local_data::{AgeTable, AgeTableAge, CagedHeapLocalData};
use crate::include::cppgc::internal::member_storage::CompressedPointer;
use crate::include::cppgc::internal::write_barrier::{
    ValueModeDispatchValuePresent, WriteBarrier, WriteBarrierGetWriteBarrierTypeClosure_2, WriteBarrierParams,
    WriteBarrierType, WriteBarrierTypeForCagedHeapPolicy, set_and_return_type,
};

impl WriteBarrierTypeForCagedHeapPolicy {
    #[inline(always)]
    pub unsafe fn get_value_value_present(
        slot: *const rt::c_void,
        value: CompressedPointer,
        params: *mut WriteBarrierParams,
        callback: WriteBarrierGetWriteBarrierTypeClosureCompressedPointer,
    ) -> WriteBarrierType {
        ValueModeDispatchValuePresent::get(slot, value, params, callback)
    }

    #[inline(always)]
    pub unsafe fn get(
        value: *const rt::c_void,
        params: *mut WriteBarrierParams,
        callback: WriteBarrierGetWriteBarrierTypeClosure_2,
    ) -> WriteBarrierType {
        Self::get_no_slot(value, params, callback)
    }

    #[inline(always)]
    pub unsafe fn get_no_slot(
        value: *const rt::c_void,
        params: *mut WriteBarrierParams,
        p3: WriteBarrierGetWriteBarrierTypeClosure_2,
    ) -> WriteBarrierType {
        let within_cage = CagedHeapBase::is_within_cage(value);
        if !within_cage {
            return WriteBarrierType::None;
        }
        // We know that |value| points either within the normal page or to the
        // beginning of large-page, so extract the page header by bitmasking.
        let page = BasePageHandle::from_payload(value as *mut rt::c_void);
        let heap_handle = BasePageHandle::heap_handle(page);
        if HeapHandle::is_incremental_marking_in_progress(heap_handle) {
            return set_and_return_type::<{ WriteBarrierType::Marking as u8 }>(params);
        }
        set_and_return_type::<{ WriteBarrierType::None as u8 }>(params)
    }
}

impl ValueModeDispatchValuePresent {
    #[inline(always)]
    pub unsafe fn get(
        slot: *const rt::c_void,
        storage: CompressedPointer,
        params: *mut WriteBarrierParams,
        p4: WriteBarrierGetWriteBarrierTypeClosureCompressedPointer,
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
        slot: *const rt::c_void,
        value: CompressedPointer,
        params: *mut WriteBarrierParams,
    ) -> WriteBarrierType {
        WriteBarrierTypeForCagedHeapPolicy::get_value_value_present(
            slot,
            value,
            params,
            WriteBarrierGetWriteBarrierTypeClosureCompressedPointer { _empty: 0 },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierGetWriteBarrierTypeClosureCompressedPointer {
    pub _empty: u8,
}

impl WriteBarrier {
    #[inline(always)]
    pub unsafe fn generational_barrier_imprecise_slot(params: *const WriteBarrierParams, slot: *const rt::c_void) {
        let local_data = CagedHeapLocalData::get() as *const CagedHeapLocalData;
        let age_table = &raw const (*local_data).age_table;
        // Bail out if the slot (precise or imprecise) is in young generation.
        if matches!(AgeTable::get_age(age_table, (*params).slot_offset), AgeTableAge::Young) {
            return;
        }
        // Dispatch between different types of barriers.
        // TODO(chromium:1029379): Consider reload local_data in the slow path to
        // reduce register pressure.
        Self::generational_barrier_for_source_object_slow(local_data, slot, (*params).heap);
    }
}
