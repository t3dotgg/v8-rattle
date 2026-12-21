// Copyright 2020 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/write-barrier.cc, src/heap/cppgc-internal/write-barrier.h

use crate::include::cppgc::heap_consistency::DisallowGarbageCollectionScope;
use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::cppgc::internal::caged_heap_local_data::{AgeTable, AgeTableAge, CagedHeapLocalData};
use crate::include::cppgc::internal::member_storage::CompressedPointer;
use crate::include::cppgc::internal::write_barrier::{WriteBarrier, WriteBarrierParams, WriteBarrierType};
use crate::include::cppgc::sentinel_pointer::SENTINEL_POINTER;
use crate::include::cppgc::visitor::Visitor;
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::marker::MarkerBaseWriteBarrierType;
use rt::{Place as _, Ptr, Text as _};
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::atomic_entry_flag::AtomicEntryFlag;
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
    pub unsafe fn enter() { WRITE_BARRIER_ENABLED.p().enter(); }

    #[inline]
    pub unsafe fn exit() { WRITE_BARRIER_ENABLED.p().exit(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungGenerationEnabler {
    pub is_enabled: usize,
    pub mutex: Mutex,
}

impl YoungGenerationEnabler {
    #[inline]
    pub unsafe fn construct(&self) { self.mutex.construct(); }
}

#[cfg(not(feature = "libv8.so"))]
pub static WRITE_BARRIER_ENABLED: rt::Global<AtomicEntryFlag> = rt::Global::zeroed();

impl WriteBarrier {
    #[inline(never)]
    pub unsafe fn dijkstra_marking_barrier_slow_with_sentinel_check(value: Ptr<rt::c_void>) {
        if value.is_null() || value == SENTINEL_POINTER.to_ptr::<rt::c_void>() {
            return;
        }
        Self::dijkstra_marking_barrier_slow(value);
    }

    #[inline(never)]
    pub unsafe fn dijkstra_marking_barrier_slow(value: Ptr<rt::c_void>) {
        let page = BasePage::from_payload(value);
        let heap = page.heap();
        // get_write_barrier_type() checks marking state.
        rt::dcheck!(!heap.marker().is_null());
        // No write barriers should be executed from atomic pause marking.
        rt::dcheck!(!heap.in_atomic_pause());
        rt::dcheck!(heap.base_heap_handle.is_incremental_marking_in_progress());
        let header = page.object_header_from_inner_address::<{ AccessMode::NonAtomic as u8 }>(value);
        heap.marker().write_barrier_for_object::<{ MarkerBaseWriteBarrierType::Dijkstra as i32 }>(header);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(never)]
    pub unsafe fn dijkstra_marking_barrier_range_slow(
        heap_handle: Ptr<HeapHandle>,
        first_element: Ptr<rt::c_void>,
        element_size: usize,
        mut number_of_elements: usize,
        trace_callback: Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
    ) {
        let heap_base = HeapBase::from_mut(heap_handle);
        // get_write_barrier_type() checks marking state.
        rt::dcheck!(!heap_base.marker().is_null());
        // No write barriers should be executed from atomic pause marking.
        rt::dcheck!(!heap_base.in_atomic_pause());
        rt::object!(disallow_gc_scope = DisallowGarbageCollectionScope::construct(heap_base.base_heap_handle.p()));
        let mut array = first_element.cast::<i8>();
        while {
            let v = number_of_elements;
            number_of_elements = v.wrapping_sub(1);
            v
        } > 0
        {
            rt::known(trace_callback)(heap_base.marker().visitor().raw(), array.raw() as *const rt::c_void);
            array = array.add(element_size);
        }
    }

    #[inline(never)]
    pub unsafe fn steele_marking_barrier_slow_with_sentinel_check(value: Ptr<rt::c_void>) {
        if value.is_null() || value == SENTINEL_POINTER.to_ptr::<rt::c_void>() {
            return;
        }
        Self::steele_marking_barrier_slow(value);
    }

    #[inline(never)]
    pub unsafe fn steele_marking_barrier_slow(value: Ptr<rt::c_void>) {
        let page = BasePage::from_payload(value);
        let heap = page.heap();
        // get_write_barrier_type() checks marking state.
        rt::dcheck!(!heap.marker().is_null());
        // No write barriers should be executed from atomic pause marking.
        rt::dcheck!(!heap.in_atomic_pause());
        rt::dcheck!(heap.base_heap_handle.is_incremental_marking_in_progress());
        let header = page.object_header_from_inner_address::<{ AccessMode::NonAtomic as u8 }>(value);
        heap.marker().write_barrier_for_object::<{ MarkerBaseWriteBarrierType::Steele as i32 }>(header);
    }

    #[inline(never)]
    pub unsafe fn generational_barrier_slow(
        local_data: Ptr<CagedHeapLocalData>,
        age_table: Ptr<AgeTable>,
        slot: Ptr<rt::c_void>,
        value_offset: usize,
        heap_handle: Ptr<HeapHandle>,
    ) {
        rt::dcheck!(!slot.is_null());
        rt::dcheck!(!heap_handle.is_null());
        rt::dcheck!(CAGED_HEAP_MAX_RESERVATION_SIZE > value_offset);
        // A write during atomic pause (e.g. pre-finalizer) may trigger the slow path
        // of the barrier. This is a result of the order of bailouts where not marking
        // results in applying the generational barrier.
        let heap = HeapBase::from_mut(heap_handle);
        if heap.in_atomic_pause() {
            return;
        }
        if value_offset > 0 && matches!(age_table.get_age(value_offset), AgeTableAge::Old) {
            return;
        }
        // Record slot.
        heap.remembered_set().add_slot(slot);
    }

    #[inline(never)]
    pub unsafe fn generational_barrier_for_uncompressed_slot_slow(
        local_data: Ptr<CagedHeapLocalData>,
        age_table: Ptr<AgeTable>,
        slot: Ptr<rt::c_void>,
        value_offset: usize,
        heap_handle: Ptr<HeapHandle>,
    ) {
        rt::dcheck!(!slot.is_null());
        rt::dcheck!(!heap_handle.is_null());
        rt::dcheck!(CAGED_HEAP_MAX_RESERVATION_SIZE > value_offset);
        // A write during atomic pause (e.g. pre-finalizer) may trigger the slow path
        // of the barrier. This is a result of the order of bailouts where not marking
        // results in applying the generational barrier.
        let heap = HeapBase::from_mut(heap_handle);
        if heap.in_atomic_pause() {
            return;
        }
        if value_offset > 0 && matches!(age_table.get_age(value_offset), AgeTableAge::Old) {
            return;
        }
        // Record slot.
        heap.remembered_set().add_uncompressed_slot(slot);
    }

    #[inline(never)]
    pub unsafe fn generational_barrier_for_source_object_slow(
        local_data: Ptr<CagedHeapLocalData>,
        inner_pointer: Ptr<rt::c_void>,
        heap_handle: Ptr<HeapHandle>,
    ) {
        rt::dcheck!(!inner_pointer.is_null());
        rt::dcheck!(!heap_handle.is_null());
        let heap = HeapBase::from_mut(heap_handle);
        let object_header = BasePage::from_inner_address(heap, inner_pointer)
            .object_header_from_inner_address::<{ AccessMode::Atomic as u8 }>(inner_pointer);
        // Record the source object.
        heap.remembered_set().add_source_object(object_header);
    }
}

impl YoungGenerationEnabler {
    pub unsafe fn instance() -> Ptr<Self> {
        if INSTANCE_INSTANCE_GUARD.begin() {
            INSTANCE_INSTANCE.p().construct_young_generation_enabler();
            INSTANCE_INSTANCE_GUARD.end();
        }
        INSTANCE_INSTANCE.p().get()
    }
}

pub static INSTANCE_INSTANCE: rt::Global<LeakyObject<YoungGenerationEnabler>> = rt::Global::zeroed();

pub static INSTANCE_INSTANCE_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl YoungGenerationEnabler {
    pub unsafe fn enable() {
        let instance = Self::instance();
        let _unused_ = rt::scoped(MutexGuard::new(instance.mutex.p()));
        instance.m().is_enabled = instance.is_enabled.wrapping_add(1);
        if instance.is_enabled == 1 {
            // Enter the flag so that the check in the write barrier will always trigger
            // when young generation is enabled.
            FlagUpdater::enter();
        }
    }

    pub unsafe fn disable() {
        let instance = Self::instance();
        let _unused_ = rt::scoped(MutexGuard::new(instance.mutex.p()));
        rt::dcheck!(0 < instance.is_enabled);
        instance.m().is_enabled = instance.is_enabled.wrapping_sub(1);
        if instance.is_enabled == 0 {
            FlagUpdater::exit();
        }
    }

    pub unsafe fn is_enabled() -> bool {
        let instance = Self::instance();
        let _unused_ = rt::scoped(MutexGuard::new(instance.mutex.p()));
        instance.is_enabled != 0
    }
}

impl WriteBarrier {
    /// A write barrier that combines `generational_barrier()` and
    /// `dijkstra_marking_barrier()`. We only pass a single parameter here to clobber
    /// as few registers as possible.
    #[inline(never)]
    pub unsafe fn combined_write_barrier_slow_compressed(slot: Ptr<rt::c_void>) {
        // DCHECK_NOT_NULL(slot);
        let value = CompressedPointer::decompress(*slot.cast::<u32>());
        let mut params = WriteBarrierParams::new();
        let type_ = Self::get_write_barrier_type_void(slot, value, params.p());
        match type_ {
            WriteBarrierType::Generational => {
                Self::generational_barrier_precise_slot(params.p(), slot);
            }
            WriteBarrierType::Marking => {
                Self::dijkstra_marking_barrier(params.p(), value);
            }
            WriteBarrierType::None => {
                // The fast checks are approximate and may trigger spuriously if any heap
                // has marking in progress. `get_write_barrier_type()` above is exact which
                // is the reason we could still observe a bailout here.
            }
        }
    }

    #[inline(never)]
    pub unsafe fn combined_write_barrier_slow_uncompressed(slot: Ptr<rt::c_void>) {
        // DCHECK_NOT_NULL(slot);
        let value = *slot.cast::<Ptr<rt::c_void>>();
        let mut params = WriteBarrierParams::new();
        let type_ = Self::get_write_barrier_type_void(slot, value, params.p());
        match type_ {
            WriteBarrierType::Generational => {
                Self::generational_barrier_precise_slot(params.p(), slot);
            }
            WriteBarrierType::Marking => {
                Self::dijkstra_marking_barrier(params.p(), value);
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
