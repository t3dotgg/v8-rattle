// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/local-heap-inl.h, src/heap/local-heap.cc, src/heap/local-heap.h
// What libv8.so has in another form than src/heap/local_heap.rs, or alone.

use super::*;
use crate::include::v8_platform::{PlatformVtable, ScopedBoostablePriorityVtable};

impl LocalHeap {
    /// The parameter `stack_start` is only used for stack-allocated instances,
    /// where `kind == ThreadKind::Background`.
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        kind: ThreadKind,
        mut persistent_handles: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
        mut stack_start: StackSlot,
    ) {
        let _persistent_handles = rt::guard(&raw mut persistent_handles);
        (*this).heap = heap;
        _ = PtrComprCageAccessScope::new(Heap::isolate(heap));
        (*this).is_main_thread = matches!(kind, ThreadKind::Main);
        (*this).state = AtomicThreadState::new(LocalHeapThreadState::parked());
        (*this).allocation_failed = false;
        (*this).nested_parked_scopes = 0;
        (*this).saved_current_local_heap = std::ptr::null_mut::<Self>();
        (*this).saved_current_isolate = std::ptr::null_mut::<Isolate>();
        (*this).prev = std::ptr::null_mut::<Self>();
        (*this).next = std::ptr::null_mut::<Self>();
        let p = rt::operator_new(size_of::<LocalHandles>()) as *mut LocalHandles;
        LocalHandles::construct(p);
        (*this).handles = unique_ptr::<LocalHandles, default_delete<LocalHandles>>::with_p(p);
        (*this).persistent_handles =
            unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::new_move(&raw mut persistent_handles);
        (*this).marking_barrier = unique_ptr::<MarkingBarrier, default_delete<MarkingBarrier>>::new();
        (*this).boostable_priority =
            unique_ptr::<ScopedBoostablePriority, default_delete<ScopedBoostablePriority>>::new();
        (*this).gc_epilogue_callbacks = GCCallbacksInSafepoint::new();
        <SmallVector<*mut GCRootsProvider, 4>>::construct::<{ INLINE_SIZE_4 }>(&raw mut (*this).roots_providers);
        HeapAllocator::construct(&raw mut (*this).heap_allocator, this);
        (*this).saved_marking_barrier = std::ptr::null_mut::<MarkingBarrier>();
        Stack::construct(&raw mut (*this).stack);
        (*this).stack_start_scope = OptionalStackStartScope::new();
        if !Self::is_main_thread(this) {
            HeapAllocator::setup(&raw mut (*this).heap_allocator);
            Self::set_up_marking_barrier(this);
            let object = V8::get_current_platform();
            unique_ptr::<ScopedBoostablePriority, default_delete<ScopedBoostablePriority>>::assign_move_scoped_boostable_priority(&raw mut (*this).boostable_priority, &mut rt::scoped(rt::same_bytes::<_, unique_ptr<ScopedBoostablePriority, default_delete<ScopedBoostablePriority>>>(((**(object as *const *const PlatformVtable)).create_boostable_priority_scope)(object))).0);
        }
        IsolateSafepoint::add_local_heap(Heap::safepoint((*this).heap), this, move || {
            if !Self::is_main_thread(this) {
                (*this).saved_marking_barrier = WriteBarrier::set_for_thread((*this).marking_barrier.get());
                if IncrementalMarking::is_marking(Heap::incremental_marking((*this).heap)) {
                    MarkingBarrier::activate(
                        (*this).marking_barrier.arrow(),
                        IncrementalMarking::is_compacting(Heap::incremental_marking((*this).heap)),
                        IncrementalMarking::marking_mode(Heap::incremental_marking((*this).heap)),
                    );
                }
                Self::set_up_shared_marking(this);
            }
        });
        (*this).persistent_handles.to_bool();
        if !Self::is_main_thread(this) {
            (*this).saved_current_local_heap = Self::try_get_current();
            // Set the stack start for the outermost background `LocalHeap` on this
            // thread. When `saved_current_local_heap->is_main_thread()` is true, a
            // parked main thread is constructing a background `LocalHeap` (whose
            // segment in `Stack::background_stacks` is separate from the main thread's
            // `Stack::current_segment`). For nested background `LocalHeap`s, keep the
            // outermost stack start because `Stack::background_stacks` only stores a
            // single segment per thread.
            if (*this).saved_current_local_heap.is_null() || Self::is_main_thread((*this).saved_current_local_heap) {
                OptionalStackStartScope::emplace_stack_slot(&raw mut (*this).stack_start_scope, &raw mut stack_start);
            }
            (*this).saved_current_isolate = Isolate::try_get_current();
            Isolate::set_current(Heap::isolate((*this).heap));
            Self::set_current(this);
        }
        Stack::set_scan_simulator_callback(
            &raw mut (*this).stack,
            Some(Isolate::iterate_registers_and_stack_of_simulator),
        );
    }

    pub unsafe fn destroy(this: *mut Self) {
        // Park thread since removing the local heap could block.
        Self::ensure_parked_before_destruction(this);
        IsolateSafepoint::remove_local_heap(Heap::safepoint((*this).heap), this, move || {
            Self::free_linear_allocation_areas(this);
            if !Self::is_main_thread(this) {
                MarkingBarrier::publish_if_needed((*this).marking_barrier.arrow());
                MarkingBarrier::publish_shared_if_needed((*this).marking_barrier.arrow());
                WriteBarrier::set_for_thread((*this).saved_marking_barrier);
            }
        });
        if !Self::is_main_thread(this) {
            Isolate::set_current((*this).saved_current_isolate);
            Self::set_current((*this).saved_current_local_heap);
        }
        OptionalStackStartScope::destroy(&raw mut (*this).stack_start_scope);
        Stack::destroy(&raw mut (*this).stack);
        HeapAllocator::destroy(&raw mut (*this).heap_allocator);
        <SmallVector<*mut GCRootsProvider, 4>>::destroy(&raw mut (*this).roots_providers);
        GCCallbacksInSafepoint::destroy(&raw mut (*this).gc_epilogue_callbacks);
        unique_ptr::<ScopedBoostablePriority, default_delete<ScopedBoostablePriority>>::destroy_scoped_boostable_priority(&raw mut (*this).boostable_priority);
        unique_ptr::<MarkingBarrier, default_delete<MarkingBarrier>>::destroy_2::<()>(&raw mut (*this).marking_barrier);
        unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::destroy_2::<()>(
            &raw mut (*this).persistent_handles,
        );
        unique_ptr::<LocalHandles, default_delete<LocalHandles>>::destroy_2::<()>(&raw mut (*this).handles);
    }

    pub unsafe fn boost_priority(this: *mut Self) {
        if (*this).boostable_priority.to_bool() {
            let object = (*this).boostable_priority.arrow();
            ((**(object as *const *const ScopedBoostablePriorityVtable)).boost_priority)(object);
        }
    }

    pub unsafe fn reset_priority(this: *mut Self) {
        if (*this).boostable_priority.to_bool() {
            let object = (*this).boostable_priority.arrow();
            ((**(object as *const *const ScopedBoostablePriorityVtable)).reset)(object);
        }
    }

    pub unsafe fn set_up_marking_barrier(this: *mut Self) {
        unique_ptr::<MarkingBarrier, default_delete<MarkingBarrier>>::assign_move_unique_ptr(
            &raw mut (*this).marking_barrier,
            &mut rt::scoped(make_unique_4::<
                *mut Self,
                unique_ptr<MarkingBarrier, default_delete<MarkingBarrier>>,
                MarkingBarrier,
            >(this))
            .0,
        );
    }
}

impl LocalHeap {
    /// Adds a callback that is invoked with the given |data| after each GC.
    /// The callback is invoked on the main thread before any background thread
    /// resumes. The callback must not allocate or make any other calls that
    /// can trigger GC.
    pub unsafe fn add_gc_epilogue_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut rt::c_void)>,
        data: *mut rt::c_void,
        gc_type: GCCallbacksInSafepointGCType,
    ) {
        GCCallbacksInSafepoint::add(&raw mut (*this).gc_epilogue_callbacks, callback, data, gc_type);
    }

    pub unsafe fn remove_gc_epilogue_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        GCCallbacksInSafepoint::remove(&raw mut (*this).gc_epilogue_callbacks, callback, data);
    }
}
