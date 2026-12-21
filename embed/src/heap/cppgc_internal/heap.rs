// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap.cc, src/heap/cppgc-internal/heap.h
// What libv8.so has in another form than src/heap/cppgc_internal/heap.rs, or alone.

use super::*;
use crate::include::cppgc::platform::PlatformVtable;

unsafe extern "C" fn heap_vtable_destroy(p0: *mut heap::Heap) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(Heap, base_heap)).cast::<Heap>().destroy()
}

unsafe extern "C" fn heap_vtable_delete(p0: *mut heap::Heap) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(Heap, base_heap)).cast::<Heap>().destroy();
    rt::operator_delete(Ptr::new(p0 as *mut u8).sub(offset_of!(Heap, base_heap)).cast::<rt::c_void>());
}

pub static HEAP_VTABLE: rt::Const<(
    rt::VTable<HeapVtable>,
    rt::VTable<heap::HeapVtable>,
    rt::VTable<GarbageCollectorVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HeapVtable {
            on_move: |p0, p1, p2, p3| unsafe { Ptr::new(p0 as *mut HeapBase).on_move(Ptr::new(p1), Ptr::new(p2), p3) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            stack: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut HeapBase).stack();
                p_.raw()
            },
            set_override_stack_state: |p0, p1| unsafe {
                (*p0).set_override_stack_state(EmbedderStackState::from_raw(p1))
            },
            clear_overridden_stack_state: |p0| unsafe { (*p0).clear_overridden_stack_state() },
            is_gc_forbidden: |p0| unsafe { Ptr::new(p0 as *mut HeapBase).is_gc_forbidden() },
            start_incremental_garbage_collection_for_testing: |p0| unsafe {
                (*p0).start_incremental_garbage_collection_for_testing()
            },
            finalize_incremental_garbage_collection_for_testing: |p0, p1| unsafe {
                (*p0).finalize_incremental_garbage_collection_for_testing(EmbedderStackState::from_raw(p1))
            },
            current_thread_is_heap_thread: |p0| unsafe {
                Ptr::new(p0 as *mut HeapBase).current_thread_is_heap_thread()
            },
            finalize_incremental_garbage_collection_if_needed: |p0, p1| unsafe {
                (*p0).finalize_incremental_garbage_collection_if_needed(EmbedderStackState::from_raw(p1))
            },
            is_gc_allowed: |p0| unsafe { Ptr::new(p0 as *mut HeapBase).is_gc_allowed() },
            collect_garbage: |p0, p1| unsafe { (*p0).collect_garbage(p1) },
            start_incremental_garbage_collection: |p0, p1| unsafe { (*p0).start_incremental_garbage_collection(p1) },
            retry_allocate: |p0, p1| unsafe { (*p0).retry_allocate(p1) },
            epoch: |p0| unsafe { (*p0).epoch() },
            overridden_stack_state: |p0| unsafe { (*p0).overridden_stack_state() },
            update_allocation_timeout: |p0| unsafe { (*p0).update_allocation_timeout() },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(Heap, base_heap) as isize),
        type_info: ptr::null(),
        slots: heap::HeapVtable { destroy: heap_vtable_destroy, delete: heap_vtable_delete },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(Heap, base_garbage_collector) as isize),
        type_info: ptr::null(),
        slots: GarbageCollectorVtable {
            collect_garbage: |p0, p1| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(Heap, base_garbage_collector)).cast::<Heap>().collect_garbage(p1)
            },
            start_incremental_garbage_collection: |p0, p1| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(Heap, base_garbage_collector))
                    .cast::<Heap>()
                    .start_incremental_garbage_collection(p1)
            },
            retry_allocate: |p0, p1| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(Heap, base_garbage_collector)).cast::<Heap>().retry_allocate(p1)
            },
            epoch: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(Heap, base_garbage_collector)).cast::<Heap>().epoch()
            },
            overridden_stack_state: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(Heap, base_garbage_collector))
                    .cast::<Heap>()
                    .overridden_stack_state()
            },
            set_override_stack_state: |p0, p1| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(Heap, base_garbage_collector))
                    .cast::<Heap>()
                    .set_override_stack_state(EmbedderStackState::from_raw(p1))
            },
            clear_overridden_stack_state: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(Heap, base_garbage_collector))
                    .cast::<Heap>()
                    .clear_overridden_stack_state()
            },
            update_allocation_timeout: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(Heap, base_garbage_collector))
                    .cast::<Heap>()
                    .update_allocation_timeout()
            },
        },
    },
));

