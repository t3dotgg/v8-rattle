// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-base.cc, src/heap/cppgc-internal/heap-base.h
// What libv8.so has in another form than src/heap/cppgc_internal/heap_base.rs, or alone.

use super::*;
use crate::include::cppgc::platform::{AllocationSamplerVtable, PlatformVtable};
use crate::lib::memory::ConstructWithHeap_2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedAllocationSamplerVtable {
    pub destroy: unsafe extern "C" fn(*mut CheckedAllocationSampler),
    pub delete: unsafe extern "C" fn(*mut CheckedAllocationSampler),
    pub get_sample_interval: unsafe extern "C" fn(*const CheckedAllocationSampler) -> usize,
    pub on_allocated: unsafe extern "C" fn(*mut CheckedAllocationSampler, *mut rt::c_void, usize) -> bool,
    pub on_freed: unsafe extern "C" fn(*mut CheckedAllocationSampler, *mut rt::c_void),
    pub on_move: unsafe extern "C" fn(*mut CheckedAllocationSampler, *mut rt::c_void, *mut rt::c_void, usize) -> bool,
}

unsafe extern "C" fn checked_allocation_sampler_vtable_destroy(p0: *mut CheckedAllocationSampler) {
    CheckedAllocationSampler::destroy(p0)
}

unsafe extern "C" fn checked_allocation_sampler_vtable_delete(p0: *mut CheckedAllocationSampler) {
    CheckedAllocationSampler::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn checked_allocation_sampler_vtable_get_sample_interval(
    p0: *const CheckedAllocationSampler,
) -> usize {
    CheckedAllocationSampler::get_sample_interval(p0)
}

unsafe extern "C" fn checked_allocation_sampler_vtable_on_allocated(
    p0: *mut CheckedAllocationSampler,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    CheckedAllocationSampler::on_allocated(p0, p1, p2)
}

unsafe extern "C" fn checked_allocation_sampler_vtable_on_freed(
    p0: *mut CheckedAllocationSampler,
    p1: *mut rt::c_void,
) {
    CheckedAllocationSampler::on_freed(p0, p1)
}

unsafe extern "C" fn checked_allocation_sampler_vtable_on_move(
    p0: *mut CheckedAllocationSampler,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
    p3: usize,
) -> bool {
    CheckedAllocationSampler::on_move(p0, p1, p2, p3)
}

pub static CHECKED_ALLOCATION_SAMPLER_VTABLE: rt::Const<(rt::VTable<CheckedAllocationSamplerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CheckedAllocationSamplerVtable {
            destroy: checked_allocation_sampler_vtable_destroy,
            delete: checked_allocation_sampler_vtable_delete,
            get_sample_interval: checked_allocation_sampler_vtable_get_sample_interval,
            on_allocated: checked_allocation_sampler_vtable_on_allocated,
            on_freed: checked_allocation_sampler_vtable_on_freed,
            on_move: checked_allocation_sampler_vtable_on_move,
        },
    },));

impl CheckedAllocationSampler {
    pub unsafe fn get_sample_interval(this: *const Self) -> usize {
        rt::object!(no_gc = DisallowGarbageCollectionScope::construct(&raw mut (*(*this).heap).base_heap_handle));
        ((**((*this).sampler as *const *const AllocationSamplerVtable)).get_sample_interval)((*this).sampler)
    }

    pub unsafe fn on_allocated(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        rt::object!(no_gc = DisallowGarbageCollectionScope::construct(&raw mut (*(*this).heap).base_heap_handle));
        ((**((*this).sampler as *const *const AllocationSamplerVtable)).on_allocated)((*this).sampler, address, size)
    }

    pub unsafe fn on_freed(this: *mut Self, address: *mut rt::c_void) {
        rt::object!(no_gc = DisallowGarbageCollectionScope::construct(&raw mut (*(*this).heap).base_heap_handle));
        ((**((*this).sampler as *const *const AllocationSamplerVtable)).on_freed)((*this).sampler, address);
    }

    pub unsafe fn on_move(this: *mut Self, from: *mut rt::c_void, to: *mut rt::c_void, size: usize) -> bool {
        rt::object!(no_gc = DisallowGarbageCollectionScope::construct(&raw mut (*(*this).heap).base_heap_handle));
        ((**((*this).sampler as *const *const AllocationSamplerVtable)).on_move)((*this).sampler, from, to, size)
    }
}

