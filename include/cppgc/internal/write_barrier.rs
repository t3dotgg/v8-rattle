// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/write-barrier.h

use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::cppgc::internal::atomic_entry_flag::AtomicEntryFlag;
use crate::include::cppgc::internal::base_page_handle::BasePageHandle;
use crate::include::cppgc::internal::caged_heap::CagedHeapBase;
use crate::include::cppgc::internal::caged_heap_local_data::{AgeTable, AgeTableAge, CagedHeapLocalData};
use crate::include::cppgc::visitor::Visitor;
use crate::src::heap::cppgc_internal::write_barrier::WRITE_BARRIER_ENABLED;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::Call;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrier {
    pub _empty: u8,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WriteBarrierType {
    None,
    Marking,
    Generational,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierParams {
    pub heap: *mut HeapHandle,
    pub slot_offset: usize,
    pub value_offset: usize,
}

impl WriteBarrierType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn type_(number: u8) -> Self {
        if !matches!(number, 0..=2) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl WriteBarrierParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { heap: std::ptr::null_mut::<HeapHandle>(), slot_offset: 0, value_offset: 0 } }
}

impl WriteBarrier {
    #[inline]
    pub unsafe fn is_enabled() -> bool { AtomicEntryFlag::might_be_entered(WRITE_BARRIER_ENABLED.p()) }
}

#[inline(always)]
pub unsafe fn set_and_return_type<const TYPE: u8>(params: *mut WriteBarrierParams) -> WriteBarrierType {
    WriteBarrierType::type_(TYPE)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTypeForCagedHeapPolicy {
    pub _empty: u8,
}

impl WriteBarrierTypeForCagedHeapPolicy {
    #[inline(always)]
    pub unsafe fn get_void(
        slot: *const rt::c_void,
        value: *const rt::c_void,
        params: *mut WriteBarrierParams,
        callback: WriteBarrierGetWriteBarrierTypeClosure,
    ) -> WriteBarrierType {
        ValueModeDispatchValuePresent::get_void(slot, value, params, callback)
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn get_value<HeapHandleCallback: Copy>(
        slot: *const rt::c_void,
        value: *mut rt::c_void,
        params: *mut WriteBarrierParams,
        callback: HeapHandleCallback,
    ) -> WriteBarrierType
    where
        HeapHandleCallback: Call,
    {
        ValueModeDispatchNoValuePresent::get::<HeapHandleCallback>(
            slot,
            std::ptr::null::<rt::c_void>(),
            params,
            callback,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueModeDispatchValuePresent {
    pub _empty: u8,
}

impl ValueModeDispatchValuePresent {
    #[inline(always)]
    pub unsafe fn get_void(
        slot: *const rt::c_void,
        value: *const rt::c_void,
        params: *mut WriteBarrierParams,
        p4: WriteBarrierGetWriteBarrierTypeClosure,
    ) -> WriteBarrierType {
        if !WriteBarrier::is_enabled() {
            return set_and_return_type::<{ WriteBarrierType::None as u8 }>(params);
        }
        Self::barrier_enabled_get(slot, value, params)
    }

    #[inline(always)]
    pub unsafe fn barrier_enabled_get(
        slot: *const rt::c_void,
        value: *const rt::c_void,
        params: *mut WriteBarrierParams,
    ) -> WriteBarrierType {
        let within_cage = CagedHeapBase::are_within_cage(slot, value);
        if !within_cage {
            return WriteBarrierType::None;
        }
        // We know that |value| points either within the normal page or to the
        // beginning of large-page, so extract the page header by bitmasking.
        let page = BasePageHandle::from_payload(value as *mut rt::c_void);
        let heap_handle = BasePageHandle::heap_handle(page);
        if !HeapHandle::is_incremental_marking_in_progress(heap_handle) {
            if !HeapHandle::is_young_generation_enabled(heap_handle) {
                return WriteBarrierType::None;
            }
            (*params).heap = heap_handle;
            (*params).slot_offset = CagedHeapBase::offset_from_address(slot);
            (*params).value_offset = CagedHeapBase::offset_from_address(value);
            return set_and_return_type::<{ WriteBarrierType::Generational as u8 }>(params);
        }
        // Use marking barrier.
        (*params).heap = heap_handle;
        set_and_return_type::<{ WriteBarrierType::Marking as u8 }>(params)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueModeDispatchNoValuePresent {
    pub _empty: u8,
}

impl ValueModeDispatchNoValuePresent {
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn get<HeapHandleCallback: Copy>(
        slot: *const rt::c_void,
        p2: *const rt::c_void,
        params: *mut WriteBarrierParams,
        callback: HeapHandleCallback,
    ) -> WriteBarrierType
    where
        HeapHandleCallback: Call,
    {
        if !WriteBarrier::is_enabled() {
            return set_and_return_type::<{ WriteBarrierType::None as u8 }>(params);
        }
        let handle = <HeapHandleCallback as Call>::call(&raw const callback);
        if !HeapHandle::is_incremental_marking_in_progress(handle) {
            if !HeapHandle::is_young_generation_enabled(handle) {
                return WriteBarrierType::None;
            }
            (*params).heap = handle;
            // Check if slot is on stack.
            if !CagedHeapBase::is_within_cage(slot) {
                return set_and_return_type::<{ WriteBarrierType::None as u8 }>(params);
            }
            (*params).slot_offset = CagedHeapBase::offset_from_address(slot);
            return set_and_return_type::<{ WriteBarrierType::Generational as u8 }>(params);
        }
        (*params).heap = handle;
        set_and_return_type::<{ WriteBarrierType::Marking as u8 }>(params)
    }
}

impl WriteBarrier {
    /// Returns the required write barrier for a given `slot` and `value`.
    #[inline(always)]
    pub unsafe fn get_write_barrier_type_void(
        slot: *const rt::c_void,
        value: *const rt::c_void,
        params: *mut WriteBarrierParams,
    ) -> WriteBarrierType {
        WriteBarrierTypeForCagedHeapPolicy::get_void(
            slot,
            value,
            params,
            WriteBarrierGetWriteBarrierTypeClosure { _empty: 0 },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierGetWriteBarrierTypeClosure {
    pub _empty: u8,
}

impl WriteBarrier {
    /// Returns the required write barrier for a given `slot`.
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn get_write_barrier_type_with_callback<HeapHandleCallback: Copy>(
        slot: *const rt::c_void,
        params: *mut WriteBarrierParams,
        callback: HeapHandleCallback,
    ) -> WriteBarrierType
    where
        HeapHandleCallback: Call,
    {
        WriteBarrierTypeForCagedHeapPolicy::get_value::<HeapHandleCallback>(
            slot,
            std::ptr::null_mut::<rt::c_void>(),
            params,
            callback,
        )
    }

    /// Returns the required write barrier for a given  `value`.
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn get_write_barrier_type(
        value: *const rt::c_void,
        params: *mut WriteBarrierParams,
    ) -> WriteBarrierType {
        WriteBarrierTypeForCagedHeapPolicy::get(value, params, WriteBarrierGetWriteBarrierTypeClosure_2 { _empty: 0 })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierGetWriteBarrierTypeClosure_2 {
    pub _empty: u8,
}

impl WriteBarrier {
    #[inline(always)]
    pub unsafe fn dijkstra_marking_barrier(params: *const WriteBarrierParams, object: *const rt::c_void) {
        // Caged heap already filters out sentinels.
        Self::dijkstra_marking_barrier_slow(object);
    }

    #[inline(always)]
    pub unsafe fn dijkstra_marking_barrier_range(
        params: *const WriteBarrierParams,
        first_element: *const rt::c_void,
        element_size: usize,
        number_of_elements: usize,
        trace_callback: Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
    ) {
        Self::dijkstra_marking_barrier_range_slow(
            (*params).heap,
            first_element,
            element_size,
            number_of_elements,
            trace_callback,
        );
    }

    #[inline(always)]
    pub unsafe fn steele_marking_barrier(params: *const WriteBarrierParams, object: *const rt::c_void) {
        // Caged heap already filters out sentinels.
        Self::steele_marking_barrier_slow(object);
    }

    #[inline(always)]
    pub unsafe fn generational_barrier_precise_slot(params: *const WriteBarrierParams, slot: *const rt::c_void) {
        let local_data = CagedHeapLocalData::get() as *const CagedHeapLocalData;
        let age_table = &raw const (*local_data).age_table;
        // Bail out if the slot (precise or imprecise) is in young generation.
        if matches!(AgeTable::get_age(age_table, (*params).slot_offset), AgeTableAge::Young) {
            return;
        }
        // Dispatch between different types of barriers.
        // TODO(chromium:1029379): Consider reload local_data in the slow path to
        // reduce register pressure.
        Self::generational_barrier_slow(local_data, age_table, slot, (*params).value_offset, (*params).heap);
    }
}
