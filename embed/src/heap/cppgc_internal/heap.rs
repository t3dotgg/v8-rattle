// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap.cc, src/heap/cppgc-internal/heap.h
// What libv8.so has in another form than src/heap/cppgc_internal/heap.rs, or alone.

use super::*;
use crate::include::cppgc::platform::PlatformVtable;

unsafe extern "C" fn heap_vtable_destroy(p0: *mut heap::Heap) {
    Heap::destroy((p0 as *mut u8).sub(offset_of!(Heap, base_heap)) as *mut Heap)
}

unsafe extern "C" fn heap_vtable_delete(p0: *mut heap::Heap) {
    Heap::destroy((p0 as *mut u8).sub(offset_of!(Heap, base_heap)) as *mut Heap);
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(Heap, base_heap)) as *mut rt::c_void);
}

pub static HEAP_VTABLE: rt::Const<(
    rt::VTable<HeapVtable>,
    rt::VTable<heap::HeapVtable>,
    rt::VTable<GarbageCollectorVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HeapVtable {
            on_move: |p0, p1, p2, p3| unsafe { HeapBase::on_move(p0 as *mut HeapBase, p1, p2, p3) },
            destroy: Heap::destroy,
            delete: |p0| unsafe {
                Heap::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            stack: |p0| unsafe { HeapBase::stack(p0 as *mut HeapBase) },
            set_override_stack_state: |p0, p1| unsafe {
                Heap::set_override_stack_state(p0, EmbedderStackState::from_raw(p1))
            },
            clear_overridden_stack_state: Heap::clear_overridden_stack_state,
            is_gc_forbidden: |p0| unsafe { HeapBase::is_gc_forbidden(p0 as *const HeapBase) },
            start_incremental_garbage_collection_for_testing: Heap::start_incremental_garbage_collection_for_testing,
            finalize_incremental_garbage_collection_for_testing: |p0, p1| unsafe {
                Heap::finalize_incremental_garbage_collection_for_testing(p0, EmbedderStackState::from_raw(p1))
            },
            current_thread_is_heap_thread: |p0| unsafe {
                HeapBase::current_thread_is_heap_thread(p0 as *const HeapBase)
            },
            finalize_incremental_garbage_collection_if_needed: |p0, p1| unsafe {
                Heap::finalize_incremental_garbage_collection_if_needed(p0, EmbedderStackState::from_raw(p1))
            },
            is_gc_allowed: |p0| unsafe { HeapBase::is_gc_allowed(p0 as *const HeapBase) },
            collect_garbage: Heap::collect_garbage,
            start_incremental_garbage_collection: Heap::start_incremental_garbage_collection,
            retry_allocate: Heap::retry_allocate,
            epoch: Heap::epoch,
            overridden_stack_state: Heap::overridden_stack_state,
            update_allocation_timeout: Heap::update_allocation_timeout,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(Heap, base_heap) as isize),
        type_info: std::ptr::null(),
        slots: heap::HeapVtable { destroy: heap_vtable_destroy, delete: heap_vtable_delete },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(Heap, base_garbage_collector) as isize),
        type_info: std::ptr::null(),
        slots: GarbageCollectorVtable {
            collect_garbage: |p0, p1| unsafe {
                Heap::collect_garbage((p0 as *mut u8).sub(offset_of!(Heap, base_garbage_collector)) as *mut Heap, p1)
            },
            start_incremental_garbage_collection: |p0, p1| unsafe {
                Heap::start_incremental_garbage_collection(
                    (p0 as *mut u8).sub(offset_of!(Heap, base_garbage_collector)) as *mut Heap,
                    p1,
                )
            },
            retry_allocate: |p0, p1| unsafe {
                Heap::retry_allocate((p0 as *mut u8).sub(offset_of!(Heap, base_garbage_collector)) as *mut Heap, p1)
            },
            epoch: |p0| unsafe {
                Heap::epoch((p0 as *const u8).sub(offset_of!(Heap, base_garbage_collector)) as *const Heap)
            },
            overridden_stack_state: |p0| unsafe {
                Heap::overridden_stack_state(
                    (p0 as *const u8).sub(offset_of!(Heap, base_garbage_collector)) as *const Heap
                )
            },
            set_override_stack_state: |p0, p1| unsafe {
                Heap::set_override_stack_state(
                    (p0 as *mut u8).sub(offset_of!(Heap, base_garbage_collector)) as *mut Heap,
                    EmbedderStackState::from_raw(p1),
                )
            },
            clear_overridden_stack_state: |p0| unsafe {
                Heap::clear_overridden_stack_state(
                    (p0 as *mut u8).sub(offset_of!(Heap, base_garbage_collector)) as *mut Heap
                )
            },
            update_allocation_timeout: |p0| unsafe {
                Heap::update_allocation_timeout(
                    (p0 as *mut u8).sub(offset_of!(Heap, base_garbage_collector)) as *mut Heap
                )
            },
        },
    },
));

