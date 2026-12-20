// Copyright 2010 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/extensions/gc-extension.cc, src/extensions/gc-extension.h

use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_callbacks::GC_CALLBACK_FLAG_FORCED;
use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_extension::Extension;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::{AssignMove, Destroy, Maybe, New, NewWithZone, just_5, just_copy_3, nothing_4};
use crate::include::v8_microtask_queue::{MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_object::{Object, SideEffectType};
use crate::include::v8_persistent_handle::{Persistent, PersistentBase};
use crate::include::v8_platform::{Platform, Task, TaskRunner, TaskVtable};
use crate::include::v8_primitive::{ExternalOneByteStringResource, NewStringType, String, WriteFlags, undefined};
use crate::include::v8_promise::{Promise, PromiseResolver};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, Signature};
use crate::include::v8_value::Value;
use crate::lib::memory::{
    ConstructWithFunName, Delete, UniquePtrArray_2, allocator, default_delete, shared_ptr, unique_ptr,
};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_640_VALUE, source_location};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::src::base::flags::GCFlags;
use crate::src::base::logging::check;
use crate::src::base::strings::sn_print_f;
use crate::src::base::strong_alias::{PerformHeapLimitCheck, PerformIneffectiveMarkCompactCheck};
use crate::src::common::globals::{AllocationSpace, GarbageCollectionReason};
use crate::src::copies::lib::memory::make_unique_async_gc;
use crate::src::execution::isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::heap::{EmbedderStackStateOrigin, EmbedderStackStateScope, GCFlag, Heap};
use crate::src::init::v8::V8;
use crate::src::profiler::heap_profiler::HeapProfiler;
use crate::src::tasks::cancelable_task::{Cancelable, CancelableStatus, CancelableTask};
use rt::offset_of;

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
    pub vptr: *const rt::Table,
    pub name: *const i8,
    pub source: *mut ExternalOneByteStringResource,
    pub dep_count: i32,
    pub deps: *mut *const i8,
    pub auto_enable: bool,
    pub buffer: [i8; 50],
}

impl GCExtension {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const GCExtensionVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Extension::destroy(this as *mut Extension); }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(GCExtension as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl GCExtension {
    #[inline]
    pub unsafe fn construct(this: *mut Self, fun_name: *const i8) {
        (*this).vptr = rt::table!(GC_EXTENSION_VTABLE);
        Extension::construct(
            this as *mut Extension,
            c"v8/gc".as_ptr(),
            Self::build_source(&raw mut (*this).buffer as *mut i8, rt::len(&raw const (*this).buffer), fun_name),
            0,
            std::ptr::null_mut::<*const i8>(),
            -1,
        );
        (*this).vptr = rt::table!(GC_EXTENSION_VTABLE);
    }

    #[inline]
    pub unsafe fn build_source(buf: *mut i8, size: usize, fun_name: *const i8) -> *const i8 {
        sn_print_f(<span<i8>>::with_first(buf, size), c"native function %s();".as_ptr(), rt::va!(fun_name));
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
    type_info: std::ptr::null(),
    slots: GCExtensionVtable {
        destroy: GCExtension::destroy,
        delete: |p0| unsafe {
            GCExtension::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_native_function_template: |p0, p1, p2| unsafe {
            GCExtension::get_native_function_template(p0, p1, rt::same_bytes(p2))
        },
    },
},));

rt::forward!(GCExtension as ConstructWithFunName: construct(this: *mut Self, fun_name: *const i8) = Self::construct);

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
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            type_: (*other).type_,
            execution: (*other).execution,
            flavor: (*other).flavor,
            filename: string::new_copy(&raw const (*other).filename),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            type_: (*other).type_,
            execution: (*other).execution,
            flavor: (*other).flavor,
            filename: string::new_move(&raw mut (*other).filename),
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        (*this).type_ = (*other).type_;
        (*this).execution = (*other).execution;
        (*this).flavor = (*other).flavor;
        string::assign_str_str_2(&raw mut (*this).filename, &raw const (*other).filename);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).filename); }
}

