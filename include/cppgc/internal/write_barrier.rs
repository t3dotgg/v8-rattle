// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/write-barrier.h

use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::cppgc::internal::atomic_entry_flag::AtomicEntryFlag;
use crate::include::cppgc::internal::base_page_handle::BasePageHandle;
use crate::include::cppgc::internal::caged_heap::CagedHeapBase;
use crate::include::cppgc::internal::caged_heap_local_data::{AgeTable, CagedHeapLocalData, age_table_age};
use crate::include::cppgc::visitor::Visitor;
use crate::src::heap::cppgc_internal::write_barrier::WriteBarrier_write_barrier_enabled_;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    GCedWithInlinedArray_GenerationalBarrierForSourceObject_Lambda, SimpleGCed,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrier {
    pub _empty: u8,
}

pub type WriteBarrier_Type = u8;
pub mod write_barrier_type {
    pub const kNone: u8 = 0;
    pub const kMarking: u8 = 1;
    pub const kGenerational: u8 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrier_Params {
    pub heap: *mut HeapHandle,
    pub slot_offset: usize,
    pub value_offset: usize,
}

impl WriteBarrier_Params {
    #[inline]
    pub unsafe fn new() -> Self { Self { heap: std::ptr::null_mut::<HeapHandle>(), slot_offset: 0, value_offset: 0 } }
}

impl WriteBarrier {
    #[inline]
    pub unsafe fn IsEnabled() -> bool { AtomicEntryFlag::MightBeEntered(WriteBarrier_write_barrier_enabled_.p()) }
}

#[inline(always)]
pub unsafe fn SetAndReturnType<const TYPE_: u8>(params: *mut WriteBarrier_Params) -> WriteBarrier_Type { TYPE_ }

#[inline(always)]
pub unsafe fn SetAndReturnType_0(params: *mut WriteBarrier_Params) -> WriteBarrier_Type { write_barrier_type::kNone }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTypeForCagedHeapPolicy {
    pub _empty: u8,
}

impl WriteBarrierTypeForCagedHeapPolicy {
    #[inline(always)]
    pub unsafe fn Get_0_Lambda_void_ptr(
        slot: *const rt::c_void,
        value: *const rt::c_void,
        params: *mut WriteBarrier_Params,
        callback: WriteBarrier_GetWriteBarrierType_Lambda_398,
    ) -> WriteBarrier_Type {
        WriteBarrierTypeForCagedHeapPolicy_ValueModeDispatch_0::Get_Lambda(slot, value, params, callback)
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn Get<const N: usize>(
        slot: *const rt::c_void,
        value: *mut rt::c_void,
        params: *mut WriteBarrier_Params,
        callback: GCedWithInlinedArray_GenerationalBarrierForSourceObject_Lambda<SimpleGCed<N>>,
    ) -> WriteBarrier_Type {
        WriteBarrierTypeForCagedHeapPolicy_ValueModeDispatch_1::Get::<N>(
            slot,
            std::ptr::null::<rt::c_void>(),
            params,
            callback,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTypeForCagedHeapPolicy_ValueModeDispatch_0 {
    pub _empty: u8,
}

impl WriteBarrierTypeForCagedHeapPolicy_ValueModeDispatch_0 {
    #[inline(always)]
    pub unsafe fn Get_Lambda(
        slot: *const rt::c_void,
        value: *const rt::c_void,
        params: *mut WriteBarrier_Params,
        p4: WriteBarrier_GetWriteBarrierType_Lambda_398,
    ) -> WriteBarrier_Type {
        if !WriteBarrier::IsEnabled() {
            return SetAndReturnType_0(params);
        }
        Self::BarrierEnabledGet(slot, value, params)
    }

    #[inline(always)]
    pub unsafe fn BarrierEnabledGet(
        slot: *const rt::c_void,
        value: *const rt::c_void,
        params: *mut WriteBarrier_Params,
    ) -> WriteBarrier_Type {
        let within_cage = CagedHeapBase::AreWithinCage(slot, value);
        if !within_cage {
            return write_barrier_type::kNone;
        }
        // We know that |value| points either within the normal page or to the
        // beginning of large-page, so extract the page header by bitmasking.
        let page = BasePageHandle::internal_FromPayload_void_ptr_7e59e(value as *mut rt::c_void);
        let heap_handle = BasePageHandle::heap_handle(page);
        if !HeapHandle::is_incremental_marking_in_progress(heap_handle) {
            if !HeapHandle::is_young_generation_enabled(heap_handle) {
                return write_barrier_type::kNone;
            }
            (*params).heap = heap_handle;
            (*params).slot_offset = CagedHeapBase::OffsetFromAddress(slot);
            (*params).value_offset = CagedHeapBase::OffsetFromAddress(value);
            return SetAndReturnType::<2>(params);
        }
        // Use marking barrier.
        (*params).heap = heap_handle;
        SetAndReturnType::<1>(params)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTypeForCagedHeapPolicy_ValueModeDispatch_1 {
    pub _empty: u8,
}

impl WriteBarrierTypeForCagedHeapPolicy_ValueModeDispatch_1 {
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn Get<const N: usize>(
        slot: *const rt::c_void,
        p2: *const rt::c_void,
        params: *mut WriteBarrier_Params,
        callback: GCedWithInlinedArray_GenerationalBarrierForSourceObject_Lambda<SimpleGCed<N>>,
    ) -> WriteBarrier_Type {
        if !WriteBarrier::IsEnabled() {
            return SetAndReturnType_0(params);
        }
        let handle =
            GCedWithInlinedArray_GenerationalBarrierForSourceObject_Lambda::<SimpleGCed<N>>::call(&raw const callback);
        if !HeapHandle::is_incremental_marking_in_progress(handle) {
            if !HeapHandle::is_young_generation_enabled(handle) {
                return write_barrier_type::kNone;
            }
            (*params).heap = handle;
            // Check if slot is on stack.
            if !CagedHeapBase::IsWithinCage(slot) {
                return SetAndReturnType_0(params);
            }
            (*params).slot_offset = CagedHeapBase::OffsetFromAddress(slot);
            return SetAndReturnType::<2>(params);
        }
        (*params).heap = handle;
        SetAndReturnType::<1>(params)
    }
}

impl WriteBarrier {
    /// Returns the required write barrier for a given `slot` and `value`.
    #[inline(always)]
    pub unsafe fn GetWriteBarrierType_void_ptr(
        slot: *const rt::c_void,
        value: *const rt::c_void,
        params: *mut WriteBarrier_Params,
    ) -> WriteBarrier_Type {
        WriteBarrierTypeForCagedHeapPolicy::Get_0_Lambda_void_ptr(
            slot,
            value,
            params,
            WriteBarrier_GetWriteBarrierType_Lambda_398 { _empty: 0 },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrier_GetWriteBarrierType_Lambda_398 {
    pub _empty: u8,
}

impl WriteBarrier {
    /// Returns the required write barrier for a given `slot`.
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn GetWriteBarrierType_void_ptr_Params_ref_Lambda_411<const N: usize>(
        slot: *const rt::c_void,
        params: *mut WriteBarrier_Params,
        callback: GCedWithInlinedArray_GenerationalBarrierForSourceObject_Lambda<SimpleGCed<N>>,
    ) -> WriteBarrier_Type {
        WriteBarrierTypeForCagedHeapPolicy::Get::<N>(slot, std::ptr::null_mut::<rt::c_void>(), params, callback)
    }

    /// Returns the required write barrier for a given  `value`.
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn GetWriteBarrierType(value: *const rt::c_void, params: *mut WriteBarrier_Params) -> WriteBarrier_Type {
        WriteBarrierTypeForCagedHeapPolicy::Get_0_Lambda(
            value,
            params,
            WriteBarrier_GetWriteBarrierType_Lambda_422 { _empty: 0 },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrier_GetWriteBarrierType_Lambda_422 {
    pub _empty: u8,
}

impl WriteBarrier {
    #[inline(always)]
    pub unsafe fn DijkstraMarkingBarrier(params: *const WriteBarrier_Params, object: *const rt::c_void) {
        // Caged heap already filters out sentinels.
        Self::DijkstraMarkingBarrierSlow(object);
    }

    #[inline(always)]
    pub unsafe fn DijkstraMarkingBarrierRange(
        params: *const WriteBarrier_Params,
        first_element: *const rt::c_void,
        element_size: usize,
        number_of_elements: usize,
        trace_callback: Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
    ) {
        Self::DijkstraMarkingBarrierRangeSlow(
            (*params).heap,
            first_element,
            element_size,
            number_of_elements,
            trace_callback,
        );
    }

    #[inline(always)]
    pub unsafe fn SteeleMarkingBarrier(params: *const WriteBarrier_Params, object: *const rt::c_void) {
        // Caged heap already filters out sentinels.
        Self::SteeleMarkingBarrierSlow(object);
    }

    #[inline(always)]
    pub unsafe fn GenerationalBarrier_0(params: *const WriteBarrier_Params, slot: *const rt::c_void) {
        let local_data = CagedHeapLocalData::Get() as *const CagedHeapLocalData;
        let age_table = &raw const (*local_data).age_table;
        // Bail out if the slot (precise or imprecise) is in young generation.
        if AgeTable::GetAge(age_table, (*params).slot_offset) == age_table_age::kYoung {
            return;
        }
        // Dispatch between different types of barriers.
        // TODO(chromium:1029379): Consider reload local_data in the slow path to
        // reduce register pressure.
        Self::GenerationalBarrierSlow(local_data, age_table, slot, (*params).value_offset, (*params).heap);
    }
}
