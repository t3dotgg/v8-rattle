// Copyright 2020 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/write-barrier.cc, src/heap/cppgc-internal/write-barrier.h

use crate::include::cppgc::heap_consistency::DisallowGarbageCollectionScope;
use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::cppgc::internal::atomic_entry_flag::AtomicEntryFlag;
use crate::include::cppgc::internal::caged_heap_local_data::{AgeTable, CagedHeapLocalData, age_table_age};
use crate::include::cppgc::internal::member_storage::CompressedPointer;
use crate::include::cppgc::internal::write_barrier::{WriteBarrier, WriteBarrier_Params, write_barrier_type};
use crate::include::cppgc::sentinel_pointer::kSentinelPointer;
use crate::include::cppgc::visitor::Visitor;
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::marker::MarkerBase;
use crate::src::heap::cppgc_internal::remembered_set::OldToNewRememberedSet;

pub static WriteBarrier_write_barrier_enabled_: rt::Global<AtomicEntryFlag> = rt::Global::zeroed();

impl WriteBarrier {
    #[inline(never)]
    pub unsafe fn DijkstraMarkingBarrierSlowWithSentinelCheck(value: *const rt::c_void) {
        if value.is_null() || value == kSentinelPointer.to_void_ptr_const_void() {
            return;
        }
        Self::DijkstraMarkingBarrierSlow(value);
    }

    #[inline(never)]
    pub unsafe fn DijkstraMarkingBarrierSlow(value: *const rt::c_void) {
        let page = BasePage::internal_FromPayload_void_ptr_aee38(value);
        let heap = BasePage::heap(page) as *const HeapBase;
        // GetWriteBarrierType() checks marking state.
        // No write barriers should be executed from atomic pause marking.
        let header = BasePage::ObjectHeaderFromInnerAddress_342::<0>(page, value) as *mut HeapObjectHeader;
        MarkerBase::WriteBarrierForObject::<0>(HeapBase::marker(heap), header);
    }

    #[inline(never)]
    pub unsafe fn DijkstraMarkingBarrierRangeSlow(
        heap_handle: *mut HeapHandle,
        first_element: *const rt::c_void,
        element_size: usize,
        mut number_of_elements: usize,
        trace_callback: Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
    ) {
        let heap_base = HeapBase::internal_From_HeapHandle_ref_39c7f(heap_handle);
        // GetWriteBarrierType() checks marking state.
        // No write barriers should be executed from atomic pause marking.
        rt::local!(disallow_gc_scope, DisallowGarbageCollectionScope);
        DisallowGarbageCollectionScope::ctor(disallow_gc_scope, &raw mut (*heap_base).base_HeapHandle);
        let _disallow_gc_scope = rt::guard(disallow_gc_scope);
        let mut array = first_element as *const i8;
        while {
            let v_1 = number_of_elements;
            number_of_elements = v_1.wrapping_sub(1);
            v_1
        } > 0
        {
            rt::known(trace_callback)(MarkerBase::Visitor(HeapBase::marker(heap_base)), array as *const rt::c_void);
            array = array.add(element_size);
        }
    }

    #[inline(never)]
    pub unsafe fn SteeleMarkingBarrierSlowWithSentinelCheck(value: *const rt::c_void) {
        if value.is_null() || value == kSentinelPointer.to_void_ptr_const_void() {
            return;
        }
        Self::SteeleMarkingBarrierSlow(value);
    }

    #[inline(never)]
    pub unsafe fn SteeleMarkingBarrierSlow(value: *const rt::c_void) {
        let page = BasePage::internal_FromPayload_void_ptr_aee38(value);
        let heap = BasePage::heap(page) as *const HeapBase;
        // GetWriteBarrierType() checks marking state.
        // No write barriers should be executed from atomic pause marking.
        let header = BasePage::ObjectHeaderFromInnerAddress_342::<0>(page, value) as *mut HeapObjectHeader;
        MarkerBase::WriteBarrierForObject::<1>(HeapBase::marker(heap), header);
    }

    #[inline(never)]
    pub unsafe fn GenerationalBarrierSlow(
        local_data: *const CagedHeapLocalData,
        age_table: *const AgeTable,
        slot: *const rt::c_void,
        value_offset: usize,
        heap_handle: *mut HeapHandle,
    ) {
        // A write during atomic pause (e.g. pre-finalizer) may trigger the slow path
        // of the barrier. This is a result of the order of bailouts where not marking
        // results in applying the generational barrier.
        let heap = HeapBase::internal_From_HeapHandle_ref_39c7f(heap_handle);
        if HeapBase::in_atomic_pause(heap) {
            return;
        }
        if value_offset > 0 && AgeTable::GetAge(age_table, value_offset) == age_table_age::kOld {
            return;
        }
        // Record slot.
        OldToNewRememberedSet::AddSlot(HeapBase::remembered_set(heap), slot as *mut rt::c_void);
    }

    #[inline(never)]
    pub unsafe fn GenerationalBarrierForUncompressedSlotSlow(
        local_data: *const CagedHeapLocalData,
        age_table: *const AgeTable,
        slot: *const rt::c_void,
        value_offset: usize,
        heap_handle: *mut HeapHandle,
    ) {
        // A write during atomic pause (e.g. pre-finalizer) may trigger the slow path
        // of the barrier. This is a result of the order of bailouts where not marking
        // results in applying the generational barrier.
        let heap = HeapBase::internal_From_HeapHandle_ref_39c7f(heap_handle);
        if HeapBase::in_atomic_pause(heap) {
            return;
        }
        if value_offset > 0 && AgeTable::GetAge(age_table, value_offset) == age_table_age::kOld {
            return;
        }
        // Record slot.
        OldToNewRememberedSet::AddUncompressedSlot(HeapBase::remembered_set(heap), slot as *mut rt::c_void);
    }