impl HeapBase {
    pub unsafe fn construct(
        this: *mut Self,
        mut platform: shared_ptr<Platform>,
        custom_spaces: *const VectorCustomSpaceBase,
        stack_support: StackSupport,
        marking_support: HeapMarkingType,
        sweeping_support: HeapSweepingType,
        garbage_collector: *mut GarbageCollector,
        mut stack_start_marker: optional<StackStartMarker>,
        allocation_sampler: *mut AllocationSampler,
    ) {
        let _platform = rt::guard(&raw mut platform);
        (*this).base_heap_handle = HeapHandle::new();
        *(this as *mut MoveListener) = MoveListener::new();
        (*this).base_move_listener.vptr = rt::table!(HEAP_BASE_VTABLE);
        (*this).heap_thread_id = OS::get_current_thread_id();
        RawHeap::construct(&raw mut (*this).raw_heap, this, custom_spaces);
        (*this).platform = <shared_ptr<Platform>>::new_move(&raw mut platform);
        (*this).oom_handler = make_unique::<
            FatalOutOfMemoryHandler,
            unique_ptr<FatalOutOfMemoryHandler, default_delete<FatalOutOfMemoryHandler>>,
        >(FatalOutOfMemoryHandler::with_heap(this));
        (*this).page_backend = Self::initialize_page_backend(Self::page_allocator(this));
        HeapRegistrySubscription::construct(&raw mut (*this).heap_registry_subscription, this);
        (*this).stats_collector =
            make_unique_4::<*mut Platform, unique_ptr<StatsCollector, default_delete<StatsCollector>>, StatsCollector>(
                (*this).platform.get(),
            );
        (*this).stack = make_unique_3::<Stack>();
        (*this).prefinalizer_handler = make_unique_5::<Self, PreFinalizerHandler>(this);
        (*this).marker = unique_ptr::<MarkerBase, default_delete<MarkerBase>>::new();
        (*this).allocation_sampler = if !allocation_sampler.is_null() {
            OptionalCheckedAllocationSampler::with_in_place_t(IN_PLACE, this, allocation_sampler)
        } else {
            OptionalCheckedAllocationSampler::from_nullopt_t(NULLOPT)
        };
        Compactor::construct(&raw mut (*this).compactor, &raw mut (*this).raw_heap);
        ObjectAllocator::construct(
            &raw mut (*this).object_allocator,
            &raw mut (*this).raw_heap,
            (*this).page_backend.deref(),
            (*this).stats_collector.deref(),
            (*this).prefinalizer_handler.deref(),
            (*this).oom_handler.deref(),
            garbage_collector,
            if OptionalCheckedAllocationSampler::to_bool(&raw const (*this).allocation_sampler) {
                OptionalCheckedAllocationSampler::value_mut(&raw mut (*this).allocation_sampler)
            } else {
                std::ptr::null_mut::<CheckedAllocationSampler>()
            } as *mut AllocationSampler,
        );
        Sweeper::construct(&raw mut (*this).sweeper, this);
        PersistentRegion::construct(&raw mut (*this).strong_persistent_region, this, (*this).oom_handler.deref());
        PersistentRegion::construct(&raw mut (*this).weak_persistent_region, this, (*this).oom_handler.deref());
        CrossThreadPersistentRegion::construct(
            &raw mut (*this).strong_cross_thread_persistent_region,
            (*this).oom_handler.deref(),
        );
        CrossThreadPersistentRegion::construct(
            &raw mut (*this).weak_cross_thread_persistent_region,
            (*this).oom_handler.deref(),
        );
        (*this).allocation_observer_for_process_heap_statistics = AllocationObserverImpl::new();
        OldToNewRememberedSet::construct(&raw mut (*this).remembered_set, this);
        (*this).no_gc_scope = 0;
        (*this).disallow_gc_scope = 0;
        (*this).stack_support = stack_support;
        (*this).stack_state_of_prev_gc = EmbedderStackState::NoHeapPointers;
        (*this).stack_start_marker = stack_start_marker;
        (*this).in_atomic_pause = false;
        (*this).marking_support = marking_support;
        (*this).sweeping_support = sweeping_support;
        (*this).name_for_unnamed_object = HeapObjectNameForUnnamedObject::UseHiddenName;
        (*this).move_listeners = vector::<*mut MoveListener, allocator<*mut MoveListener>>::new();
        (*this).sampled_objects = FlatHashSetHeapObjectHeader_2::new();
        StatsCollector::register_observer(
            (*this).stats_collector.arrow(),
            &raw mut (*this).allocation_observer_for_process_heap_statistics as *mut StatsCollectorAllocationObserver,
        );
        let check_for_tls = Self::should_check_for_tls_on_stack(this);
        if stack_start_marker.to_bool() {
            Stack::set_stack_start(
                (*this).stack.arrow(),
                (*optional::<StackStartMarker>::arrow_mut_2(&raw mut stack_start_marker)).stack_start(),
                check_for_tls,
            );
        } else {
            Stack::set_stack_start(
                (*this).stack.arrow(),
                platform::Stack::get_effective_stack_start().to_void_ptr(),
                check_for_tls,
            );
        }
        if OptionalCheckedAllocationSampler::to_bool(&raw const (*this).allocation_sampler) {
            Self::register_move_listener(this, this as *mut MoveListener);
        }
    }
}

impl HeapBase {
    pub unsafe fn page_allocator(this: *const Self) -> *mut PageAllocator {
        let object = (*this).platform.arrow();
        ((**(object as *const *const PlatformVtable)).get_page_allocator)(object)
    }
}

rt::forward!(ClassNameAsHeapObjectNameScope as ConstructWithHeap_2<HeapBase>: construct(this: *mut Self, heap: *mut HeapBase) = Self::construct);