rt::forward!(GCOptions as NewWithZone<*const GCOptions, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
rt::forward!(GCOptions as NewWithZone<*mut GCOptions, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(GCOptions as AssignMove<*const GCOptions, (), (), ()>: assign_move(this: *mut Self, other: *const Self) -> *mut Self = Self::assign);
rt::forward!(GCOptions as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl GCOptions {
    #[inline]
    pub unsafe fn get_default(ret: *mut Self) {
        let filename: *const i8 = if !V8_FLAGS.heap_snapshot_path.to_str().is_null() {
            V8_FLAGS.heap_snapshot_path.to_str()
        } else {
            DEFAULT_HEAP_SNAPSHOT_FILE_NAME.p() as *const i8
        };
        *ret = {
            Self::with_type(
                GCType::Major,
                ExecutionType::Sync,
                Flavor::Regular,
                &mut rt::scoped(string::with_s(filename, rt::zeroed!(allocator<i8>))).0,
            )
        };
    }

    #[inline]
    pub unsafe fn get_default_for_truthy_without_options_bag(ret: *mut Self) {
        let filename: *const i8 = if !V8_FLAGS.heap_snapshot_path.to_str().is_null() {
            V8_FLAGS.heap_snapshot_path.to_str()
        } else {
            DEFAULT_HEAP_SNAPSHOT_FILE_NAME.p() as *const i8
        };
        *ret = {
            Self::with_type(
                GCType::Minor,
                ExecutionType::Sync,
                Flavor::Regular,
                &mut rt::scoped(string::with_s(filename, rt::zeroed!(allocator<i8>))).0,
            )
        };
    }

    /// Used with Nothing<GCOptions>.
    #[inline]
    pub unsafe fn new() -> Self {
        Self { type_: GCType::Minor, execution: ExecutionType::Async, flavor: Flavor::Regular, filename: string::new() }
    }

    #[inline]
    pub unsafe fn with_type(type_: GCType, execution: ExecutionType, flavor: Flavor, filename: *mut string) -> Self {
        Self { type_, execution, flavor, filename: string::new_copy(filename) }
    }
}

impl rt::Destroy for GCOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut GCOptions) { GCOptions::destroy(this) }
}

rt::forward!(GCOptions as New: new() -> Self = Self::new);

pub unsafe fn read_property(
    isolate: *mut Isolate,
    ctx: Local<Context>,
    object: Local<Object>,
    key: *const i8,
) -> MaybeLocal<String> {
    let k = MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(isolate, key, NewStringType::Normal, -1));
    let maybe_property = Object::get(Local::<Object>::arrow(&raw const object), ctx, Local::<Value>::from_local(k));
    let mut property = Local::<Value>::new();
    if !MaybeLocal::<Value>::to_local(&raw const maybe_property, &raw mut property)
        || !Value::is_string(Local::<Value>::arrow(&raw const property))
    {
        return MaybeLocal::new();
    }
    MaybeLocal::from_local(property.as_string())
}

pub unsafe fn parse_type(
    isolate: *mut Isolate,
    mut maybe_type: MaybeLocal<String>,
    options: *mut GCOptions,
    found_options_object: *mut bool,
) {
    if maybe_type.is_empty() {
        return;
    }
    let type_ = MaybeLocal::<String>::to_local_checked(&raw mut maybe_type);
    if Value::strict_equals(
        Local::<String>::arrow(&raw const type_) as *const Value,
        Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            isolate,
            c"minor".as_ptr(),
            NewStringType::Normal,
            -1,
        ))),
    ) {
        *found_options_object = true;
        (*options).type_ = GCType::Minor;
    } else if Value::strict_equals(
        Local::<String>::arrow(&raw const type_) as *const Value,
        Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            isolate,
            c"major".as_ptr(),
            NewStringType::Normal,
            -1,
        ))),
    ) {
        *found_options_object = true;
        (*options).type_ = GCType::Major;
    } else if Value::strict_equals(
        Local::<String>::arrow(&raw const type_) as *const Value,
        Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            isolate,
            c"major-snapshot".as_ptr(),
            NewStringType::Normal,
            -1,
        ))),
    ) {
        *found_options_object = true;
        (*options).type_ = GCType::MajorWithSnapshot;
    }
}

