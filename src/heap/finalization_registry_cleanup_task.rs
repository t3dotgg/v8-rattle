// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/finalization-registry-cleanup-task.cc, src/heap/finalization-registry-cleanup-task.h

use crate::include::v8_context::ContextScope;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_microtask::MicrotasksPolicy;
use crate::include::v8_microtask_queue::MicrotasksScopeType;
use crate::include::v8_platform::TaskVtable;
use crate::lib::functional::function_7;
use crate::lib::memory::Delete;
use crate::lib::optional::OptionalMicrotasksScope;
use crate::src::api::api::{Utils, invoke_finalization_registry_cleanup_from_task};
use crate::src::execution::isolate;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::heap::heap::Heap;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::js_weak_refs::JSFinalizationRegistry;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::tasks::cancelable_task::CancelableTask;
use rt::offset_of;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::concurrent_marking::Construct;

/// The GC schedules a cleanup task when the dirty FinalizationRegistry list is
/// non-empty. The task processes a single FinalizationRegistry and posts another
/// cleanup task if there are remaining dirty FinalizationRegistries on the list.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizationRegistryCleanupTask {
    pub base: CancelableTask,
    pub heap: *mut Heap,
}

impl FinalizationRegistryCleanupTask {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const FinalizationRegistryCleanupTaskVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CancelableTask::destroy(this as *mut CancelableTask); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizationRegistryCleanupTaskVtable {
    pub destroy: unsafe fn(*mut FinalizationRegistryCleanupTask),
    pub delete: unsafe fn(*mut FinalizationRegistryCleanupTask),
    pub run: unsafe fn(*mut FinalizationRegistryCleanupTask),
    pub run_internal: unsafe fn(*mut FinalizationRegistryCleanupTask),
}

#[cfg(not(feature = "libv8.so"))]
pub static FINALIZATION_REGISTRY_CLEANUP_TASK_VTABLE: rt::Const<(
    rt::VTable<FinalizationRegistryCleanupTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FinalizationRegistryCleanupTaskVtable {
            destroy: FinalizationRegistryCleanupTask::destroy,
            delete: |p0| unsafe {
                FinalizationRegistryCleanupTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
            run_internal: FinalizationRegistryCleanupTask::run_internal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(FinalizationRegistryCleanupTask, base.base_task) as isize),
        type_info: std::ptr::null(),
        slots: TaskVtable {
            destroy: |p0| unsafe {
                FinalizationRegistryCleanupTask::destroy(
                    (p0 as *mut u8).sub(offset_of!(FinalizationRegistryCleanupTask, base.base_task))
                        as *mut FinalizationRegistryCleanupTask,
                )
            },
            delete: |p0| unsafe {
                FinalizationRegistryCleanupTask::destroy(
                    (p0 as *mut u8).sub(offset_of!(FinalizationRegistryCleanupTask, base.base_task))
                        as *mut FinalizationRegistryCleanupTask,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(FinalizationRegistryCleanupTask, base.base_task)) as *mut rt::c_void
                );
            },
            run: |p0| unsafe {
                CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
            },
        },
    },
));

