// Copyright 2020 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/write-barrier.cc, src/heap/cppgc-internal/write-barrier.h

use crate::include::cppgc::heap_consistency::DisallowGarbageCollectionScope;
use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::cppgc::internal::atomic_entry_flag::AtomicEntryFlag;
use crate::include::cppgc::internal::caged_heap_local_data::{AgeTable, AgeTableAge, CagedHeapLocalData};
use crate::include::cppgc::internal::member_storage::CompressedPointer;
use crate::include::cppgc::internal::write_barrier::{WriteBarrier, WriteBarrierParams, WriteBarrierType};
use crate::include::cppgc::sentinel_pointer::SENTINEL_POINTER;
use crate::include::cppgc::visitor::Visitor;
use crate::src::base::lazy_instance::{Construct_2, LeakyObject};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::marker::{MarkerBase, MarkerBaseWriteBarrierType};
use crate::src::heap::cppgc_internal::remembered_set::OldToNewRememberedSet;
#[cfg(feature = "libv8.so")]
use crate::imports::WRITE_BARRIER_ENABLED;
#[cfg(feature = "dchecks")]
use crate::{include::cppgc::internal::api_constants::CAGED_HEAP_MAX_RESERVATION_SIZE};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagUpdater {
    pub _empty: u8,
}

impl FlagUpdater {
    #[inline]
    pub unsafe fn enter() { AtomicEntryFlag::enter(WRITE_BARRIER_ENABLED.p()); }