pub unsafe fn heap_create_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = heap::Heap::create(rt::from_c_words::<shared_ptr<Platform>, 2>([i0, i1]), Ptr::new(i2 as *mut HeapOptions));
    let w_r = rt::c_words::<unique_ptr<heap::Heap, default_delete<heap::Heap>>, 1>(r);
    w_r[0]
}

pub unsafe fn heap_force_garbage_collection_slow_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    heap::Heap::force_garbage_collection_slow(
        rt::this(Ptr::new(i0 as *mut heap::Heap)),
        Ptr::new(i1 as *mut i8),
        Ptr::new(i2 as *mut i8),
        EmbedderStackState::from_raw(i3 as i32),
    );
    0
}

pub unsafe fn heap_get_allocation_handle_for_cxx(i0: usize) -> usize {
    let r = heap::Heap::get_allocation_handle(rt::this(Ptr::new(i0 as *mut heap::Heap)));
    r.raw() as usize
}

pub unsafe fn heap_get_heap_handle_for_cxx(i0: usize) -> usize {
    let r = heap::Heap::get_heap_handle(rt::this(Ptr::new(i0 as *mut heap::Heap)));
    r.raw() as usize
}

impl Heap {
    pub unsafe fn construct(&self, mut platform: shared_ptr<Platform>, options: Ptr<HeapOptions>) {
        let _platform = rt::guard(platform.p());
        self.m().vptr = Ptr::new(rt::table!(HEAP_VTABLE));
        self.m().base_heap.vptr = Ptr::new(rt::table!(HEAP_VTABLE, 1));
        self.m().base_garbage_collector.vptr = Ptr::new(rt::table!(HEAP_VTABLE, 2));
        HeapBase::construct(
            self,
            shared_ptr::new_copy(platform),
            options.custom_spaces.p(),
            options.stack_support,
            options.marking_support,
            options.sweeping_support,
            self.gc_invoker.base.p(),
            options.stack_start_marker,
            options.allocation_sampler,
        );
        *rt::base_after!(self.p(), HeapBase, heap::Heap).m() = heap::Heap::new();
        self.m().base_garbage_collector = GarbageCollector::new();
        self.m().vptr = Ptr::new(rt::table!(HEAP_VTABLE));
        self.m().base_heap.vptr = Ptr::new(rt::table!(HEAP_VTABLE, 1));
        self.m().base_garbage_collector.vptr = Ptr::new(rt::table!(HEAP_VTABLE, 2));
        self.m().config = GCConfig::new();
        self.gc_invoker.construct(self.base_garbage_collector.p(), self.platform.get(), options.stack_support);
        self.growing.construct(
            self.gc_invoker.p().cast(),
            self.stats_collector.get(),
            options.resource_constraints,
            options.marking_support,
            options.sweeping_support,
        );
        self.m().generational_gc_enabled = false;
        self.m().epoch = 0;
        self.m().override_stack_state = optional_2::<EmbedderStackState>::new();
        rt::check!(
            !!(!!matches!(options.marking_support, HeapMarkingType::Atomic) || {
                let object = self.platform.arrow();
                rt::scoped!(
                    shared_ptr<TaskRunner>,
                    t = rt::same_bytes(((*object.cast::<Ptr<PlatformVtable>>()).get_foreground_task_runner)(
                        object.raw()
                    ))
                );
                t.to_bool()
            }),
            v8_fatal,
            c"options.marking_support != HeapBase::MarkingType::kAtomic implies platform_->GetForegroundTaskRunner()"
        );
        rt::check!(
            !!(!!matches!(options.sweeping_support, HeapSweepingType::Atomic) || {
                let object = self.platform.arrow();
                rt::scoped!(
                    shared_ptr<TaskRunner>,
                    t = rt::same_bytes(((*object.cast::<Ptr<PlatformVtable>>()).get_foreground_task_runner)(
                        object.raw()
                    ))
                );
                t.to_bool()
            }),
            v8_fatal,
            c"options.sweeping_support != HeapBase::SweepingType::kAtomic implies platform_->GetForegroundTaskRunner()"
        );
        self.object_allocator().update_allocation_timeout();
    }
}