pub unsafe fn parse_execution(
    isolate: *mut Isolate,
    mut maybe_execution: MaybeLocal<String>,
    options: *mut GCOptions,
    found_options_object: *mut bool,
) {
    if maybe_execution.is_empty() {
        return;
    }
    let type_ = MaybeLocal::<String>::to_local_checked(&raw mut maybe_execution);
    if Value::strict_equals(
        Local::<String>::arrow(&raw const type_) as *const Value,
        Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            isolate,
            c"async".as_ptr(),
            NewStringType::Normal,
            -1,
        ))),
    ) {
        *found_options_object = true;
        (*options).execution = ExecutionType::Async;
    } else if Value::strict_equals(
        Local::<String>::arrow(&raw const type_) as *const Value,
        Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            isolate,
            c"sync".as_ptr(),
            NewStringType::Normal,
            -1,
        ))),
    ) {
        *found_options_object = true;
        (*options).execution = ExecutionType::Sync;
    }
}

pub unsafe fn parse_flavor(
    isolate: *mut Isolate,
    mut maybe_execution: MaybeLocal<String>,
    options: *mut GCOptions,
    found_options_object: *mut bool,
) {
    if maybe_execution.is_empty() {
        return;
    }
    let type_ = MaybeLocal::<String>::to_local_checked(&raw mut maybe_execution);
    if Value::strict_equals(
        Local::<String>::arrow(&raw const type_) as *const Value,
        Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            isolate,
            c"regular".as_ptr(),
            NewStringType::Normal,
            -1,
        ))),
    ) {
        *found_options_object = true;
        (*options).flavor = Flavor::Regular;
    } else if Value::strict_equals(
        Local::<String>::arrow(&raw const type_) as *const Value,
        Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            isolate,
            c"last-resort".as_ptr(),
            NewStringType::Normal,
            -1,
        ))),
    ) {
        *found_options_object = true;
        (*options).flavor = Flavor::LastResort;
    }
}

