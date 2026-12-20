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

unsafe extern "C" fn gc_invoker_impl_gc_task_vtable_destroy(p0: *mut GCInvokerImplGCTask) {
    GCInvokerImplGCTask::destroy(p0)
}

unsafe extern "C" fn gc_invoker_impl_gc_task_vtable_delete(p0: *mut GCInvokerImplGCTask) {
    GCInvokerImplGCTask::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn gc_invoker_impl_gc_task_vtable_run(p0: *mut GCInvokerImplGCTask) { GCInvokerImplGCTask::run(p0) }

pub static GC_INVOKER_IMPL_GC_TASK_VTABLE: rt::Const<(rt::VTable<GCInvokerImplGCTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GCInvokerImplGCTaskVtable {
            destroy: gc_invoker_impl_gc_task_vtable_destroy,
            delete: gc_invoker_impl_gc_task_vtable_delete,
            run: gc_invoker_impl_gc_task_vtable_run,
        },
    },));

impl GCInvokerImpl {
    pub unsafe fn collect_garbage(this: *mut Self, mut config: GCConfig) {
        if matches!(config.stack_state, EmbedderStackState::NoHeapPointers)
            || matches!((*this).stack_support, StackSupport::SupportsConservativeStackScan)
        {
            GarbageCollector::collect_garbage((*this).collector, config);
        } else if {
            rt::temp!(t, shared_ptr<TaskRunner>);
            rt::temp!(t_2, shared_ptr<TaskRunner>);
            *t.p() =
                ((**((*this).platform as *const *const PlatformVtable)).get_foreground_task_runner)((*this).platform);
            (*t.live()).to_bool() && {
                *t_2.p() = ((**((*this).platform as *const *const PlatformVtable)).get_foreground_task_runner)(
                    (*this).platform,
                );
                let object = (*t_2.live()).arrow() as *const TaskRunner;
                ((**(object as *const *const TaskRunnerVtable)).non_nestable_tasks_enabled)(object)
            }
        } {
            if !(*this).gc_task_handle.to_bool() {
                // Force a precise GC since it will run in a non-nestable task.
                config.stack_state = EmbedderStackState::NoHeapPointers;
                SingleThreadedHandle::assign_move(
                    &raw mut (*this).gc_task_handle,
                    &mut rt::scoped(GCInvokerImplGCTask::post(
                        (*this).collector,
                        rt::scoped(
                            ((**((*this).platform as *const *const PlatformVtable)).get_foreground_task_runner)(
                                (*this).platform,
                            ),
                        )
                        .0
                        .get(),
                        config,
                    ))
                    .0,
                );
            }
        }
    }

    pub unsafe fn start_incremental_garbage_collection(this: *mut Self, config: GCConfig) {
        if {
            rt::temp!(t, shared_ptr<TaskRunner>);
            rt::temp!(t_2, shared_ptr<TaskRunner>);
            !matches!((*this).stack_support, StackSupport::SupportsConservativeStackScan)
                && (!(*{
                    *t.p() = ((**((*this).platform as *const *const PlatformVtable)).get_foreground_task_runner)(
                        (*this).platform,
                    );
                    t.live()
                })
                .to_bool()
                    || !{
                        *t_2.p() = ((**((*this).platform as *const *const PlatformVtable)).get_foreground_task_runner)(
                            (*this).platform,
                        );
                        let object = (*t_2.live()).arrow() as *const TaskRunner;
                        ((**(object as *const *const TaskRunnerVtable)).non_nestable_tasks_enabled)(object)
                    })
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
        GarbageCollector::start_incremental_garbage_collection((*this).collector, config);
    }
}
