// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/write-barrier.h

use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::cppgc::internal::base_page_handle::BasePageHandle;
use crate::include::cppgc::internal::caged_heap::CagedHeapBase;
use crate::include::cppgc::internal::caged_heap_local_data::{AgeTable, CagedHeapLocalData, age_table_age};
use crate::include::cppgc::internal::member_storage::CompressedPointer;
use crate::include::cppgc::internal::write_barrier::{
    SetAndReturnType_0, SetAndReturnType_1, SetAndReturnType_2, WriteBarrier, WriteBarrierTypeForCagedHeapPolicy,
    WriteBarrierTypeForCagedHeapPolicy_ValueModeDispatch_0, WriteBarrierTypeForCagedHeapPolicy_ValueModeDispatch_1,
    WriteBarrier_GetWriteBarrierType_Lambda_422, WriteBarrier_Params, WriteBarrier_Type, write_barrier_type,
};
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    GCedWithInlinedArray_Large_GenerationalBarrierForSourceObject_Lambda,
    GCedWithInlinedArray_Small_GenerationalBarrierForSourceObject_Lambda,
};
use crate::test_::unittests::heap::cppgc::write_barrier_unittest::{
    WriteBarrierTest_DijkstraWriteBarrierRangeBailoutIfMarked_Test_TestBody_Lambda,
    WriteBarrierTest_DijkstraWriteBarrierRangeTriggersWhenMarkingIsOn_Test_TestBody_Lambda,
};

impl WriteBarrierTypeForCagedHeapPolicy {
    #[inline(always)]
    pub unsafe fn internal_Get_1_Lambda_mutrtcvoid_void_ptr_mutrtcvoid_Params_ref_Lambda_181_afdc0(
        slot: *const rt::c_void,
        value: *mut rt::c_void,
        params: *mut WriteBarrier_Params,
        callback: GCedWithInlinedArray_Small_GenerationalBarrierForSourceObject_Lambda,
    ) -> WriteBarrier_Type {
        WriteBarrierTypeForCagedHeapPolicy_ValueModeDispatch_1::internal_Get_Lambda_void_ptr_void_ptr_Params_ref_Lambda_283_2f052(slot, std::ptr::null::<rt::c_void>(), params, callback)
    }

    #[inline(always)]
    pub unsafe fn internal_Get_1_Lambda_mutrtcvoid_void_ptr_mutrtcvoid_Params_ref_Lambda_181_5aba8(
        slot: *const rt::c_void,
        value: *mut rt::c_void,
        params: *mut WriteBarrier_Params,
        callback: GCedWithInlinedArray_Large_GenerationalBarrierForSourceObject_Lambda,
    ) -> WriteBarrier_Type {
        WriteBarrierTypeForCagedHeapPolicy_ValueModeDispatch_1::internal_Get_Lambda_void_ptr_void_ptr_Params_ref_Lambda_283_88df3(slot, std::ptr::null::<rt::c_void>(), params, callback)
    }

    #[inline(always)]
    pub unsafe fn internal_Get_1_Lambda_mutrtcvoid_void_ptr_mutrtcvoid_Params_ref_Lambda_181_7ae3f(
        slot: *const rt::c_void,
        value: *mut rt::c_void,
        params: *mut WriteBarrier_Params,
        callback: WriteBarrierTest_DijkstraWriteBarrierRangeTriggersWhenMarkingIsOn_Test_TestBody_Lambda,
    ) -> WriteBarrier_Type {
        WriteBarrierTypeForCagedHeapPolicy_ValueModeDispatch_1::internal_Get_Lambda_void_ptr_void_ptr_Params_ref_Lambda_283_5f742(slot, std::ptr::null::<rt::c_void>(), params, callback)
    }

    #[inline(always)]
    pub unsafe fn internal_Get_1_Lambda_mutrtcvoid_void_ptr_mutrtcvoid_Params_ref_Lambda_181_60019(
        slot: *const rt::c_void,
        value: *mut rt::c_void,
        params: *mut WriteBarrier_Params,
        callback: WriteBarrierTest_DijkstraWriteBarrierRangeBailoutIfMarked_Test_TestBody_Lambda,
    ) -> WriteBarrier_Type {
        WriteBarrierTypeForCagedHeapPolicy_ValueModeDispatch_1::internal_Get_Lambda_void_ptr_void_ptr_Params_ref_Lambda_283_9ef06(slot, std::ptr::null::<rt::c_void>(), params, callback)
    }

    #[inline(always)]
    pub unsafe fn Get_0_Lambda_CompressedPointer(
        slot: *const rt::c_void,
        value: CompressedPointer,
        params: *mut WriteBarrier_Params,
        callback: WriteBarrier_GetWriteBarrierType_CompressedPointer_Lambda,
    ) -> WriteBarrier_Type {
        WriteBarrierTypeForCagedHeapPolicy_ValueModeDispatch_0::Get_Lambda_CompressedPointer(
            slot, value, params, callback,
        )
    }