    #[inline(never)]
    pub unsafe fn GenerationalBarrierForSourceObjectSlow(
        local_data: *const CagedHeapLocalData,
        inner_pointer: *const rt::c_void,
        heap_handle: *mut HeapHandle,
    ) {
        let heap = HeapBase::internal_From_HeapHandle_ref_39c7f(heap_handle);
        let object_header = BasePage::ObjectHeaderFromInnerAddress_342::<1>(
            BasePage::internal_FromInnerAddress_HeapBase_ptr_void_ptr_16d2f(heap, inner_pointer),
            inner_pointer,
        );
        // Record the source object.
        OldToNewRememberedSet::AddSourceObject(HeapBase::remembered_set(heap), object_header as *mut HeapObjectHeader);
    }
}

impl YoungGenerationEnabler {
    pub unsafe fn Instance() -> *mut Self {
        if YoungGenerationEnabler_Instance_instance_guard.begin() {
            LeakyObject::<Self, 16>::base_ctor_233_ccc0c(YoungGenerationEnabler_Instance_instance.p());
            YoungGenerationEnabler_Instance_instance_guard.end();
        }
        LeakyObject::<Self, 16>::base_get_79fc9(YoungGenerationEnabler_Instance_instance.p())
    }
}

pub static YoungGenerationEnabler_Instance_instance: rt::Global<LeakyObject<YoungGenerationEnabler, 16>> =
    rt::Global::zeroed();

pub static YoungGenerationEnabler_Instance_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

impl YoungGenerationEnabler {
    pub unsafe fn Enable() {
        let instance = Self::Instance();
        let _unused_ = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*instance).mutex_));
        (*instance).is_enabled_ = (*instance).is_enabled_.wrapping_add(1);
        if (*instance).is_enabled_ == 1 {
            // Enter the flag so that the check in the write barrier will always trigger
            // when young generation is enabled.
            WriteBarrier_FlagUpdater::Enter();
        }
    }

    pub unsafe fn Disable() {
        let instance = Self::Instance();
        let _unused_ = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*instance).mutex_));
        (*instance).is_enabled_ = (*instance).is_enabled_.wrapping_sub(1);
        if (*instance).is_enabled_ == 0 {
            WriteBarrier_FlagUpdater::Exit();
        }
    }

    pub unsafe fn IsEnabled() -> bool {
        let instance = Self::Instance();
        let _unused_ = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*instance).mutex_));
        (*instance).is_enabled_ != 0
    }
}

impl WriteBarrier {
    /// A write barrier that combines `GenerationalBarrier()` and
    /// `DijkstraMarkingBarrier()`. We only pass a single parameter here to clobber
    /// as few registers as possible.
    #[inline(never)]
    pub unsafe fn CombinedWriteBarrierSlow_0(slot: *const rt::c_void) {
        let value: *const rt::c_void = CompressedPointer::Decompress(*(slot as *const u32));
        let mut params = WriteBarrier_Params::new();
        let type_ = Self::GetWriteBarrierType_void_ptr(slot, value, &raw mut params);
        match type_ {
            write_barrier_type::kGenerational => {
                Self::GenerationalBarrier_0(&raw const params, slot);
            }
            write_barrier_type::kMarking => {
                Self::DijkstraMarkingBarrier(&raw const params, value);
            }
            write_barrier_type::kNone => {
                // The fast checks are approximate and may trigger spuriously if any heap
                // has marking in progress. `GetWriteBarrierType()` above is exact which
                // is the reason we could still observe a bailout here.
            }
            _ => {}
        }
    }

    #[inline(never)]
    pub unsafe fn CombinedWriteBarrierSlow_1(slot: *const rt::c_void) {
        let value = *(slot as *const *const rt::c_void);
        let mut params = WriteBarrier_Params::new();
        let type_ = Self::GetWriteBarrierType_void_ptr(slot, value, &raw mut params);
        match type_ {
            write_barrier_type::kGenerational => {
                Self::GenerationalBarrier_0(&raw const params, slot);
            }
            write_barrier_type::kMarking => {
                Self::DijkstraMarkingBarrier(&raw const params, value);
            }
            write_barrier_type::kNone => {
                // The fast checks are approximate and may trigger spuriously if any heap
                // has marking in progress. `GetWriteBarrierType()` above is exact which
                // is the reason we could still observe a bailout here.
            }
            _ => {}
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrier_FlagUpdater {
    pub _empty: u8,
}

impl WriteBarrier_FlagUpdater {
    #[inline]
    pub unsafe fn Enter() { AtomicEntryFlag::Enter(WriteBarrier_write_barrier_enabled_.p()); }

    #[inline]
    pub unsafe fn Exit() { AtomicEntryFlag::Exit(WriteBarrier_write_barrier_enabled_.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungGenerationEnabler {
    pub is_enabled_: usize,
    pub mutex_: Mutex,
}

impl YoungGenerationEnabler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { Mutex::ctor(&raw mut (*this).mutex_); }
}
