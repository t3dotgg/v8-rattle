// Copyright 2010 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/extensions/gc-extension.cc, src/extensions/gc-extension.h

use std::ptr;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_callbacks::GC_CALLBACK_FLAG_FORCED;
use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_extension::Extension;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::{Maybe, New, NewWithZone, just_5, just_copy_3, nothing_2};
use crate::include::v8_microtask_queue::{MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_object::{Object, SideEffectType};
use crate::include::v8_persistent_handle::Persistent;
use crate::include::v8_platform::{Task, TaskRunner, TaskVtable};
use crate::include::v8_primitive::{ExternalOneByteStringResource, NewStringType, String, WriteFlags, undefined};
use crate::include::v8_promise::PromiseResolver;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate};
use crate::include::v8_value::Value;
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, allocator, default_delete, shared_ptr, unique_ptr};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_694_VALUE, source_location};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::src::base::flags::GCFlags;
use crate::src::base::logging::check;
use crate::src::base::strings::snprintf;
use crate::src::base::strong_alias::{PerformHeapLimitCheck, PerformIneffectiveMarkCompactCheck};
use crate::src::common::globals::{AllocationSpace, GarbageCollectionReason};
use crate::src::copies::lib::memory::make_unique_with_args_async_gc;
use crate::src::execution::isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::heap::{EmbedderStackStateOrigin, EmbedderStackStateScope, GCFlag};
use crate::src::init::v8::V8;
use crate::src::profiler::heap_profiler::HeapProfiler;
use crate::src::tasks::cancelable_task::{CancelableStatus, CancelableTask};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::api::api::validate_callback_info_value};

/// Provides garbage collection on invoking |fun_name|(options), where
/// - options is a dictionary like object. See supported properties below.
/// - no parameter defaults to options:
///   {type: 'major', execution: 'sync'}.
/// - truthy parameter that is not setting any options:
///   {type: 'minor', execution: 'sync'}.
///
/// Exceptions that occur during parsing the options bag are preserved and result
/// in skipping the GC call.
///
/// Supported options:
/// - type:
///     - 'major': Full GC.
///     - 'minor': Young generation GC.
///     - 'major-snapshot': Full GC with taking a heap snapshot at the same time.
/// - execution: 'sync' or 'async' for synchronous and asynchronous
///   execution, respectively.
/// - flavor:
///     - 'regular': A regular GC.
///     - 'last-resort': A last resort GC.
/// - filename: Filename for the snapshot in case the type was
///   'major-snapshot'.
///
/// Returns a Promise that resolves when GC is done when asynchronous execution
/// is requested, and undefined otherwise.
///
/// Frequent use cases (assuming --expose-gc):
/// 1. Just perform a GC to check whether things improve: `gc()`
/// 2. Test that certain objects indeed are reclaimed:
///   `await gc({type:'major', execution:'async'})`
/// 3. Same as 2. but with checking why things did go wrong in a snapshot:
///   `await gc({type:'major-snapshot', execution:'async'})`
/// 4. Synchronous last resort GC:
///   `gc({type:'major',execution:'sync',flavor:'last-resort'})`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCExtension {
    pub vptr: Ptr<rt::Table>,
    pub name: Ptr<i8>,
    pub source: Ptr<ExternalOneByteStringResource>,
    pub dep_count: i32,
    pub deps: Ptr<Ptr<i8>>,
    pub auto_enable: bool,
    pub buffer: [i8; 50],
}

