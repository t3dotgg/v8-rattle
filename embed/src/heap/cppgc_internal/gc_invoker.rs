// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/gc-invoker.cc, src/heap/cppgc-internal/gc-invoker.h
// What libv8.so has in another form than src/heap/cppgc_internal/gc_invoker.rs, or alone.

use super::*;
use crate::include::cppgc::platform::PlatformVtable;
use crate::include::v8_platform::TaskRunnerVtable;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvokerImplGCTaskVtable {
    pub destroy: unsafe extern "C" fn(*mut GCInvokerImplGCTask),
    pub delete: unsafe extern "C" fn(*mut GCInvokerImplGCTask),
    pub run: unsafe extern "C" fn(*mut GCInvokerImplGCTask),
}

unsafe extern "C" fn gc_invoker_impl_gc_task_vtable_destroy(p0: *mut GCInvokerImplGCTask) { (*p0).destroy() }

unsafe extern "C" fn gc_invoker_impl_gc_task_vtable_delete(p0: *mut GCInvokerImplGCTask) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn gc_invoker_impl_gc_task_vtable_run(p0: *mut GCInvokerImplGCTask) { (*p0).run() }

pub static GC_INVOKER_IMPL_GC_TASK_VTABLE: rt::Const<(rt::VTable<GCInvokerImplGCTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: GCInvokerImplGCTaskVtable {
            destroy: gc_invoker_impl_gc_task_vtable_destroy,
            delete: gc_invoker_impl_gc_task_vtable_delete,
            run: gc_invoker_impl_gc_task_vtable_run,
        },
    },));

impl GCInvokerImpl {
    pub unsafe fn collect_garbage(&self, mut config: GCConfig) {
        if matches!(config.stack_state, EmbedderStackState::NoHeapPointers)
            || matches!(self.stack_support, StackSupport::SupportsConservativeStackScan)
        {
            self.collector.collect_garbage(config);
        } else if {
            rt::scoped!(
                shared_ptr<TaskRunner>,
                t = rt::same_bytes(((*self.platform.cast::<Ptr<PlatformVtable>>()).get_foreground_task_runner)(
                    self.platform.raw()
                ))
            );
            t.to_bool() && {
                rt::scoped!(
                    shared_ptr<TaskRunner>,
                    t_2 = rt::same_bytes(((*self.platform.cast::<Ptr<PlatformVtable>>()).get_foreground_task_runner)(
                        self.platform.raw()
                    ))
                );
                let object = t_2.arrow();
                ((*object.cast::<Ptr<TaskRunnerVtable>>()).non_nestable_tasks_enabled)(object.raw())
            }
        } {
            if !self.gc_task_handle.to_bool() {
                // Force a precise GC since it will run in a non-nestable task.
                config.stack_state = EmbedderStackState::NoHeapPointers;
                self.gc_task_handle.assign_move(Ptr::to(
                    &mut rt::scoped(GCInvokerImplGCTask::post(
                        self.collector,
                        rt::scoped(rt::same_bytes::<_, shared_ptr<TaskRunner>>(((*self
                            .platform
                            .cast::<Ptr<PlatformVtable>>())
                        .get_foreground_task_runner)(
                            self.platform.raw()
                        )))
                        .0
                        .get(),
                        config,
                    ))
                    .0,
                ));
            }
        }
    }

    pub unsafe fn start_incremental_garbage_collection(&self, config: GCConfig) {
        if !matches!(self.stack_support, StackSupport::SupportsConservativeStackScan) && {
            rt::scoped!(
                shared_ptr<TaskRunner>,
                t = rt::same_bytes(((*self.platform.cast::<Ptr<PlatformVtable>>()).get_foreground_task_runner)(
                    self.platform.raw()
                ))
            );
            !t.to_bool() || {
                rt::scoped!(
                    shared_ptr<TaskRunner>,
                    t_2 = rt::same_bytes(((*self.platform.cast::<Ptr<PlatformVtable>>()).get_foreground_task_runner)(
                        self.platform.raw()
                    ))
                );
                let object = t_2.arrow();
                !((*object.cast::<Ptr<TaskRunnerVtable>>()).non_nestable_tasks_enabled)(object.raw())
            }
        } {
            // In this configuration the GC finalization can only be triggered through
            // force_garbage_collection_slow. If incremental GC is started, there is no
            // way to know how long it will remain enabled (and the write barrier with
            // it). For that reason, we do not support running incremental GCs in this
            // configuration.
            return;
        }
        // No need to postpone starting incremental GC since the stack is not scanned
        // until GC finalization.
        self.collector.start_incremental_garbage_collection(config);
    }
}