pub unsafe fn parse(ret: *mut Maybe<GCOptions>, isolate: *mut Isolate, info: *const FunctionCallbackInfo<Value>) {
    // Default values.
    let mut options = rt::room!(GCOptions);
    GCOptions::get_default(&raw mut options);
    let _options = rt::guard(&raw mut options);
    // This will only ever transition to true if one property is found. It will
    // never toggle.
    let mut found_options_object = false;
    if Value::is_object(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0))) {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let ctx = Isolate::get_current_context(isolate);
        let param = Local::<Object>::cast(FunctionCallbackInfo::<Value>::index(info, 0));
        rt::object!(catch_block = TryCatch::construct(isolate));
        parse_type(
            isolate,
            read_property(isolate, ctx, param, c"type".as_ptr()),
            &raw mut options,
            &raw mut found_options_object,
        );
        if TryCatch::has_caught(catch_block) {
            TryCatch::re_throw(catch_block);
            nothing_4::<GCOptions>(ret);
            return;
        }
        parse_execution(
            isolate,
            read_property(isolate, ctx, param, c"execution".as_ptr()),
            &raw mut options,
            &raw mut found_options_object,
        );
        if TryCatch::has_caught(catch_block) {
            TryCatch::re_throw(catch_block);
            nothing_4::<GCOptions>(ret);
            return;
        }
        parse_flavor(
            isolate,
            read_property(isolate, ctx, param, c"flavor".as_ptr()),
            &raw mut options,
            &raw mut found_options_object,
        );
        if TryCatch::has_caught(catch_block) {
            TryCatch::re_throw(catch_block);
            nothing_4::<GCOptions>(ret);
            return;
        }
        if matches!(options.type_, GCType::MajorWithSnapshot) {
            let maybe_filename = read_property(isolate, ctx, param, c"filename".as_ptr());
            if TryCatch::has_caught(catch_block) {
                TryCatch::re_throw(catch_block);
                nothing_4::<GCOptions>(ret);
                return;
            }
            let mut filename = Local::<String>::new();
            if MaybeLocal::<String>::to_local(&raw const maybe_filename, &raw mut filename) {
                let buffer_size =
                    String::utf8_length(Local::<String>::arrow(&raw const filename), isolate).wrapping_add(1);
                rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, buffer = UniquePtrArray_2::<[i8; 0], *mut i8>::with_ptr(rt::operator_new_array(rt::array_size::<i8>(buffer_size, 0)) as *mut i8));
                String::write_utf8(
                    Local::<String>::arrow(&raw const filename),
                    isolate,
                    buffer.get(),
                    buffer_size,
                    WriteFlags::NULL_TERMINATE as i32,
                    std::ptr::null_mut::<usize>(),
                );
                string::assign_move(
                    &raw mut options.filename,
                    &mut rt::scoped(string::with_s(buffer.get(), rt::zeroed!(allocator<i8>))).0,
                );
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
            rt::temp!(t, GCOptions);
            GCOptions::get_default_for_truthy_without_options_bag(t.p());
            just_5::<GCOptions>(ret, t.live());
        }
        return;
    }
    just_copy_3::<GCOptions>(ret, &raw const options);
}