rt::forward!(FinalizationRegistryCleanupTask as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl FinalizationRegistryCleanupTask {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        CancelableTask::construct(this as *mut CancelableTask, Heap::isolate(heap));
        (*this).base.base_cancelable.vptr = rt::table!(FINALIZATION_REGISTRY_CLEANUP_TASK_VTABLE);
        (*this).base.base_task.vptr = rt::table!(FINALIZATION_REGISTRY_CLEANUP_TASK_VTABLE, 1);
        (*this).heap = heap;
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(FinalizationRegistryCleanupTask as Construct<Heap>: construct(this: *mut Self, heap: *mut Heap) = Self::construct);

impl FinalizationRegistryCleanupTask {
    pub unsafe fn slow_assert_no_active_java_script(this: *mut Self) {}

    pub unsafe fn run_internal(this: *mut Self) {
        let isolate = Heap::isolate((*this).heap);
        Self::slow_assert_no_active_java_script(this);
        // First clear that the task is posted in case of early returns below.
        Heap::set_is_finalization_registry_cleanup_task_posted((*this).heap, false);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut finalization_registry = DirectHandle::<JSFinalizationRegistry>::new();
        // There could be no dirty FinalizationRegistries. When a context is disposed
        // by the embedder, its FinalizationRegistries are removed from the dirty
        // list.
        if !Heap::dequeue_dirty_js_finalization_registry((*this).heap).to_handle(&raw mut finalization_registry) {
            return;
        }
        JSFinalizationRegistry::set_scheduled_for_cleanup(finalization_registry.arrow().arrow().arrow(), false);
        // Since FinalizationRegistry cleanup callbacks are scheduled by V8, enter the
        // FinalizationRegistry's context.
        let native_context = DirectHandle::<NativeContext>::with_object(
            JSFinalizationRegistry::native_context(finalization_registry.arrow().arrow().arrow()),
            isolate,
        );
        rt::object!(context_scope = ContextScope::construct(Utils::to_local_native_context(native_context)));
        let mut v8_isolate = isolate as *mut Isolate;
        rt::object!(catcher = TryCatch::construct(v8_isolate));
        TryCatch::set_verbose(catcher, true);
        rt::scoped!(OptionalMicrotasksScope, microtasks_scope = OptionalMicrotasksScope::new());
        let mut microtask_queue = NativeContext::microtask_queue(
            JSFinalizationRegistry::native_context(finalization_registry.arrow().arrow().arrow()).arrow(),
        );
        if microtask_queue.is_null() {
            microtask_queue = isolate::Isolate::default_microtask_queue(isolate);
        }
        if !microtask_queue.is_null()
            && matches!(MicrotaskQueue::microtasks_policy(microtask_queue), MicrotasksPolicy::Scoped)
        {
            // invoke_finalization_registry_cleanup_from_task will call into V8 API methods,
            // so we need a valid microtasks scope on the stack to avoid running into
            // the CallDepthScope check.
            OptionalMicrotasksScope::emplace_2::<
                Isolate,
                *mut MicrotaskQueue,
                MicrotasksScopeType,
                *mut Isolate,
                *mut *mut MicrotaskQueue,
                MicrotasksScopeType,
            >(
                &raw mut microtasks_scope,
                &raw mut v8_isolate,
                &raw mut microtask_queue,
                &mut MicrotasksScopeType::DoNotRunMicrotasks,
            );
        }
        // Exceptions are reported via the message handler. This is ensured by the
        // verbose TryCatch.
        //
        // Cleanup is interrupted if there is an exception. The HTML spec calls for a
        // microtask checkpoint after each cleanup task, so the task should return
        // after an exception so the host can perform a microtask checkpoint. In case
        // of exception, check if the FinalizationRegistry still needs cleanup
        // and should be requeued.
        //
        // TODO(syg): Implement better scheduling for finalizers.
        invoke_finalization_registry_cleanup_from_task(native_context, finalization_registry);
        if JSFinalizationRegistry::needs_cleanup(finalization_registry.arrow().arrow().arrow())
            && !JSFinalizationRegistry::scheduled_for_cleanup(finalization_registry.arrow().arrow().arrow())
        {
            let nop = RunInternalClosure { _empty: 0 };
            {
                rt::temp!(t, function_7<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>);
                Heap::enqueue_dirty_js_finalization_registry(
                    (*this).heap,
                    finalization_registry.deref(),
                    {
                        function_7::<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>::construct::<RunInternalClosure>(t.p(), nop);
                        t.live()
                    },
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
        }
        // Repost if there are remaining dirty FinalizationRegistries.
        Heap::post_finalization_registry_cleanup_task_if_needed((*this).heap);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunInternalClosure {
    pub _empty: u8,
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/finalization_registry_cleanup_task.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
