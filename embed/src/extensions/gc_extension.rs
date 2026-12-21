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
    pub unsafe extern "C" fn gc_c(p0: *const FunctionCallbackInfo<Value>) { Self::gc(Ptr::new(p0)) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCExtensionVtable {
    pub destroy: unsafe extern "C" fn(*mut GCExtension),
    pub delete: unsafe extern "C" fn(*mut GCExtension),
    pub get_native_function_template: unsafe extern "C" fn(*mut GCExtension, *mut Isolate, u64) -> u64,
}

unsafe extern "C" fn gc_extension_vtable_destroy(p0: *mut GCExtension) { (*p0).destroy() }

unsafe extern "C" fn gc_extension_vtable_delete(p0: *mut GCExtension) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn gc_extension_vtable_get_native_function_template(
    p0: *mut GCExtension,
    p1: *mut Isolate,
    p2: u64,
) -> u64 {
    rt::same_bytes((*p0).get_native_function_template(Ptr::new(p1), rt::same_bytes(p2)))
}

pub static GC_EXTENSION_VTABLE: rt::Const<(rt::VTable<GCExtensionVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCExtensionVtable {
        destroy: gc_extension_vtable_destroy,
        delete: gc_extension_vtable_delete,
        get_native_function_template: gc_extension_vtable_get_native_function_template,
    },
},));

unsafe extern "C" fn async_gc_vtable_destroy(p0: *mut Task) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(AsyncGC, base.base_task)).cast::<AsyncGC>().destroy()
}

unsafe extern "C" fn async_gc_vtable_delete(p0: *mut Task) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(AsyncGC, base.base_task)).cast::<AsyncGC>().destroy();
    rt::operator_delete(Ptr::new(p0 as *mut u8).sub(offset_of!(AsyncGC, base.base_task)).cast::<rt::c_void>());
}

unsafe extern "C" fn async_gc_vtable_run(p0: *mut Task) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
}

pub static ASYNC_GC_VTABLE: rt::Const<(rt::VTable<AsyncGCVtable>, rt::VTable<TaskVtable>)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AsyncGCVtable {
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
        offset_to_top: -(offset_of!(AsyncGC, base.base_task) as isize),
        type_info: ptr::null(),
        slots: TaskVtable {
            destroy: async_gc_vtable_destroy,
            delete: async_gc_vtable_delete,
            run: async_gc_vtable_run,
        },
    },
));

impl GCExtension {
    pub unsafe fn get_native_function_template(
        &self,
        isolate: Ptr<Isolate>,
        str_: Local<String>,
    ) -> Local<FunctionTemplate> {
        FunctionTemplate::make(
            isolate,
            Some(Self::gc_c),
            Local::<Data>::from_local_value(Local::new()),
            Local::new(),
            0,
            ConstructorBehavior::Throw,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        )
    }

    pub unsafe fn gc(info: Ptr<FunctionCallbackInfo<Value>>) {
        let isolate = info.get_isolate();
        // Immediate bailout if no arguments are provided.
        if info.length() == 0 {
            {
                rt::object!(t = GCOptions::get_default());
                invoke_gc(isolate, t);
            }
            return;
        }
        rt::scoped!(GCOptions, options = GCOptions::new());
        if {
            rt::object!(Maybe<GCOptions>, t = parse(isolate, info));
            !t.to_gc_options(options.p())
        } {
            // Parsing ran into an exception. Just bail out without GC in this case.
            return;
        }
        match options.execution {
            ExecutionType::Sync => {
                invoke_gc(isolate, Ptr::to(&mut rt::scoped(GCOptions::new_copy(options.p())).0));
            }
            ExecutionType::Async => {
                let _scope = rt::scoped(HandleScope::new(isolate));
                let resolver = Ptr::to(&mut PromiseResolver::make(isolate.get_current_context())).to_local_checked();
                Ptr::to(&mut info.get_return_value()).set_local(resolver.get_promise());
                rt::scoped!(
                    shared_ptr<TaskRunner>,
                    task_runner = V8::get_current_platform().get_foreground_task_runner(isolate)
                );
                let object = task_runner.arrow();
                rt::check!(
                    ((*object.cast::<Ptr<TaskRunnerVtable>>()).non_nestable_tasks_enabled)(object.raw()),
                    v8_fatal,
                    c"task_runner->NonNestableTasksEnabled()"
                );
                task_runner.post_non_nestable_task(
                    unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_async_gc(Ptr::to(
                        &mut rt::scoped(make_unique_with_args_async_gc(isolate, resolver, options.p())).0,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_694_VALUE.p() }),
                );
            }
        }
    }
}