pub unsafe fn invoke_gc(isolate: *mut Isolate, gc_options: *mut GCOptions) {
    let heap = isolate::Isolate::heap_mut(isolate as *mut isolate::Isolate);
    rt::object!(
        stack_scope = EmbedderStackStateScope::construct(
            heap,
            if matches!((*gc_options).execution, ExecutionType::Async) {
                EmbedderStackStateOrigin::ImplicitThroughTask
            } else {
                EmbedderStackStateOrigin::ExplicitInvocation
            },
            if matches!((*gc_options).execution, ExecutionType::Async) {
                EmbedderStackState::NoHeapPointers
            } else {
                EmbedderStackState::MayContainHeapPointers
            }
        )
    );
    match (*gc_options).type_ {
        GCType::Minor => {
            Heap::collect_garbage(
                heap,
                AllocationSpace::NEW_SPACE,
                GarbageCollectionReason::Testing,
                GC_CALLBACK_FLAG_FORCED,
                PerformHeapLimitCheck::new(true),
                PerformIneffectiveMarkCompactCheck::new(true),
            );
        }
        GCType::Major => match (*gc_options).flavor {
            Flavor::Regular => {
                Heap::precise_collect_all_garbage(
                    heap,
                    GCFlags::from_flag_gc_flag(GCFlag::NoFlags),
                    GarbageCollectionReason::Testing,
                    GC_CALLBACK_FLAG_FORCED,
                );
            }
            Flavor::LastResort => {
                Heap::collect_all_available_garbage(heap, GarbageCollectionReason::Testing);
            }
        },
        GCType::MajorWithSnapshot => {
            Heap::precise_collect_all_garbage(
                heap,
                GCFlags::from_flag_gc_flag(GCFlag::NoFlags),
                GarbageCollectionReason::Testing,
                GC_CALLBACK_FLAG_FORCED,
            );
            let heap_profiler = Heap::heap_profiler(heap);
            HeapProfiler::take_snapshot_to_file(
                heap_profiler,
                HeapProfiler::get_default_heap_snapshot_options_for_testing_usage(),
                &mut rt::scoped(string::new_copy(&raw const (*gc_options).filename)).0,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGC {
    pub base: CancelableTask,
    pub isolate: *mut Isolate,
    /// We use Persistent and not Global here because d8 can terminate the main
    /// thread prematurely (with `d8.terminate()`) while an AsyncGC task is still
    /// scheduled. In such a case we must not destroy the Persistent below.
    pub ctx: Persistent<Context>,
    pub resolver: Persistent<PromiseResolver>,
    pub options: GCOptions,
}

impl AsyncGC {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        resolver: Local<PromiseResolver>,
        options: *mut GCOptions,
    ) {
        CancelableTask::construct(this as *mut CancelableTask, isolate as *mut isolate::Isolate);
        (*this).base.base_cancelable.vptr = rt::table!(ASYNC_GC_VTABLE);
        (*this).base.base_task.vptr = rt::table!(ASYNC_GC_VTABLE, 1);
        (*this).isolate = isolate;
        (*this).ctx = Persistent::<Context>::with_isolate(isolate, Isolate::get_current_context(isolate));
        (*this).resolver = Persistent::<PromiseResolver>::with_isolate(isolate, resolver);
        (*this).options = GCOptions::new_copy(options);
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const AsyncGCVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        // Check if the task was running and not cancelled.
        let mut previous = CancelableStatus::Waiting;
        if Cancelable::try_run(this as *mut Cancelable, &raw mut previous)
            || matches!(previous, CancelableStatus::Running)
        {
            PersistentBase::<Context>::reset(&raw mut (*this).ctx.base);
            PersistentBase::<PromiseResolver>::reset(&raw mut (*this).resolver.base);
        } else {
            // The task is never cancelled manually but only on Isolate tear down
            // which destroyes the handles unconditionally. As such, this doesn't
            // create leaks.
        }
        GCOptions::destroy(&raw mut (*this).options);
        Persistent::<PromiseResolver>::destroy(&raw mut (*this).resolver);
        Persistent::<Context>::destroy(&raw mut (*this).ctx);
        CancelableTask::destroy(this as *mut CancelableTask);
    }

    #[inline]
    pub unsafe fn run_internal(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        invoke_gc((*this).isolate, &mut rt::scoped(GCOptions::new_copy(&raw const (*this).options)).0);
        let resolver =
            Local::<PromiseResolver>::make_persistent_base((*this).isolate, &raw const (*this).resolver.base);
        let ctx = Local::<Context>::make_persistent_base((*this).isolate, &raw const (*this).ctx.base);
        rt::object!(microtasks_scope = MicrotasksScope::construct(ctx, MicrotasksScopeType::DoNotRunMicrotasks));
        Maybe::<bool>::to_checked(&PromiseResolver::resolve(
            Local::<PromiseResolver>::arrow(&raw const resolver),
            ctx,
            Local::<Value>::from_local_primitive(undefined((*this).isolate)),
        ));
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
            destroy: |p0| unsafe {
                AsyncGC::destroy((p0 as *mut u8).sub(offset_of!(AsyncGC, base.base_task)) as *mut AsyncGC)
            },
            delete: |p0| unsafe {
                AsyncGC::destroy((p0 as *mut u8).sub(offset_of!(AsyncGC, base.base_task)) as *mut AsyncGC);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(AsyncGC, base.base_task)) as *mut rt::c_void);
            },
            run: |p0| unsafe {
                CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
            },
        },
    },
));

rt::forward!(AsyncGC as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[cfg(not(feature = "libv8.so"))]
impl GCExtension {
    pub unsafe fn get_native_function_template(
        this: *mut Self,
        isolate: *mut Isolate,
        str_: Local<String>,
    ) -> Local<FunctionTemplate> {
        FunctionTemplate::make(
            isolate,
            Some(Self::gc),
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
                check!(
                    TaskRunner::dyn_non_nestable_tasks_enabled(task_runner.arrow()),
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

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/extensions/gc_extension.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
