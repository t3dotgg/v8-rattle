// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/finalization-registry-cleanup-task.cc, src/heap/finalization-registry-cleanup-task.h

use std::ptr;
use crate::include::v8_context::ContextScope;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_microtask::MicrotasksPolicy;
use crate::include::v8_microtask_queue::MicrotasksScopeType;
use crate::include::v8_platform::TaskVtable;
use crate::lib::functional::function_7;
use crate::lib::optional::OptionalMicrotasksScope;
use crate::src::api::api::{Utils, invoke_finalization_registry_cleanup_from_task};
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
use rt::{Place as _, Ptr, Text as _};

/// The GC schedules a cleanup task when the dirty FinalizationRegistry list is
/// non-empty. The task processes a single FinalizationRegistry and posts another
/// cleanup task if there are remaining dirty FinalizationRegistries on the list.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizationRegistryCleanupTask {
    pub base: CancelableTask,
    pub heap: Ptr<Heap>,
}

rt::derives!(FinalizationRegistryCleanupTask, base: CancelableTask);

impl FinalizationRegistryCleanupTask {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<FinalizationRegistryCleanupTaskVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { CancelableTask::destroy(self); }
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
        type_info: ptr::null(),
        slots: FinalizationRegistryCleanupTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { Ptr::new(p0 as *mut CancelableTask).run() },
            run_internal: |p0| unsafe { (*p0).run_internal() },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(FinalizationRegistryCleanupTask, base.base_task) as isize),
        type_info: ptr::null(),
        slots: TaskVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(FinalizationRegistryCleanupTask, base.base_task))
                    .cast::<FinalizationRegistryCleanupTask>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(FinalizationRegistryCleanupTask, base.base_task))
                    .cast::<FinalizationRegistryCleanupTask>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(FinalizationRegistryCleanupTask, base.base_task))
                        .cast::<rt::c_void>(),
                );
            },
            run: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
            },
        },
    },
));

impl FinalizationRegistryCleanupTask {
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        CancelableTask::construct(self, heap.isolate());
        self.m().vptr = Ptr::new(rt::table!(FINALIZATION_REGISTRY_CLEANUP_TASK_VTABLE));
        self.m().base_task.vptr = Ptr::new(rt::table!(FINALIZATION_REGISTRY_CLEANUP_TASK_VTABLE, 1));
        self.m().heap = heap;
    }

    pub unsafe fn slow_assert_no_active_java_script(&self) {}

    pub unsafe fn run_internal(&self) {
        let isolate = self.heap.isolate();
        self.slow_assert_no_active_java_script();
        // First clear that the task is posted in case of early returns below.
        self.heap.set_is_finalization_registry_cleanup_task_posted(false);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut finalization_registry = <DirectHandle<JSFinalizationRegistry>>::new();
        // There could be no dirty FinalizationRegistries. When a context is disposed
        // by the embedder, its FinalizationRegistries are removed from the dirty
        // list.
        if !self.heap.dequeue_dirty_js_finalization_registry().to_handle(finalization_registry.p()) {
            return;
        }
        finalization_registry.set_scheduled_for_cleanup(false);
        // Since FinalizationRegistry cleanup callbacks are scheduled by V8, enter the
        // FinalizationRegistry's context.
        let native_context =
            <DirectHandle<NativeContext>>::with_object(finalization_registry.native_context(), isolate);
        rt::object!(context_scope = ContextScope::construct(Utils::to_local_native_context(native_context)));
        let mut v8_isolate = isolate.cast::<Isolate>();
        rt::object!(catcher = TryCatch::construct(v8_isolate));
        catcher.set_verbose(true);
        rt::scoped!(OptionalMicrotasksScope, microtasks_scope = OptionalMicrotasksScope::new());
        let mut microtask_queue = finalization_registry.native_context().microtask_queue();
        if microtask_queue.is_null() {
            microtask_queue = isolate.default_microtask_queue();
        }
        if !microtask_queue.is_null() && matches!(microtask_queue.microtasks_policy(), MicrotasksPolicy::Scoped) {
            // invoke_finalization_registry_cleanup_from_task will call into V8 API methods,
            // so we need a valid microtasks scope on the stack to avoid running into
            // the CallDepthScope check.
            microtasks_scope.emplace_with_3_args::<Ptr<Ptr<MicrotaskQueue>>, MicrotasksScopeType, Isolate, Ptr<MicrotaskQueue>, MicrotasksScopeType, Ptr<Isolate>>(v8_isolate.p(), microtask_queue.p(), Ptr::to(&mut MicrotasksScopeType::DoNotRunMicrotasks));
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
        if finalization_registry.needs_cleanup() && !finalization_registry.scheduled_for_cleanup() {
            let nop = RunInternalClosure { _empty: 0 };
            rt::temp!(t, function_7<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>);
            self.heap.enqueue_dirty_js_finalization_registry(
                finalization_registry.deref(),
                {
                    t.p().construct(nop);
                    t.live()
                },
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        // Repost if there are remaining dirty FinalizationRegistries.
        self.heap.post_finalization_registry_cleanup_task_if_needed();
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