pub unsafe fn heap_create_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = heap::Heap::create(rt::from_c_words::<shared_ptr<Platform>, 2>([i0, i1]), i2 as *mut HeapOptions);
    let w_r = rt::c_words::<unique_ptr<heap::Heap, default_delete<heap::Heap>>, 1>(r);
    w_r[0]
}

pub unsafe fn heap_force_garbage_collection_slow_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    heap::Heap::force_garbage_collection_slow(
        i0 as *mut heap::Heap,
        i1 as *const i8,
        i2 as *const i8,
        EmbedderStackState::from_raw(i3 as i32),
    );
    0
}

pub unsafe fn heap_get_allocation_handle_for_cxx(i0: usize) -> usize {
    let r = heap::Heap::get_allocation_handle(i0 as *mut heap::Heap);
    r as usize
}

pub unsafe fn heap_get_heap_handle_for_cxx(i0: usize) -> usize {
    let r = heap::Heap::get_heap_handle(i0 as *mut heap::Heap);
    r as usize
}

impl Heap {
    pub unsafe fn construct(this: *mut Self, mut platform: shared_ptr<Platform>, options: *mut HeapOptions) {
        let _platform = rt::guard(&raw mut platform);
        (*this).base_heap_base.base_move_listener.vptr = rt::table!(HEAP_VTABLE);
        (*this).base_heap.vptr = rt::table!(HEAP_VTABLE, 1);
        (*this).base_garbage_collector.vptr = rt::table!(HEAP_VTABLE, 2);
        HeapBase::construct(
            this as *mut HeapBase,
            <shared_ptr<Platform>>::new_copy(platform),
            &raw const (*options).custom_spaces,
            (*options).stack_support,
            (*options).marking_support,
            (*options).sweeping_support,
            &raw mut (*this).gc_invoker.base,
            (*options).stack_start_marker,
            (*options).allocation_sampler,
        );
        *rt::base_after::<HeapBase, _, heap::Heap>(this) = heap::Heap::new();
        (*this).base_garbage_collector = GarbageCollector::new();
        (*this).base_heap_base.base_move_listener.vptr = rt::table!(HEAP_VTABLE);
        (*this).base_heap.vptr = rt::table!(HEAP_VTABLE, 1);
        (*this).base_garbage_collector.vptr = rt::table!(HEAP_VTABLE, 2);
        (*this).config = GCConfig::new();
        GCInvoker::construct(
            &raw mut (*this).gc_invoker,
            &raw mut (*this).base_garbage_collector,
            (*this).base_heap_base.platform.get(),
            (*options).stack_support,
        );
        HeapGrowing::construct(
            &raw mut (*this).growing,
            &raw mut (*this).gc_invoker as *mut GarbageCollector,
            (*this).base_heap_base.stats_collector.get(),
            (*options).resource_constraints,
            (*options).marking_support,
            (*options).sweeping_support,
        );
        (*this).generational_gc_enabled = false;
        (*this).epoch = 0;
        (*this).override_stack_state = optional::<EmbedderStackState>::new_embedder_stack_state();
        rt::check!(
            !{
                rt::temp!(t, shared_ptr<TaskRunner>);
                !(!!matches!((*options).marking_support, HeapMarkingType::Atomic)
                    || (*{
                        let object = (*this).base_heap_base.platform.arrow();
                        *t.p() = ((**(object as *const *const PlatformVtable)).get_foreground_task_runner)(object);
                        t.live()
                    })
                    .to_bool())
            },
            v8_fatal,
            c"options.marking_support != HeapBase::MarkingType::kAtomic implies platform_->GetForegroundTaskRunner()"
        );
        rt::check!(
            !{
                rt::temp!(t, shared_ptr<TaskRunner>);
                !(!!matches!((*options).sweeping_support, HeapSweepingType::Atomic)
                    || (*{
                        let object = (*this).base_heap_base.platform.arrow();
                        *t.p() = ((**(object as *const *const PlatformVtable)).get_foreground_task_runner)(object);
                        t.live()
                    })
                    .to_bool())
            },
            v8_fatal,
            c"options.sweeping_support != HeapBase::SweepingType::kAtomic implies platform_->GetForegroundTaskRunner()"
        );
        ObjectAllocator::update_allocation_timeout(HeapBase::object_allocator(this as *mut HeapBase));
    }
}