impl GCExtension {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<GCExtensionVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Extension::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, fun_name: Ptr<i8>) {
        self.m().vptr = Ptr::new(rt::table!(GC_EXTENSION_VTABLE));
        Extension::construct(
            self,
            c"v8/gc".p(),
            Self::build_source(self.buffer.p().cast(), rt::len(self.buffer.p()), fun_name),
            0,
            Ptr::null(),
            -1,
        );
        self.m().vptr = Ptr::new(rt::table!(GC_EXTENSION_VTABLE));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn gc_plain(p0: *const FunctionCallbackInfo<Value>) { Self::gc(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn build_source(buf: Ptr<i8>, size: usize, fun_name: Ptr<i8>) -> Ptr<i8> {
        snprintf(span::with_first(buf, size), c"native function %s();".p(), rt::va!(fun_name));
        buf
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCExtensionVtable {
    pub destroy: unsafe fn(*mut GCExtension),
    pub delete: unsafe fn(*mut GCExtension),
    pub get_native_function_template: unsafe fn(*mut GCExtension, *mut Isolate, usize) -> Local<FunctionTemplate>,
}

#[cfg(not(feature = "libv8.so"))]
pub static GC_EXTENSION_VTABLE: rt::Const<(rt::VTable<GCExtensionVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCExtensionVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_native_function_template: |p0, p1, p2| unsafe {
            (*p0).get_native_function_template(Ptr::new(p1), rt::same_bytes(p2))
        },
    },
},));

rt::derives!(GCExtension as Extension);

pub static DEFAULT_HEAP_SNAPSHOT_FILE_NAME: rt::Const<[i8; 18]> = rt::Const::new(rt::chars(b"heap.heapsnapshot"));

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GCType {
    Minor,
    Major,
    MajorWithSnapshot,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExecutionType {
    Async,
    Sync,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Flavor {
    Regular,
    LastResort,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCOptions {
    pub type_: GCType,
    pub execution: ExecutionType,
    pub flavor: Flavor,
    pub filename: string,
}

impl GCOptions {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            type_: other.type_,
            execution: other.execution,
            flavor: other.flavor,
            filename: string::new_copy(other.filename.p()),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            type_: other.type_,
            execution: other.execution,
            flavor: other.flavor,
            filename: string::new_move(other.filename.p()),
        }
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().type_ = other.type_;
        self.m().execution = other.execution;
        self.m().flavor = other.flavor;
        self.filename.assign_str_str_2(other.filename.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.filename.destroy(); }
}

rt::forward!(GCOptions as NewWithZone<Ptr<GCOptions>, false, (), (), (), false>: new(other: Ptr<GCOptions>) -> Self = Self::new_move);

impl GCOptions {
    #[inline]
    pub unsafe fn get_default(ret: Ptr<Self>) {
        let filename: Ptr<i8> = if !V8_FLAGS.heap_snapshot_path.to_value().is_null() {
            V8_FLAGS.heap_snapshot_path.to_value()
        } else {
            DEFAULT_HEAP_SNAPSHOT_FILE_NAME.p().cast()
        };
        *ret.m() = {
            Self::with_type(
                GCType::Major,
                ExecutionType::Sync,
                Flavor::Regular,
                Ptr::to(&mut rt::scoped(string::with_value(filename, rt::zeroed!(allocator<i8>))).0),
            )
        };
    }

    #[inline]
    pub unsafe fn get_default_for_truthy_without_options_bag(ret: Ptr<Self>) {
        let filename: Ptr<i8> = if !V8_FLAGS.heap_snapshot_path.to_value().is_null() {
            V8_FLAGS.heap_snapshot_path.to_value()
        } else {
            DEFAULT_HEAP_SNAPSHOT_FILE_NAME.p().cast()
        };
        *ret.m() = {
            Self::with_type(
                GCType::Minor,
                ExecutionType::Sync,
                Flavor::Regular,
                Ptr::to(&mut rt::scoped(string::with_value(filename, rt::zeroed!(allocator<i8>))).0),
            )
        };
    }

    /// Used with Nothing<GCOptions>.
    #[inline]
    pub unsafe fn new() -> Self {
        Self { type_: GCType::Minor, execution: ExecutionType::Async, flavor: Flavor::Regular, filename: string::new() }
    }

    #[inline]
    pub unsafe fn with_type(type_: GCType, execution: ExecutionType, flavor: Flavor, filename: Ptr<string>) -> Self {
        Self { type_, execution, flavor, filename: string::new_copy(filename) }
    }
}

impl rt::Destroy for GCOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut GCOptions) { GCOptions::destroy(&*this) }
}

rt::forward!(GCOptions as New: new() -> Self = Self::new);

pub unsafe fn read_property(
    isolate: Ptr<Isolate>,
    ctx: Local<Context>,
    object: Local<Object>,
    key: Ptr<i8>,
) -> MaybeLocal<String> {
    let k = Ptr::to(&mut String::new_from_utf8(isolate, key, NewStringType::Normal, -1)).to_local_checked();
    let maybe_property = object.get(ctx, Local::from_local(k));
    let mut property = Local::<Value>::new();
    if !maybe_property.to_local(property.p()) || !property.is_string() {
        return MaybeLocal::new();
    }
    MaybeLocal::from_local(property.as_string())
}

pub unsafe fn parse_type(
    isolate: Ptr<Isolate>,
    maybe_type: MaybeLocal<String>,
    options: Ptr<GCOptions>,
    found_options_object: Ptr<bool>,
) {
    if maybe_type.is_empty() {
        return;
    }
    let type_ = maybe_type.to_local_checked();
    if type_.strict_equals(Local::from_local(
        Ptr::to(&mut String::new_from_utf8(isolate, c"minor".p(), NewStringType::Normal, -1)).to_local_checked(),
    )) {
        *found_options_object.m() = true;
        options.m().type_ = GCType::Minor;
    } else if type_.strict_equals(Local::from_local(
        Ptr::to(&mut String::new_from_utf8(isolate, c"major".p(), NewStringType::Normal, -1)).to_local_checked(),
    )) {
        *found_options_object.m() = true;
        options.m().type_ = GCType::Major;
    } else if type_.strict_equals(Local::from_local(
        Ptr::to(&mut String::new_from_utf8(isolate, c"major-snapshot".p(), NewStringType::Normal, -1))
            .to_local_checked(),
    )) {
        *found_options_object.m() = true;
        options.m().type_ = GCType::MajorWithSnapshot;
    }
}

pub unsafe fn parse_execution(
    isolate: Ptr<Isolate>,
    maybe_execution: MaybeLocal<String>,
    options: Ptr<GCOptions>,
    found_options_object: Ptr<bool>,
) {
    if maybe_execution.is_empty() {
        return;
    }
    let type_ = maybe_execution.to_local_checked();
    if type_.strict_equals(Local::from_local(
        Ptr::to(&mut String::new_from_utf8(isolate, c"async".p(), NewStringType::Normal, -1)).to_local_checked(),
    )) {
        *found_options_object.m() = true;
        options.m().execution = ExecutionType::Async;
    } else if type_.strict_equals(Local::from_local(
        Ptr::to(&mut String::new_from_utf8(isolate, c"sync".p(), NewStringType::Normal, -1)).to_local_checked(),
    )) {
        *found_options_object.m() = true;
        options.m().execution = ExecutionType::Sync;
    }
}

pub unsafe fn parse_flavor(
    isolate: Ptr<Isolate>,
    maybe_execution: MaybeLocal<String>,
    options: Ptr<GCOptions>,
    found_options_object: Ptr<bool>,
) {
    if maybe_execution.is_empty() {
        return;
    }
    let type_ = maybe_execution.to_local_checked();
    if type_.strict_equals(Local::from_local(
        Ptr::to(&mut String::new_from_utf8(isolate, c"regular".p(), NewStringType::Normal, -1)).to_local_checked(),
    )) {
        *found_options_object.m() = true;
        options.m().flavor = Flavor::Regular;
    } else if type_.strict_equals(Local::from_local(
        Ptr::to(&mut String::new_from_utf8(isolate, c"last-resort".p(), NewStringType::Normal, -1)).to_local_checked(),
    )) {
        *found_options_object.m() = true;
        options.m().flavor = Flavor::LastResort;
    }
}

pub unsafe fn parse(ret: Ptr<Maybe<GCOptions>>, isolate: Ptr<Isolate>, info: Ptr<FunctionCallbackInfo<Value>>) {
    rt::dcheck!(validate_callback_info_value(info));
    rt::dcheck!(0 < info.length());
    // Default values.
    rt::object!(mut options = GCOptions::get_default());
    // This will only ever transition to true if one property is found. It will
    // never toggle.
    let mut found_options_object = false;
    if info.index(0).is_object() {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let ctx = isolate.get_current_context();
        let param = Local::<Object>::cast(info.index(0));
        rt::object!(catch_block = TryCatch::construct(isolate));
        parse_type(isolate, read_property(isolate, ctx, param, c"type".p()), options.p(), found_options_object.p());
        if catch_block.has_caught() {
            catch_block.re_throw();
            nothing_2(ret);
            return;
        }
        parse_execution(
            isolate,
            read_property(isolate, ctx, param, c"execution".p()),
            options.p(),
            found_options_object.p(),
        );
        if catch_block.has_caught() {
            catch_block.re_throw();
            nothing_2(ret);
            return;
        }
        parse_flavor(isolate, read_property(isolate, ctx, param, c"flavor".p()), options.p(), found_options_object.p());
        if catch_block.has_caught() {
            catch_block.re_throw();
            nothing_2(ret);
            return;
        }
        if matches!(options.type_, GCType::MajorWithSnapshot) {
            let maybe_filename = read_property(isolate, ctx, param, c"filename".p());
            if catch_block.has_caught() {
                catch_block.re_throw();
                nothing_2(ret);
                return;
            }
            let mut filename = Local::<String>::new();
            if maybe_filename.to_local(filename.p()) {
                let buffer_size = filename.utf8_length(isolate).wrapping_add(1);
                rt::scoped!(
                    UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
                    buffer = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::with_ptr(
                        rt::operator_new_array(rt::array_size::<i8>(buffer_size, 0)).cast()
                    )
                );
                filename.write_utf8(isolate, buffer.get(), buffer_size, WriteFlags::NULL_TERMINATE as i32, Ptr::null());
                options.filename.assign_move(Ptr::to(
                    &mut rt::scoped(string::with_value(buffer.get(), rt::zeroed!(allocator<i8>))).0,
                ));
                // Not setting found_options_object as the option only makes sense with
                // properly set type anyways.
                check!(found_options_object, c"found_options_object");
            }
        }
    }
    // If the parameter is not an object or if it does not define any relevant
    // options, default to legacy behavior.
    if !found_options_object {
        {
            rt::object!(t = GCOptions::get_default_for_truthy_without_options_bag());
            just_5(ret, t);
        }
        return;
    }
    just_copy_3(ret, options.p());
}

pub unsafe fn invoke_gc(isolate: Ptr<Isolate>, gc_options: Ptr<GCOptions>) {
    let heap = isolate.cast::<isolate::Isolate>().heap_mut();
    rt::object!(
        stack_scope = EmbedderStackStateScope::construct(
            heap,
            if matches!(gc_options.execution, ExecutionType::Async) {
                EmbedderStackStateOrigin::ImplicitThroughTask
            } else {
                EmbedderStackStateOrigin::ExplicitInvocation
            },
            if matches!(gc_options.execution, ExecutionType::Async) {
                EmbedderStackState::NoHeapPointers
            } else {
                EmbedderStackState::MayContainHeapPointers
            }
        )
    );
    match gc_options.type_ {
        GCType::Minor => {
            heap.collect_garbage(
                AllocationSpace::NEW_SPACE,
                GarbageCollectionReason::Testing,
                GC_CALLBACK_FLAG_FORCED,
                PerformHeapLimitCheck::new(true),
                PerformIneffectiveMarkCompactCheck::new(true),
            );
        }
        GCType::Major => match gc_options.flavor {
            Flavor::Regular => {
                heap.precise_collect_all_garbage(
                    GCFlags::from_flag_gc_flag(GCFlag::NoFlags),
                    GarbageCollectionReason::Testing,
                    GC_CALLBACK_FLAG_FORCED,
                );
            }
            Flavor::LastResort => {
                heap.collect_all_available_garbage(GarbageCollectionReason::Testing);
            }
        },
        GCType::MajorWithSnapshot => {
            heap.precise_collect_all_garbage(
                GCFlags::from_flag_gc_flag(GCFlag::NoFlags),
                GarbageCollectionReason::Testing,
                GC_CALLBACK_FLAG_FORCED,
            );
            let heap_profiler = heap.heap_profiler();
            heap_profiler.take_snapshot_to_file(
                HeapProfiler::get_default_heap_snapshot_options_for_testing_usage(),
                Ptr::to(&mut rt::scoped(string::new_copy(gc_options.filename.p())).0),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGC {
    pub base: CancelableTask,
    pub isolate: Ptr<Isolate>,
    /// We use Persistent and not Global here because d8 can terminate the main
    /// thread prematurely (with `d8.terminate()`) while an AsyncGC task is still
    /// scheduled. In such a case we must not destroy the Persistent below.
    pub ctx: Persistent<Context>,
    pub resolver: Persistent<PromiseResolver>,
    pub options: GCOptions,
}

rt::derives!(AsyncGC, base: CancelableTask);

impl AsyncGC {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, resolver: Local<PromiseResolver>, options: Ptr<GCOptions>) {
        CancelableTask::construct(self, isolate.cast());
        self.m().vptr = Ptr::new(rt::table!(ASYNC_GC_VTABLE));
        self.m().base_task.vptr = Ptr::new(rt::table!(ASYNC_GC_VTABLE, 1));
        self.m().isolate = isolate;
        self.m().ctx = Persistent::with_isolate(isolate, isolate.get_current_context());
        self.m().resolver = Persistent::with_isolate(isolate, resolver);
        self.m().options = GCOptions::new_copy(options);
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<AsyncGCVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        // Check if the task was running and not cancelled.
        let mut previous = CancelableStatus::Waiting;
        if self.try_run(previous.p()) || matches!(previous, CancelableStatus::Running) {
            self.ctx.reset();
            self.resolver.reset();
        } else {
            rt::dcheck!(matches!(previous, CancelableStatus::Canceled));
            // The task is never cancelled manually but only on Isolate tear down
            // which destroyes the handles unconditionally. As such, this doesn't
            // create leaks.
        }
        self.options.destroy();
        self.resolver.destroy();
        self.ctx.destroy();
        CancelableTask::destroy(self);
    }

    #[inline]
    pub unsafe fn run_internal(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        invoke_gc(self.isolate, Ptr::to(&mut rt::scoped(GCOptions::new_copy(self.options.p())).0));
        let resolver = Local::make_persistent_base(self.isolate, self.resolver.base.p());
        let ctx = Local::make_persistent_base(self.isolate, self.ctx.base.p());
        rt::object!(microtasks_scope = MicrotasksScope::construct(ctx, MicrotasksScopeType::DoNotRunMicrotasks));
        resolver.resolve(ctx, Local::from_local_primitive(undefined(self.isolate))).to_checked();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGCVtable {
    pub destroy: unsafe fn(*mut AsyncGC),
    pub delete: unsafe fn(*mut AsyncGC),
    pub run: unsafe fn(*mut AsyncGC),
    pub run_internal: unsafe fn(*mut AsyncGC),
}

#[cfg(not(feature = "libv8.so"))]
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
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(AsyncGC, base.base_task)).cast::<AsyncGC>().destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(AsyncGC, base.base_task)).cast::<AsyncGC>().destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8).sub(offset_of!(AsyncGC, base.base_task)).cast::<rt::c_void>(),
                );
            },
            run: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
            },
        },
    },
));

#[cfg(not(feature = "libv8.so"))]
impl GCExtension {
    pub unsafe fn get_native_function_template(
        &self,
        isolate: Ptr<Isolate>,
        str_: Local<String>,
    ) -> Local<FunctionTemplate> {
        FunctionTemplate::make(
            isolate,
            Some(Self::gc_plain),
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
        rt::dcheck!(validate_callback_info_value(info));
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
                check!(task_runner.dyn_non_nestable_tasks_enabled(), c"task_runner->NonNestableTasksEnabled()");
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

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/extensions/gc_extension.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