    #[inline(always)]
    pub unsafe fn Get_0_Lambda(
        value: *const rt::c_void,
        params: *mut WriteBarrier_Params,
        callback: WriteBarrier_GetWriteBarrierType_Lambda_422,
    ) -> WriteBarrier_Type {
        Self::GetNoSlot_Lambda(value, params, callback)
    }

    #[inline(always)]
    pub unsafe fn GetNoSlot_Lambda(
        value: *const rt::c_void,
        params: *mut WriteBarrier_Params,
        p3: WriteBarrier_GetWriteBarrierType_Lambda_422,
    ) -> WriteBarrier_Type {
        let within_cage = CagedHeapBase::IsWithinCage(value);
        if !within_cage {
            return write_barrier_type::kNone;
        }
        // We know that |value| points either within the normal page or to the
        // beginning of large-page, so extract the page header by bitmasking.
        let page = BasePageHandle::internal_FromPayload_void_ptr_7e59e(value as *mut rt::c_void);
        let heap_handle: *mut HeapHandle = BasePageHandle::heap_handle(page);
        if HeapHandle::is_incremental_marking_in_progress(heap_handle) {
            return SetAndReturnType_1(params);
        }
        SetAndReturnType_0(params)
    }
}

impl WriteBarrierTypeForCagedHeapPolicy_ValueModeDispatch_0 {
    #[inline(always)]
    pub unsafe fn Get_Lambda_CompressedPointer(
        slot: *const rt::c_void,
        storage: CompressedPointer,
        params: *mut WriteBarrier_Params,
        p4: WriteBarrier_GetWriteBarrierType_CompressedPointer_Lambda,
    ) -> WriteBarrier_Type {
        if !WriteBarrier::IsEnabled() {
            return SetAndReturnType_0(params);
        }
        Self::BarrierEnabledGet(slot, storage.Load(), params)
    }
}

impl WriteBarrierTypeForCagedHeapPolicy_ValueModeDispatch_1 {
    #[inline(always)]
    pub unsafe fn internal_Get_Lambda_void_ptr_void_ptr_Params_ref_Lambda_283_2f052(
        slot: *const rt::c_void,
        p2: *const rt::c_void,
        params: *mut WriteBarrier_Params,
        callback: GCedWithInlinedArray_Small_GenerationalBarrierForSourceObject_Lambda,
    ) -> WriteBarrier_Type {
        if !WriteBarrier::IsEnabled() {
            return SetAndReturnType_0(params);
        }
        let handle: *mut HeapHandle =
            GCedWithInlinedArray_Small_GenerationalBarrierForSourceObject_Lambda::call(&raw const callback);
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
            return SetAndReturnType_2(params);
        }
        (*params).heap = handle;
        SetAndReturnType_1(params)
    }

    #[inline(always)]
    pub unsafe fn internal_Get_Lambda_void_ptr_void_ptr_Params_ref_Lambda_283_88df3(
        slot: *const rt::c_void,
        p2: *const rt::c_void,
        params: *mut WriteBarrier_Params,
        callback: GCedWithInlinedArray_Large_GenerationalBarrierForSourceObject_Lambda,
    ) -> WriteBarrier_Type {
        if !WriteBarrier::IsEnabled() {
            return SetAndReturnType_0(params);
        }
        let handle: *mut HeapHandle =
            GCedWithInlinedArray_Large_GenerationalBarrierForSourceObject_Lambda::call(&raw const callback);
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
            return SetAndReturnType_2(params);
        }
        (*params).heap = handle;
        SetAndReturnType_1(params)
    }

    #[inline(always)]
    pub unsafe fn internal_Get_Lambda_void_ptr_void_ptr_Params_ref_Lambda_283_5f742(
        slot: *const rt::c_void,
        p2: *const rt::c_void,
        params: *mut WriteBarrier_Params,
        callback: WriteBarrierTest_DijkstraWriteBarrierRangeTriggersWhenMarkingIsOn_Test_TestBody_Lambda,
    ) -> WriteBarrier_Type {
        if !WriteBarrier::IsEnabled() {
            return SetAndReturnType_0(params);
        }
        let handle: *mut HeapHandle =
            WriteBarrierTest_DijkstraWriteBarrierRangeTriggersWhenMarkingIsOn_Test_TestBody_Lambda::call(
                &raw const callback,
            );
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
            return SetAndReturnType_2(params);
        }
        (*params).heap = handle;
        SetAndReturnType_1(params)
    }

    #[inline(always)]
    pub unsafe fn internal_Get_Lambda_void_ptr_void_ptr_Params_ref_Lambda_283_9ef06(
        slot: *const rt::c_void,
        p2: *const rt::c_void,
        params: *mut WriteBarrier_Params,
        callback: WriteBarrierTest_DijkstraWriteBarrierRangeBailoutIfMarked_Test_TestBody_Lambda,
    ) -> WriteBarrier_Type {
        if !WriteBarrier::IsEnabled() {
            return SetAndReturnType_0(params);
        }
        let handle: *mut HeapHandle =
            WriteBarrierTest_DijkstraWriteBarrierRangeBailoutIfMarked_Test_TestBody_Lambda::call(&raw const callback);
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
            return SetAndReturnType_2(params);
        }
        (*params).heap = handle;
        SetAndReturnType_1(params)
    }
}

