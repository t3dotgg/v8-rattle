// Copyright 2010 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/extensions/gc-extension.cc, src/extensions/gc-extension.h
// What libv8.so has in another form than src/extensions/gc_extension.rs, or alone.

use super::*;
use crate::include::v8_platform::TaskRunnerVtable;
use crate::src::base::logging::v8_fatal;

impl GCExtension {
    pub unsafe extern "C" fn gc_c(p0: *const FunctionCallbackInfo<Value>) { Self::gc(p0) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCExtensionVtable {
    pub destroy: unsafe extern "C" fn(*mut GCExtension),
    pub delete: unsafe extern "C" fn(*mut GCExtension),
    pub get_native_function_template: unsafe extern "C" fn(*mut GCExtension, *mut Isolate, usize) -> usize,
}

unsafe extern "C" fn gc_extension_vtable_destroy(p0: *mut GCExtension) { GCExtension::destroy(p0) }

unsafe extern "C" fn gc_extension_vtable_delete(p0: *mut GCExtension) {
    GCExtension::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn gc_extension_vtable_get_native_function_template(
    p0: *mut GCExtension,
    p1: *mut Isolate,
    p2: usize,
) -> usize {
    rt::same_bytes(GCExtension::get_native_function_template(p0, p1, rt::same_bytes(p2)))
}

pub static GC_EXTENSION_VTABLE: rt::Const<(rt::VTable<GCExtensionVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCExtensionVtable {
        destroy: gc_extension_vtable_destroy,
        delete: gc_extension_vtable_delete,
        get_native_function_template: gc_extension_vtable_get_native_function_template,
    },
},));

unsafe extern "C" fn async_gc_vtable_destroy(p0: *mut Task) {
    AsyncGC::destroy((p0 as *mut u8).sub(offset_of!(AsyncGC, base.base_task)) as *mut AsyncGC)
}

unsafe extern "C" fn async_gc_vtable_delete(p0: *mut Task) {
    AsyncGC::destroy((p0 as *mut u8).sub(offset_of!(AsyncGC, base.base_task)) as *mut AsyncGC);
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(AsyncGC, base.base_task)) as *mut rt::c_void);
}

unsafe extern "C" fn async_gc_vtable_run(p0: *mut Task) {
    CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
}

pub static ASYNC_GC_VTABLE: rt::Const<(rt::VTable<AsyncGCVtable>, rt::VTable<TaskVtable>)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AsyncGCVtable {
            destroy: AsyncGC::destroy,
            delete: |p0| unsafe {
                AsyncGC::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
            run_internal: AsyncGC::run_internal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(AsyncGC, base.base_task) as isize),
        type_info: std::ptr::null(),
        slots: TaskVtable {
            destroy: async_gc_vtable_destroy,
            delete: async_gc_vtable_delete,
            run: async_gc_vtable_run,
        },
    },
));

impl GCExtension {
    pub unsafe fn get_native_function_template(
        this: *mut Self,
        isolate: *mut Isolate,
        str_: Local<String>,
    ) -> Local<FunctionTemplate> {
        FunctionTemplate::make(
            isolate,
            Some(Self::gc_c),
            Local::<Data>::from_local_value(Local::<Value>::new()),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Throw,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        )
    }

    pub unsafe fn gc(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        // Immediate bailout if no arguments are provided.
        if FunctionCallbackInfo::<Value>::length(info) == 0 {
            {
                rt::temp!(t, GCOptions);
                GCOptions::get_default(t.p());
                invoke_gc(isolate, t.live());
            }
            return;
        }
        rt::scoped!(GCOptions, options = GCOptions::new());
        if {
            rt::temp!(t, Maybe<GCOptions>);
            parse(t.p(), isolate, info);
            !Maybe::<GCOptions>::to_ptr_2(t.live(), &raw mut options)
        } {
            // Parsing ran into an exception. Just bail out without GC in this case.
            return;
        }
        match options.execution {
            ExecutionType::Sync => {
                invoke_gc(isolate, &mut rt::scoped(GCOptions::new_copy(&raw const options)).0);
            }
            ExecutionType::Async => {
                let _scope = rt::scoped(HandleScope::new(isolate));
                let resolver = MaybeLocal::<PromiseResolver>::to_local_checked(&mut PromiseResolver::make(
                    Isolate::get_current_context(isolate),
                ));
                ReturnValue::<Value>::set_local::<Promise>(
                    &mut FunctionCallbackInfo::<Value>::get_return_value(info),
                    PromiseResolver::get_promise(Local::<PromiseResolver>::arrow(&raw const resolver)),
                );
                rt::scoped!(
                    shared_ptr<TaskRunner>,
                    task_runner = Platform::get_foreground_task_runner(V8::get_current_platform(), isolate)
                );
                let object = task_runner.arrow() as *const TaskRunner;
                rt::check!(
                    ((**(object as *const *const TaskRunnerVtable)).non_nestable_tasks_enabled)(object),
                    v8_fatal,
                    c"task_runner->NonNestableTasksEnabled()"
                );
                TaskRunner::post_non_nestable_task(
                    task_runner.arrow(),
                    unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_async_gc(
                        &mut rt::scoped(make_unique_async_gc(isolate, resolver, &raw mut options)).0,
                    ),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_640_VALUE.p() }),
                );
            }
        }
    }
}
