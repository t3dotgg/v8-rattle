// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/finalization-registry-cleanup-task.cc, src/heap/finalization-registry-cleanup-task.h

use crate::include::v8_context::Context_Scope;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_microtask::microtasks_policy;
use crate::include::v8_microtask_queue::MicrotasksScope;
use crate::include::v8_platform::Task_vtable;
use crate::lib::__functional::function::__Cr_function_fn_667c0;
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_MicrotasksScope_0};
use crate::src::api::api::{InvokeFinalizationRegistryCleanupFromTask, Utils};
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::heap::heap::Heap;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::js_weak_refs::JSFinalizationRegistry;
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::tasks::cancelable_task::CancelableTask;
use rt::offset_of;

impl FinalizationRegistryCleanupTask {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        CancelableTask::ctor(this as *mut CancelableTask, Heap::isolate(heap));
        (*this).base.base_Cancelable.vptr =
            &raw const FinalizationRegistryCleanupTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_Task.vptr = &raw const FinalizationRegistryCleanupTask_VTABLE.0.1.slots as *const rt::Table;
        (*this).heap_ = heap;
    }

    pub unsafe fn SlowAssertNoActiveJavaScript(this: *mut Self) {}

    pub unsafe fn RunInternal(this: *mut Self) {
        let isolate = Heap::isolate((*this).heap_);
        Self::SlowAssertNoActiveJavaScript(this);
        // First clear that the task is posted in case of early returns below.
        Heap::set_is_finalization_registry_cleanup_task_posted((*this).heap_, false);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut finalization_registry = DirectHandle::<JSFinalizationRegistry>::new();
        // There could be no dirty FinalizationRegistries. When a context is disposed
        // by the embedder, its FinalizationRegistries are removed from the dirty
        // list.
        if !Heap::DequeueDirtyJSFinalizationRegistry((*this).heap_)
            .internal_ToHandle_T_const_282_87837(&raw mut finalization_registry)
        {
            return;
        }
        JSFinalizationRegistry::set_scheduled_for_cleanup(
            finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            false,
        );
        // Since FinalizationRegistry cleanup callbacks are scheduled by V8, enter the
        // FinalizationRegistry's context.
        let native_context = DirectHandle::<NativeContext>::internal_new_T_Isolate_ptr_439a9(
            JSFinalizationRegistry::native_context(
                finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            isolate,
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, Utils::ToLocal_DirectHandle_NativeContext(native_context));
        let _context_scope = rt::guard(context_scope);
        let mut v8_isolate = isolate as *mut Isolate;
        rt::local!(catcher, TryCatch);
        TryCatch::ctor(catcher, v8_isolate);
        let _catcher = rt::guard(catcher);
        TryCatch::SetVerbose(catcher, true);
        let mut microtasks_scope =
            __Cr_optional_695cf::<MicrotasksScope, __optional_move_base_MicrotasksScope_0>::__Cr_new_5e35f();
        let _microtasks_scope = rt::guard(&raw mut microtasks_scope);
        let mut microtask_queue = NativeContext::microtask_queue(
            JSFinalizationRegistry::native_context(
                finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            )
            .op_arrow(),
        );
        if microtask_queue.is_null() {
            microtask_queue = crate::src::execution::isolate::Isolate::default_microtask_queue(isolate);
        }
        if !microtask_queue.is_null()
            && MicrotaskQueue::microtasks_policy(microtask_queue) == microtasks_policy::kScoped
        {
            // InvokeFinalizationRegistryCleanupFromTask will call into V8 API methods,
            // so we need a valid microtasks scope on the stack to avoid running into
            // the CallDepthScope check.
            __Cr_optional_695cf::<MicrotasksScope, __optional_move_base_MicrotasksScope_0>::emplace_Isolate_ptr_ref_MicrotaskQueue_ptr_ref_Type_ref(&raw mut microtasks_scope, &raw mut v8_isolate, &raw mut microtask_queue, &mut MicrotasksScope::kDoNotRunMicrotasks);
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
        InvokeFinalizationRegistryCleanupFromTask(native_context, finalization_registry);
        if JSFinalizationRegistry::NeedsCleanup(
            finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ) && !JSFinalizationRegistry::scheduled_for_cleanup(
            finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ) {
            let nop = FinalizationRegistryCleanupTask_RunInternal_Lambda { _empty: 0 };
            {
                rt::temp!(t_1, __Cr_function_fn_667c0);
                Heap::EnqueueDirtyJSFinalizationRegistry(
                    (*this).heap_,
                    finalization_registry.internal_op_deref_const_6bcd5(),
                    {
                        __Cr_function_fn_667c0::__Cr_ctor_Lambda_void_Lambda_647_98c15(t_1.p(), nop);
                        t_1.live()
                    },
                    UPDATE_WRITE_BARRIER,
                );
            }
        }
        // Repost if there are remaining dirty FinalizationRegistries.
        Heap::PostFinalizationRegistryCleanupTaskIfNeeded((*this).heap_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizationRegistryCleanupTask_RunInternal_Lambda {
    pub _empty: u8,
}

/// The GC schedules a cleanup task when the dirty FinalizationRegistry list is
/// non-empty. The task processes a single FinalizationRegistry and posts another
/// cleanup task if there are remaining dirty FinalizationRegistries on the list.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizationRegistryCleanupTask {
    pub base: CancelableTask,
    pub heap_: *mut Heap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizationRegistryCleanupTask_vtable {
    pub destroy: unsafe fn(*mut FinalizationRegistryCleanupTask),
    pub delete: unsafe fn(*mut FinalizationRegistryCleanupTask),
    pub Run: unsafe fn(*mut FinalizationRegistryCleanupTask),
    pub RunInternal: unsafe fn(*mut FinalizationRegistryCleanupTask),
}

pub static FinalizationRegistryCleanupTask_VTABLE: rt::Const<(
    rt::VTable<FinalizationRegistryCleanupTask_vtable>,
    rt::VTable<Task_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FinalizationRegistryCleanupTask_vtable {
            destroy: FinalizationRegistryCleanupTask::dtor,
            delete: |p0| unsafe {
                FinalizationRegistryCleanupTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0| unsafe { CancelableTask::Run(p0 as *mut CancelableTask) },
            RunInternal: FinalizationRegistryCleanupTask::RunInternal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(FinalizationRegistryCleanupTask, base.base_Task) as isize),
        type_info: std::ptr::null(),
        slots: Task_vtable {
            destroy: |p0| unsafe {
                FinalizationRegistryCleanupTask::dtor(
                    (p0 as *mut u8).sub(offset_of!(FinalizationRegistryCleanupTask, base.base_Task))
                        as *mut FinalizationRegistryCleanupTask,
                )
            },
            delete: |p0| unsafe {
                FinalizationRegistryCleanupTask::dtor(
                    (p0 as *mut u8).sub(offset_of!(FinalizationRegistryCleanupTask, base.base_Task))
                        as *mut FinalizationRegistryCleanupTask,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(FinalizationRegistryCleanupTask, base.base_Task)) as *mut rt::c_void
                );
            },
            Run: |p0| unsafe {
                CancelableTask::Run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_Task)) as *mut CancelableTask)
            },
        },
    },
));

impl FinalizationRegistryCleanupTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CancelableTask::dtor(this as *mut CancelableTask); }
}