impl WriteBarrier {
    // static
    #[inline(always)]
    pub unsafe fn GetWriteBarrierType_CompressedPointer(
        slot: *const rt::c_void,
        value: CompressedPointer,
        params: *mut WriteBarrier_Params,
    ) -> WriteBarrier_Type {
        WriteBarrierTypeForCagedHeapPolicy::Get_0_Lambda_CompressedPointer(
            slot,
            value,
            params,
            WriteBarrier_GetWriteBarrierType_CompressedPointer_Lambda { _empty: 0 },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrier_GetWriteBarrierType_CompressedPointer_Lambda {
    pub _empty: u8,
}

impl WriteBarrier {
    // static
    #[inline(always)]
    pub unsafe fn internal_GetWriteBarrierType_Lambda_void_ptr_Params_ref_Lambda_411_5a9a6(
        slot: *const rt::c_void,
        params: *mut WriteBarrier_Params,
        callback: GCedWithInlinedArray_Small_GenerationalBarrierForSourceObject_Lambda,
    ) -> WriteBarrier_Type {
        WriteBarrierTypeForCagedHeapPolicy::internal_Get_1_Lambda_mutrtcvoid_void_ptr_mutrtcvoid_Params_ref_Lambda_181_afdc0(slot, std::ptr::null_mut::<rt::c_void>(), params, callback)
    }

    #[inline(always)]
    pub unsafe fn internal_GetWriteBarrierType_Lambda_void_ptr_Params_ref_Lambda_411_53fbf(
        slot: *const rt::c_void,
        params: *mut WriteBarrier_Params,
        callback: GCedWithInlinedArray_Large_GenerationalBarrierForSourceObject_Lambda,
    ) -> WriteBarrier_Type {
        WriteBarrierTypeForCagedHeapPolicy::internal_Get_1_Lambda_mutrtcvoid_void_ptr_mutrtcvoid_Params_ref_Lambda_181_5aba8(slot, std::ptr::null_mut::<rt::c_void>(), params, callback)
    }

    #[inline(always)]
    pub unsafe fn internal_GetWriteBarrierType_Lambda_void_ptr_Params_ref_Lambda_411_96ab6(
        slot: *const rt::c_void,
        params: *mut WriteBarrier_Params,
        callback: WriteBarrierTest_DijkstraWriteBarrierRangeTriggersWhenMarkingIsOn_Test_TestBody_Lambda,
    ) -> WriteBarrier_Type {
        WriteBarrierTypeForCagedHeapPolicy::internal_Get_1_Lambda_mutrtcvoid_void_ptr_mutrtcvoid_Params_ref_Lambda_181_7ae3f(slot, std::ptr::null_mut::<rt::c_void>(), params, callback)
    }

    #[inline(always)]
    pub unsafe fn internal_GetWriteBarrierType_Lambda_void_ptr_Params_ref_Lambda_411_e77ba(
        slot: *const rt::c_void,
        params: *mut WriteBarrier_Params,
        callback: WriteBarrierTest_DijkstraWriteBarrierRangeBailoutIfMarked_Test_TestBody_Lambda,
    ) -> WriteBarrier_Type {
        WriteBarrierTypeForCagedHeapPolicy::internal_Get_1_Lambda_mutrtcvoid_void_ptr_mutrtcvoid_Params_ref_Lambda_181_60019(slot, std::ptr::null_mut::<rt::c_void>(), params, callback)
    }

    // static
    #[inline(always)]
    pub unsafe fn GenerationalBarrier_2(params: *const WriteBarrier_Params, slot: *const rt::c_void) {
        let local_data: *const CagedHeapLocalData = CagedHeapLocalData::Get();
        let age_table: *const AgeTable = &raw const (*local_data).age_table;
        // Bail out if the slot (precise or imprecise) is in young generation.
        if AgeTable::GetAge(age_table, (*params).slot_offset) == age_table_age::kYoung {
            return;
        }
        // Dispatch between different types of barriers.
        // TODO(chromium:1029379): Consider reload local_data in the slow path to
        // reduce register pressure.
        Self::GenerationalBarrierForSourceObjectSlow(local_data, slot, (*params).heap);
    }
}
