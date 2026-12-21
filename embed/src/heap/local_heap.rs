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
        &self,
        heap: Ptr<Heap>,
        kind: ThreadKind,
        mut persistent_handles: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
        mut stack_start: StackSlot,
    ) {
        let _persistent_handles = rt::guard(persistent_handles.p());
        self.m().heap = heap;
        _ = PtrComprCageAccessScope::new(heap.isolate());
        self.m().is_main_thread = matches!(kind, ThreadKind::Main);
        self.m().state = AtomicThreadState::new(LocalHeapThreadState::parked());
        self.m().allocation_failed = false;
        self.m().nested_parked_scopes = 0;
        self.m().saved_current_local_heap = Ptr::null();
        self.m().saved_current_isolate = Ptr::null();
        self.m().prev = Ptr::null();
        self.m().next = Ptr::null();
        let p = rt::operator_new(size_of::<LocalHandles>()).cast::<LocalHandles>();
        p.construct();
        self.m().handles = unique_ptr::<LocalHandles, default_delete<LocalHandles>>::with_ptr(p);
        self.m().persistent_handles = unique_ptr::new_move(persistent_handles.p());
        self.m().marking_barrier = unique_ptr::<MarkingBarrier, default_delete<MarkingBarrier>>::new();
        self.m().boostable_priority =
            unique_ptr::<ScopedBoostablePriority, default_delete<ScopedBoostablePriority>>::new();
        self.m().gc_epilogue_callbacks = GCCallbacksInSafepoint::new();
        self.roots_providers.construct();
        self.heap_allocator.construct(self.p());
        self.m().saved_marking_barrier = Ptr::null();
        self.stack.construct();
        self.m().stack_start_scope = OptionalStackStartScope::new();
        if !self.is_main_thread() {
            self.heap_allocator.setup();
            self.set_up_marking_barrier();
            self.boostable_priority.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(rt::same_bytes::<
                    u64,
                    unique_ptr<ScopedBoostablePriority, default_delete<ScopedBoostablePriority>>,
                >({
                    let object = V8::get_current_platform();
                    ((*object.cast::<Ptr<PlatformVtable>>()).create_boostable_priority_scope)(object.raw())
                }))
                .0,
            ));
        }
        self.heap.safepoint().add_local_heap(self.p(), move || {
            if !self.is_main_thread() {
                self.m().saved_marking_barrier = WriteBarrier::set_for_thread(self.marking_barrier.get());
                if self.heap.incremental_marking().is_marking() {
                    self.marking_barrier.activate(
                        self.heap.incremental_marking().is_compacting(),
                        self.heap.incremental_marking().marking_mode(),
                    );
                }
                self.set_up_shared_marking();
            }
        });
        self.persistent_handles.to_bool();
        if !self.is_main_thread() {
            self.m().saved_current_local_heap = Self::try_get_current();
            // Set the stack start for the outermost background `LocalHeap` on this
            // thread. When `saved_current_local_heap->is_main_thread()` is true, a
            // parked main thread is constructing a background `LocalHeap` (whose
            // segment in `Stack::background_stacks` is separate from the main thread's
            // `Stack::current_segment`). For nested background `LocalHeap`s, keep the
            // outermost stack start because `Stack::background_stacks` only stores a
            // single segment per thread.
            if self.saved_current_local_heap.is_null() || self.saved_current_local_heap.is_main_thread() {
                self.stack_start_scope.emplace_with_arg_2::<Ptr<StackSlot>, StackSlot>(stack_start.p());
            }
            self.m().saved_current_isolate = Isolate::try_get_current();
            Isolate::set_current(self.heap.isolate());
            Self::set_current(self.p());
        }
        self.stack.set_scan_simulator_callback(Some(Isolate::iterate_registers_and_stack_of_simulator_plain));
    }

    pub unsafe fn boost_priority(&self) {
        if self.boostable_priority.to_bool() {
            let object = self.boostable_priority.arrow();
            ((*object.cast::<Ptr<ScopedBoostablePriorityVtable>>()).boost_priority)(object.raw());
        }
    }

    pub unsafe fn reset_priority(&self) {
        if self.boostable_priority.to_bool() {
            let object = self.boostable_priority.arrow();
            ((*object.cast::<Ptr<ScopedBoostablePriorityVtable>>()).reset)(object.raw());
        }
    }
}

impl LocalHeap {
    /// Adds a callback that is invoked with the given |data| after each GC.
    /// The callback is invoked on the main thread before any background thread
    /// resumes. The callback must not allocate or make any other calls that
    /// can trigger GC.
    pub unsafe fn add_gc_epilogue_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*mut rt::c_void)>,
        data: Ptr<rt::c_void>,
        gc_type: GCCallbacksInSafepointGCType,
    ) {
        self.gc_epilogue_callbacks.add(callback, data, gc_type);
    }

    pub unsafe fn remove_gc_epilogue_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        self.gc_epilogue_callbacks.remove(callback, data);
    }
}