    #[inline]
    pub unsafe fn exit() { AtomicEntryFlag::exit(WRITE_BARRIER_ENABLED.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungGenerationEnabler {
    pub is_enabled: usize,
    pub mutex: Mutex,
}

impl YoungGenerationEnabler {
    #[inline]
    pub unsafe fn construct(this: *mut Self) { Mutex::construct(&raw mut (*this).mutex); }
}

rt::forward!(YoungGenerationEnabler as Construct_2: construct(this: *mut Self) = Self::construct);

#[cfg(not(feature = "libv8.so"))]
pub static WRITE_BARRIER_ENABLED: rt::Global<AtomicEntryFlag> = rt::Global::zeroed();

impl WriteBarrier {
    #[inline(never)]
    pub unsafe fn dijkstra_marking_barrier_slow_with_sentinel_check(value: *const rt::c_void) {
        if value.is_null() || value == SENTINEL_POINTER.to_ptr_const::<rt::c_void>() {
            return;
        }
        Self::dijkstra_marking_barrier_slow(value);
    }

    #[inline(never)]
    pub unsafe fn dijkstra_marking_barrier_slow(value: *const rt::c_void) {
        let page = BasePage::from_payload(value);
        let heap = BasePage::heap(page) as *const HeapBase;
        // get_write_barrier_type() checks marking state.
        rt::dcheck!(!HeapBase::marker(heap).is_null());
        // No write barriers should be executed from atomic pause marking.
        rt::dcheck!(!HeapBase::in_atomic_pause(heap));
        rt::dcheck!(HeapHandle::is_incremental_marking_in_progress(&raw const (*heap).base_heap_handle));
        let header = BasePage::object_header_from_inner_address::<{ AccessMode::NonAtomic as u8 }>(page, value)
            as *mut HeapObjectHeader;
        MarkerBase::write_barrier_for_object::<{ MarkerBaseWriteBarrierType::Dijkstra as i32 }>(
            HeapBase::marker(heap),
            header,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(never)]
    pub unsafe fn dijkstra_marking_barrier_range_slow(
        heap_handle: *mut HeapHandle,
        first_element: *const rt::c_void,
        element_size: usize,
        mut number_of_elements: usize,
        trace_callback: Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
    ) {
        let heap_base = HeapBase::from_mut(heap_handle);
        // get_write_barrier_type() checks marking state.
        rt::dcheck!(!HeapBase::marker(heap_base).is_null());
        // No write barriers should be executed from atomic pause marking.
        rt::dcheck!(!HeapBase::in_atomic_pause(heap_base));
        rt::object!(
            disallow_gc_scope = DisallowGarbageCollectionScope::construct(&raw mut (*heap_base).base_heap_handle)
        );
        let mut array = first_element as *const i8;
        while {
            let v = number_of_elements;
            number_of_elements = v.wrapping_sub(1);
            v
        } > 0
        {
            rt::known(trace_callback)(MarkerBase::visitor(HeapBase::marker(heap_base)), array as *const rt::c_void);
            array = array.add(element_size);
        }
    }

    #[inline(never)]
    pub unsafe fn steele_marking_barrier_slow_with_sentinel_check(value: *const rt::c_void) {
        if value.is_null() || value == SENTINEL_POINTER.to_ptr_const::<rt::c_void>() {
            return;
        }
        Self::steele_marking_barrier_slow(value);
    }

    #[inline(never)]
    pub unsafe fn steele_marking_barrier_slow(value: *const rt::c_void) {
        let page = BasePage::from_payload(value);
        let heap = BasePage::heap(page) as *const HeapBase;
        // get_write_barrier_type() checks marking state.
        rt::dcheck!(!HeapBase::marker(heap).is_null());
        // No write barriers should be executed from atomic pause marking.
        rt::dcheck!(!HeapBase::in_atomic_pause(heap));
        rt::dcheck!(HeapHandle::is_incremental_marking_in_progress(&raw const (*heap).base_heap_handle));
        let header = BasePage::object_header_from_inner_address::<{ AccessMode::NonAtomic as u8 }>(page, value)
            as *mut HeapObjectHeader;
        MarkerBase::write_barrier_for_object::<{ MarkerBaseWriteBarrierType::Steele as i32 }>(
            HeapBase::marker(heap),
            header,
        );
    }

    #[inline(never)]
    pub unsafe fn generational_barrier_slow(
        local_data: *const CagedHeapLocalData,
        age_table: *const AgeTable,
        slot: *const rt::c_void,
        value_offset: usize,
        heap_handle: *mut HeapHandle,
    ) {
        rt::dcheck!(!slot.is_null());
        rt::dcheck!(!heap_handle.is_null());
        rt::dcheck!(CAGED_HEAP_MAX_RESERVATION_SIZE > value_offset);
        // A write during atomic pause (e.g. pre-finalizer) may trigger the slow path
        // of the barrier. This is a result of the order of bailouts where not marking
        // results in applying the generational barrier.
        let heap = HeapBase::from_mut(heap_handle);
        if HeapBase::in_atomic_pause(heap) {
            return;
        }
        if value_offset > 0 && matches!(AgeTable::get_age(age_table, value_offset), AgeTableAge::Old) {
            return;
        }
        // Record slot.
        OldToNewRememberedSet::add_slot(HeapBase::remembered_set(heap), slot as *mut rt::c_void);
    }

    #[inline(never)]
    pub unsafe fn generational_barrier_for_uncompressed_slot_slow(
        local_data: *const CagedHeapLocalData,
        age_table: *const AgeTable,
        slot: *const rt::c_void,
        value_offset: usize,
        heap_handle: *mut HeapHandle,
    ) {
        rt::dcheck!(!slot.is_null());
        rt::dcheck!(!heap_handle.is_null());
        rt::dcheck!(CAGED_HEAP_MAX_RESERVATION_SIZE > value_offset);
        // A write during atomic pause (e.g. pre-finalizer) may trigger the slow path
        // of the barrier. This is a result of the order of bailouts where not marking
        // results in applying the generational barrier.
        let heap = HeapBase::from_mut(heap_handle);
        if HeapBase::in_atomic_pause(heap) {
            return;
        }
        if value_offset > 0 && matches!(AgeTable::get_age(age_table, value_offset), AgeTableAge::Old) {
            return;
        }
        // Record slot.
        OldToNewRememberedSet::add_uncompressed_slot(HeapBase::remembered_set(heap), slot as *mut rt::c_void);
    }

    #[inline(never)]
    pub unsafe fn generational_barrier_for_source_object_slow(
        local_data: *const CagedHeapLocalData,
        inner_pointer: *const rt::c_void,
        heap_handle: *mut HeapHandle,
    ) {
        rt::dcheck!(!inner_pointer.is_null());
        rt::dcheck!(!heap_handle.is_null());
        let heap = HeapBase::from_mut(heap_handle);
        let object_header = BasePage::object_header_from_inner_address::<{ AccessMode::Atomic as u8 }>(
            BasePage::from_inner_address(heap, inner_pointer),
            inner_pointer,
        );
        // Record the source object.
        OldToNewRememberedSet::add_source_object(
            HeapBase::remembered_set(heap),
            object_header as *mut HeapObjectHeader,
        );
    }
}

impl YoungGenerationEnabler {
    pub unsafe fn instance() -> *mut Self {
        if INSTANCE_INSTANCE_GUARD.begin() {
            LeakyObject::<Self>::construct(INSTANCE_INSTANCE.p());
            INSTANCE_INSTANCE_GUARD.end();
        }
        LeakyObject::<Self>::get(INSTANCE_INSTANCE.p())
    }
}

pub static INSTANCE_INSTANCE: rt::Global<LeakyObject<YoungGenerationEnabler>> = rt::Global::zeroed();

pub static INSTANCE_INSTANCE_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl YoungGenerationEnabler {
    pub unsafe fn enable() {
        let instance = Self::instance();
        let _unused_ = rt::scoped(MutexGuard::new(&raw mut (*instance).mutex));
        (*instance).is_enabled = (*instance).is_enabled.wrapping_add(1);
        if (*instance).is_enabled == 1 {
            // Enter the flag so that the check in the write barrier will always trigger
            // when young generation is enabled.
            FlagUpdater::enter();
        }
    }

    pub unsafe fn disable() {
        let instance = Self::instance();
        let _unused_ = rt::scoped(MutexGuard::new(&raw mut (*instance).mutex));
        rt::dcheck!(0 < (*instance).is_enabled);
        (*instance).is_enabled = (*instance).is_enabled.wrapping_sub(1);
        if (*instance).is_enabled == 0 {
            FlagUpdater::exit();
        }
    }

    pub unsafe fn is_enabled() -> bool {
        let instance = Self::instance();
        let _unused_ = rt::scoped(MutexGuard::new(&raw mut (*instance).mutex));
        (*instance).is_enabled != 0
    }
}

impl WriteBarrier {
    /// A write barrier that combines `generational_barrier()` and
    /// `dijkstra_marking_barrier()`. We only pass a single parameter here to clobber
    /// as few registers as possible.
    #[inline(never)]
    pub unsafe fn combined_write_barrier_slow_compressed(slot: *const rt::c_void) {
        // DCHECK_NOT_NULL(slot);
        let value: *const rt::c_void = CompressedPointer::decompress(*(slot as *const u32));
        let mut params = WriteBarrierParams::new();
        let type_ = Self::get_write_barrier_type_void(slot, value, &raw mut params);
        match type_ {
            WriteBarrierType::Generational => {
                Self::generational_barrier_precise_slot(&raw const params, slot);
            }
            WriteBarrierType::Marking => {
                Self::dijkstra_marking_barrier(&raw const params, value);
            }
            WriteBarrierType::None => {
                // The fast checks are approximate and may trigger spuriously if any heap
                // has marking in progress. `get_write_barrier_type()` above is exact which
                // is the reason we could still observe a bailout here.
            }
        }
    }

    #[inline(never)]
    pub unsafe fn combined_write_barrier_slow_uncompressed(slot: *const rt::c_void) {
        // DCHECK_NOT_NULL(slot);
        let value = *(slot as *const *const rt::c_void);
        let mut params = WriteBarrierParams::new();
        let type_ = Self::get_write_barrier_type_void(slot, value, &raw mut params);
        match type_ {
            WriteBarrierType::Generational => {
                Self::generational_barrier_precise_slot(&raw const params, slot);
            }
            WriteBarrierType::Marking => {
                Self::dijkstra_marking_barrier(&raw const params, value);
            }
            WriteBarrierType::None => {
                // The fast checks are approximate and may trigger spuriously if any heap
                // has marking in progress. `get_write_barrier_type()` above is exact which
                // is the reason we could still observe a bailout here.
            }
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/write_barrier.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
