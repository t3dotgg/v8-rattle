// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/baseline/baseline-batch-compiler.cc, src/baseline/baseline-batch-compiler.h

use crate::include::v8_maybe::Destroy;
use crate::include::v8_platform::{JobDelegate, JobHandle, JobTask, Platform, TaskPriority};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{
    ConstructWithIsolate, NewWith3T, allocator, default_delete, make_unique, make_unique_isolate, unique_ptr,
};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_326_VALUE, source_location};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::numerics::checked_math::CheckedNumeric;
use crate::src::base::platform::elapsed_timer::ScopedTimer;
use crate::src::base::platform::platform::{PreventNonDefaultParameters, Stack};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::baseline::baseline::can_compile_with_baseline;
use crate::src::baseline::baseline_compiler::BaselineCompiler;
use crate::src::codegen::compiler::{ClearExceptionFlag, Compiler};
use crate::src::common::globals::{AllocationType, HeapObjectReferenceType, MAX_INT, RELEASE_STORE, ThreadKind};
use crate::src::diagnostics::code_tracer::CodeTracerScope;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged, handle};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::init::v8::V8;
use crate::src::logging::code_events::CodeTag;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{DEFAULT_MODE, TaggedArrayBase, WeakFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{HeapObject, is_script_heap_object};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::maybe_object::CLEARED_WEAK_VALUE;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedUnion, make_weak};
use crate::src::objects::tagged_impl::{TaggedImpl, print, short_print_ostream};
use crate::src::objects::union::MaybeObject;
use crate::src::utils::locked_queue::LockedQueue;
use crate::src::utils::ostreams::OFStream;
use crate::src::utils::utils::print_f_io_file;
use rt::offset_of;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::Delete;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineBatchCompiler {
    pub isolate: *mut Isolate,
    /// Global handle to shared function infos enqueued for compilation in the
    /// current batch.
    pub compilation_queue: Handle<WeakFixedArray>,
    /// Last index set in compilation_queue;
    pub last_index: u32,
    /// Estimated insturction size of current batch.
    pub estimated_instruction_size: i32,
    /// Flag indicating whether batch compilation is enabled.
    /// Batch compilation can be dynamically disabled e.g. when creating snapshots.
    pub enabled: bool,
    /// Handle to the background compilation jobs.
    pub concurrent_compiler: unique_ptr<ConcurrentBaselineCompiler, default_delete<ConcurrentBaselineCompiler>>,
}

impl BaselineBatchCompiler {
    pub const INITIAL_QUEUE_SIZE: u32 = 32;

    #[inline]
    pub unsafe fn set_enabled(this: *mut Self, enabled: bool) { (*this).enabled = enabled; }

    #[inline]
    pub unsafe fn is_enabled(this: *mut Self) -> bool { (*this).enabled }
}

pub unsafe fn can_compile_with_concurrent_baseline(shared: Tagged<SharedFunctionInfo>, isolate: *mut Isolate) -> bool {
    !SharedFunctionInfo::has_baseline_code(shared.arrow()) && can_compile_with_baseline(isolate, shared)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompilerTask {
    pub shared_function_info: Handle<SharedFunctionInfo>,
    pub bytecode: Handle<BytecodeArray>,
    pub maybe_code: MaybeHandle<Code>,
    pub time_taken: TimeDelta,
}

impl BaselineCompilerTask {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, handles: *mut PersistentHandles, sfi: Tagged<SharedFunctionInfo>) -> Self {
        let this = Self {
            shared_function_info: PersistentHandles::new_handle::<SharedFunctionInfo>(handles, sfi),
            bytecode: PersistentHandles::new_handle::<BytecodeArray>(
                handles,
                SharedFunctionInfo::get_bytecode_array_isolate(sfi.arrow(), isolate),
            ),
            maybe_code: MaybeHandle::<Code>::new(),
            time_taken: TimeDelta::new(),
        };
        SharedFunctionInfo::set_is_sparkplug_compiling(this.shared_function_info.arrow().arrow(), true);
        this
    }

    /// Executed in the background thread.
    #[inline]
    pub unsafe fn compile(this: *mut Self, local_isolate: *mut LocalIsolate) {
        let _timer = rt::scoped(ScopedTimer::new(if V8_FLAGS.log_function_events.to_bool() {
            &raw mut (*this).time_taken
        } else {
            std::ptr::null_mut::<TimeDelta>()
        }));
        rt::object!(
            compiler = BaselineCompiler::construct(local_isolate, (*this).shared_function_info, (*this).bytecode)
        );
        BaselineCompiler::generate_code(compiler);
        (*this).maybe_code = LocalHeap::new_persistent_maybe_handle::<Code>(
            LocalIsolate::heap_mut(local_isolate),
            BaselineCompiler::build(compiler),
        );
    }

    /// Executed in the main thread.
    #[inline]
    pub unsafe fn install(this: *mut Self, isolate: *mut Isolate) {
        SharedFunctionInfo::set_is_sparkplug_compiling((*this).shared_function_info.arrow().arrow(), false);
        let mut code = Handle::<Code>::new();
        if !(*this).maybe_code.to_handle(&raw mut code) {
            return;
        }
        if FlagValues::PRINT_CODE.to_bool() {
            print(code.deref().base.base);
        }
        // Don't install the code if the bytecode has been flushed or has
        // already some baseline code installed.
        if !can_compile_with_concurrent_baseline((*this).shared_function_info.deref(), isolate) {
            return;
        }
        SharedFunctionInfo::set_baseline_code(
            (*this).shared_function_info.arrow().arrow(),
            code.deref(),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        SharedFunctionInfo::set_age((*this).shared_function_info.arrow().arrow(), 0);
        if V8_FLAGS.trace_baseline.to_bool() {
            rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(Isolate::get_code_tracer(isolate)));
            rt::object!(ss = stringstream::construct());
            print_str(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"[Concurrent Sparkplug Off Thread] Function ".as_ptr(),
            );
            short_print_ostream::<{ HeapObjectReferenceType::STRONG as i32 }>(
                (*this).shared_function_info.deref().base.base,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            print_str((ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c" installed\n".as_ptr());
            rt::object!(os = OFStream::construct(CodeTracerScope::file(&raw const scope)));
            {
                rt::temp!(t, string);
                stringstream::str(t.p(), ss);
                print_string(os as *mut ostream, t.live());
            }
        }
        if is_script_heap_object(SharedFunctionInfo::script((*this).shared_function_info.arrow().arrow())) {
            Compiler::log_function_compilation(
                isolate,
                CodeTag::Function,
                direct_handle_tagged::<Tagged<Script>, Script>(
                    cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                        (*this).shared_function_info.arrow().arrow(),
                    )),
                    isolate,
                ),
                DirectHandle::<SharedFunctionInfo>::from_handle((*this).shared_function_info),
                DirectHandle::<FeedbackVector>::new(),
                DirectHandle::<AbstractCode>::from_handle(
                    cast::<Handle<Code>, Handle<AbstractCode>, AbstractCode, Code>(code),
                ),
                CodeKind::BASELINE,
                TimeDelta::in_milliseconds_f(&raw const (*this).time_taken),
            );
        }
    }
}

rt::forward!(BaselineCompilerTask as NewWith3T<*mut Isolate, *mut PersistentHandles, Tagged<SharedFunctionInfo>, (), ()>: new(isolate: *mut Isolate, handles: *mut PersistentHandles, sfi: Tagged<SharedFunctionInfo>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineBatchCompilerJob {
    pub tasks: vector<BaselineCompilerTask, allocator<BaselineCompilerTask>>,
    pub handles: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
}

impl BaselineBatchCompilerJob {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::destroy_2::<()>(&raw mut (*this).handles);
        vector::<BaselineCompilerTask, allocator<BaselineCompilerTask>>::destroy(&raw mut (*this).tasks);
    }
}

rt::forward!(BaselineBatchCompilerJob as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl BaselineBatchCompilerJob {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, task_queue: DirectHandle<WeakFixedArray>, batch_size: i32) -> Self {
        let mut this = Self {
            tasks: vector::<BaselineCompilerTask, allocator<BaselineCompilerTask>>::new(),
            handles: unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::new(),
        };
        unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::assign_move_unique_ptr(
            &raw mut this.handles,
            &mut rt::scoped(Isolate::new_persistent_handles(isolate)).0,
        );
        vector::<BaselineCompilerTask, allocator<BaselineCompilerTask>>::reserve(
            &raw mut this.tasks,
            batch_size as usize,
        );
        for i in 0..batch_size {
            let maybe_sfi = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                task_queue.arrow().arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                i as u32,
            );
            // TODO(victorgomes): Do I need to clear the value?
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(task_queue.arrow().arrow().arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>, i as u32, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_cleared_weak_value(CLEARED_WEAK_VALUE), DEFAULT_MODE);
            let mut obj = TaggedHeapObject::new();
            // Skip functions where weak reference is no longer valid.
            if !maybe_sfi.base.get_heap_object_if_weak_weak(&raw mut obj) {
                continue;
            }
            // Skip functions where the bytecode has been flushed.
            let shared = cast::<TaggedHeapObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(obj);
            if !can_compile_with_concurrent_baseline(shared, isolate) {
                continue;
            }
            // Skip functions that are already being compiled.
            if SharedFunctionInfo::is_sparkplug_compiling(shared.arrow()) {
                continue;
            }
            vector::<BaselineCompilerTask, allocator<BaselineCompilerTask>>::emplace_back_5::<
                *mut Isolate,
                *mut PersistentHandles,
                Tagged<SharedFunctionInfo>,
            >(&raw mut this.tasks, isolate, this.handles.get(), shared);
        }
        if V8_FLAGS.trace_baseline.to_bool() {
            rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(Isolate::get_code_tracer(isolate)));
            print_f_io_file(
                CodeTracerScope::file(&raw const scope),
                c"[Concurrent Sparkplug] compiling %zu functions\n".as_ptr(),
                rt::va!(vector::<BaselineCompilerTask, allocator<BaselineCompilerTask>>::size(&raw const this.tasks)),
            );
        }
        this
    }

    /// Executed in the background thread.
    #[inline]
    pub unsafe fn compile(this: *mut Self, local_isolate: *mut LocalIsolate) {
        LocalHeap::attach_persistent_handles(
            LocalIsolate::heap_mut(local_isolate),
            unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::new_move(&raw mut (*this).handles),
        );
        for task in rt::each(
            vector::<BaselineCompilerTask, allocator<BaselineCompilerTask>>::begin_mut(&raw mut (*this).tasks).__i,
            vector::<BaselineCompilerTask, allocator<BaselineCompilerTask>>::end_mut(&raw mut (*this).tasks).__i,
        ) {
            BaselineCompilerTask::compile(task, local_isolate);
        }
        // Get the handle back since we'd need them to install the code later.
        unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::assign_move_unique_ptr(
            &raw mut (*this).handles,
            &mut rt::scoped(LocalHeap::detach_persistent_handles(LocalIsolate::heap_mut(local_isolate))).0,
        );
    }

    /// Executed in the main thread.
    #[inline]
    pub unsafe fn install(this: *mut Self, isolate: *mut Isolate) {
        let _local_scope = rt::scoped(HandleScope::new(isolate));
        for task in rt::each(
            vector::<BaselineCompilerTask, allocator<BaselineCompilerTask>>::begin_mut(&raw mut (*this).tasks).__i,
            vector::<BaselineCompilerTask, allocator<BaselineCompilerTask>>::end_mut(&raw mut (*this).tasks).__i,
        ) {
            BaselineCompilerTask::install(task, isolate);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentBaselineCompiler {
    pub isolate: *mut Isolate,
    pub job_handle: unique_ptr<JobHandle, default_delete<JobHandle>>,
    pub incoming_queue: LockedQueue<unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>>,
    pub outgoing_queue: LockedQueue<unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JobDispatcher {
    pub base: JobTask,
    pub isolate: *mut Isolate,
    pub incoming_queue:
        *mut LockedQueue<unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>>,
    pub outgoing_queue:
        *mut LockedQueue<unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>>,
}

impl JobDispatcher {
    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        incoming_queue: *mut LockedQueue<
            unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>,
        >,
        outcoming_queue: *mut LockedQueue<
            unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>,
        >,
    ) -> Self {
        let mut this = Self { base: JobTask::new(), isolate, incoming_queue, outgoing_queue: outcoming_queue };
        this.base.vptr = rt::table!(JOB_DISPATCHER_VTABLE);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        rt::object!(
            local_isolate = LocalIsolate::construct(
                (*this).isolate,
                ThreadKind::Background,
                Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::new(local_isolate));
        rt::object!(handle_scope = LocalHandleScope::construct(local_isolate));
        while !LockedQueue::<unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>>::is_empty(
            (*this).incoming_queue,
        ) && !JobDelegate::should_yield(delegate)
        {
            rt::scoped!(unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>, job = unique_ptr::<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>::new());
            if !LockedQueue::<unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>>::dequeue_baseline_batch_compiler_job((*this).incoming_queue, &raw mut job) {
                break;
            }
            BaselineBatchCompilerJob::compile(job.arrow(), local_isolate);
            LockedQueue::<unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>>::enqueue_baseline_batch_compiler_job((*this).outgoing_queue, unique_ptr::<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>::new_move(&raw mut job));
        }
        StackGuard::request_install_baseline_code(Isolate::stack_guard((*this).isolate));
    }

    #[inline]
    pub unsafe fn get_max_concurrency(this: *const Self, worker_count: usize) -> usize {
        let max_threads = V8_FLAGS.concurrent_sparkplug_max_threads.to_u32() as usize;
        let num_tasks =
            LockedQueue::<unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>>::size(
                (*this).incoming_queue,
            )
            .wrapping_add(worker_count);
        if max_threads > 0 {
            return max_threads.min(num_tasks);
        }
        num_tasks
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JobDispatcherVtable {
    pub destroy: unsafe fn(*mut JobDispatcher),
    pub delete: unsafe fn(*mut JobDispatcher),
    pub run: unsafe fn(*mut JobDispatcher, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const JobDispatcher, usize) -> usize,
}

impl JobDispatcher {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const JobDispatcherVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JobTask::destroy(this as *mut JobTask); }
}

#[cfg(not(feature = "libv8.so"))]
pub static JOB_DISPATCHER_VTABLE: rt::Const<(rt::VTable<JobDispatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JobDispatcherVtable {
        destroy: JobDispatcher::destroy,
        delete: |p0| unsafe {
            JobDispatcher::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: JobDispatcher::run,
        get_max_concurrency: JobDispatcher::get_max_concurrency,
    },
},));

impl ConcurrentBaselineCompiler {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        (*this).job_handle =
            unique_ptr::<JobHandle, default_delete<JobHandle>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        LockedQueue::<unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>>::construct(
            &raw mut (*this).incoming_queue,
        );
        LockedQueue::<unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>>::construct(
            &raw mut (*this).outgoing_queue,
        );
        if V8_FLAGS.concurrent_sparkplug.to_bool() {
            let priority: TaskPriority = if V8_FLAGS.concurrent_sparkplug_high_priority_threads.to_bool() {
                TaskPriority::UserBlocking
            } else {
                TaskPriority::UserVisible
            };
            unique_ptr::<JobHandle, default_delete<JobHandle>>::assign_move::<(), (), ()>(
                &raw mut (*this).job_handle,
                &mut rt::scoped(Platform::post_job(
                    V8::get_current_platform(),
                    priority,
                    unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr::<
                        unique_ptr<JobDispatcher, default_delete<JobDispatcher>>,
                        JobDispatcher,
                    >(
                        &mut rt::scoped(make_unique::<
                            JobDispatcher,
                            unique_ptr<JobDispatcher, default_delete<JobDispatcher>>,
                        >(JobDispatcher::new(
                            (*this).isolate,
                            &raw mut (*this).incoming_queue,
                            &raw mut (*this).outgoing_queue,
                        )))
                        .0,
                    ),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_326_VALUE.p() }),
                ))
                .0,
            );
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*this).job_handle.to_bool() && JobHandle::is_valid((*this).job_handle.arrow()) {
            // Wait for the job handle to complete, so that we know the queue
            // pointers are safe.
            JobHandle::cancel((*this).job_handle.arrow());
        }
        LockedQueue::<unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>>::destroy(
            &raw mut (*this).outgoing_queue,
        );
        LockedQueue::<unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>>::destroy(
            &raw mut (*this).incoming_queue,
        );
        unique_ptr::<JobHandle, default_delete<JobHandle>>::destroy::<(), (), ()>(&raw mut (*this).job_handle);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn compile_batch(this: *mut Self, task_queue: Handle<WeakFixedArray>, batch_size: i32) {
        LockedQueue::<unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>>::enqueue_baseline_batch_compiler_job(&raw mut (*this).incoming_queue, make_unique::<BaselineBatchCompilerJob, unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>>(BaselineBatchCompilerJob::new((*this).isolate, DirectHandle::<WeakFixedArray>::from_handle(task_queue), batch_size)));
        JobHandle::notify_concurrency_increase((*this).job_handle.arrow());
    }

    #[inline]
    pub unsafe fn install_batch(this: *mut Self) {
        while !LockedQueue::<unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>>::is_empty(
            &raw const (*this).outgoing_queue,
        ) {
            rt::scoped!(unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>, job = unique_ptr::<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>::new());
            LockedQueue::<unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>>::dequeue_baseline_batch_compiler_job(&raw mut (*this).outgoing_queue, &raw mut job);
            BaselineBatchCompilerJob::install(job.arrow(), (*this).isolate);
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(JobDispatcher as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);
rt::forward!(ConcurrentBaselineCompiler as ConstructWithIsolate<Isolate>: construct(this: *mut Self, isolate: *mut Isolate) = Self::construct);
rt::forward!(ConcurrentBaselineCompiler as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl BaselineBatchCompiler {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        (*this).compilation_queue = Handle::<WeakFixedArray>::null();
        (*this).last_index = 0;
        (*this).estimated_instruction_size = 0;
        (*this).enabled = true;
        (*this).concurrent_compiler =
            unique_ptr::<ConcurrentBaselineCompiler, default_delete<ConcurrentBaselineCompiler>>::new();
        if V8_FLAGS.concurrent_sparkplug.to_bool() {
            unique_ptr::<ConcurrentBaselineCompiler, default_delete<ConcurrentBaselineCompiler>>::assign_move_unique_ptr(&raw mut (*this).concurrent_compiler, &mut rt::scoped(make_unique_isolate::<Isolate, ConcurrentBaselineCompiler>((*this).isolate)).0);
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).compilation_queue.base.is_null() {
            GlobalHandles::destroy_with_location((*this).compilation_queue.base.location());
            (*this).compilation_queue = Handle::<WeakFixedArray>::null();
        }
        unique_ptr::<ConcurrentBaselineCompiler, default_delete<ConcurrentBaselineCompiler>>::destroy_2::<()>(
            &raw mut (*this).concurrent_compiler,
        );
    }

    pub unsafe fn concurrent(this: *const Self) -> bool {
        V8_FLAGS.concurrent_sparkplug.to_bool() && !Isolate::efficiency_mode_enabled((*this).isolate)
    }

    /// Enqueues SharedFunctionInfo of |function| for compilation.
    pub unsafe fn enqueue_function(this: *mut Self, function: DirectHandle<JSFunction>) {
        let shared = DirectHandle::<SharedFunctionInfo>::with_object(
            JSFunction::shared(function.arrow().arrow().arrow()),
            (*this).isolate,
        );
        // Immediately compile the function if batch compilation is disabled.
        if !Self::is_enabled(this) {
            let mut is_compiled_scope = SharedFunctionInfo::is_compiled_scope_isolate(
                JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
                (*this).isolate,
            );
            Compiler::compile_baseline(
                (*this).isolate,
                function,
                ClearExceptionFlag::CLEAR_EXCEPTION,
                &raw mut is_compiled_scope,
            );
            return;
        }
        if Self::should_compile_batch(this, shared.deref()) {
            if Self::concurrent(this) {
                Self::compile_batch_concurrent(this, shared.deref());
            } else {
                Self::compile_batch(this, function);
            }
        } else {
            Self::enqueue(this, shared);
        }
    }

    pub unsafe fn enqueue_sfi(this: *mut Self, shared: Tagged<SharedFunctionInfo>) {
        if !V8_FLAGS.concurrent_sparkplug.to_bool() || !Self::is_enabled(this) {
            return;
        }
        if Self::should_compile_batch(this, shared) {
            Self::compile_batch_concurrent(this, shared);
        } else {
            Self::enqueue(this, DirectHandle::<SharedFunctionInfo>::with_object(shared, (*this).isolate));
        }
    }

    /// Enqueues SharedFunctionInfo.
    pub unsafe fn enqueue(this: *mut Self, shared: DirectHandle<SharedFunctionInfo>) {
        Self::ensure_queue_capacity(this);
        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(
            (*this).compilation_queue.arrow().arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
            {
                let v = (*this).last_index;
                (*this).last_index = v.wrapping_add(1);
                v
            },
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<
                SharedFunctionInfo,
            >(make_weak::<SharedFunctionInfo>(shared.deref())),
            DEFAULT_MODE,
        );
    }

    pub unsafe fn install_batch(this: *mut Self) {
        ConcurrentBaselineCompiler::install_batch((*this).concurrent_compiler.arrow());
    }

    /// Ensure there is enough space in the compilation queue to enqueue another
    /// function, growing the queue if necessary.
    pub unsafe fn ensure_queue_capacity(this: *mut Self) {
        if (*this).compilation_queue.base.is_null() {
            (*this).compilation_queue = GlobalHandles::create::<WeakFixedArray>(
                Isolate::global_handles((*this).isolate),
                FactoryBase::<Factory>::new_weak_fixed_array(
                    Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                    Self::INITIAL_QUEUE_SIZE,
                    AllocationType::Old,
                )
                .deref(),
            );
            return;
        }
        if (*this).last_index
            >= *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                (*this).compilation_queue.arrow().arrow() as *const FixedArrayBase
            ))
        {
            let new_queue = Factory::copy_weak_fixed_array_and_grow(
                Isolate::factory((*this).isolate),
                DirectHandle::<WeakFixedArray>::from_handle((*this).compilation_queue),
                (*this).last_index,
            );
            GlobalHandles::destroy_with_location((*this).compilation_queue.base.location());
            (*this).compilation_queue =
                GlobalHandles::create::<WeakFixedArray>(Isolate::global_handles((*this).isolate), new_queue.deref());
        }
    }

    /// Compiles the current batch.
    pub unsafe fn compile_batch(this: *mut Self, function: DirectHandle<JSFunction>) {
        let mut is_compiled_scope = SharedFunctionInfo::is_compiled_scope_isolate(
            JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
            (*this).isolate,
        );
        Compiler::compile_baseline(
            (*this).isolate,
            function,
            ClearExceptionFlag::CLEAR_EXCEPTION,
            &raw mut is_compiled_scope,
        );
        let mut i: u32 = 0;
        while i < (*this).last_index {
            let maybe_sfi = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                (*this).compilation_queue.arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                i,
            );
            Self::maybe_compile_function(this, maybe_sfi);
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value((*this).compilation_queue.arrow().arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>, i, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_cleared_weak_value(CLEARED_WEAK_VALUE), DEFAULT_MODE);
            i += 1;
        }
        Self::clear_batch(this);
    }

    /// Compiles the current batch concurrently.
    pub unsafe fn compile_batch_concurrent(this: *mut Self, shared: Tagged<SharedFunctionInfo>) {
        Self::enqueue(this, DirectHandle::<SharedFunctionInfo>::with_object(shared, (*this).isolate));
        ConcurrentBaselineCompiler::compile_batch(
            (*this).concurrent_compiler.arrow(),
            (*this).compilation_queue,
            (*this).last_index as i32,
        );
        Self::clear_batch(this);
    }

    /// Returns true if the current batch exceeds the threshold and should be
    /// compiled.
    pub unsafe fn should_compile_batch(this: *mut Self, shared: Tagged<SharedFunctionInfo>) -> bool {
        // Early return if the function is compiled with baseline already or it is not
        // suitable for baseline compilation.
        if SharedFunctionInfo::has_baseline_code(shared.arrow()) {
            return false;
        }
        // If we're already compiling this function, return.
        if SharedFunctionInfo::is_sparkplug_compiling(shared.arrow()) {
            return false;
        }
        if !can_compile_with_baseline((*this).isolate, shared) {
            return false;
        }
        let mut estimated_size = CheckedNumeric::<i32>::new();
        estimated_size = BaselineCompiler::estimate_instruction_size(SharedFunctionInfo::get_bytecode_array_isolate(
            shared.arrow(),
            (*this).isolate,
        ));
        let raw_estimated_size = estimated_size.value_or_default(MAX_INT).to_i32();
        let mut new_size = CheckedNumeric::<i32>::from_value((*this).estimated_instruction_size);
        CheckedNumeric::<i32>::add_assign::<i32>(&raw mut new_size, raw_estimated_size);
        (*this).estimated_instruction_size = new_size.value_or_default(MAX_INT).to_i32();
        if V8_FLAGS.trace_baseline_batch_compilation.to_bool() {
            rt::scoped!(CodeTracerScope, trace_scope = CodeTracerScope::new(Isolate::get_code_tracer((*this).isolate)));
            print_f_io_file(
                CodeTracerScope::file(&raw const trace_scope),
                c"[Baseline batch compilation] Enqueued SFI %s".as_ptr(),
                rt::va!(rt::scoped(SharedFunctionInfo::debug_name_c_str(shared.arrow())).0.get()),
            );
            print_f_io_file(
                CodeTracerScope::file(&raw const trace_scope),
                c" with estimated size %d (current budget: %d/%d)\n".as_ptr(),
                rt::va!(
                    raw_estimated_size,
                    (*this).estimated_instruction_size,
                    V8_FLAGS.baseline_batch_compilation_threshold.value()
                ),
            );
        }
        if (*this).estimated_instruction_size >= V8_FLAGS.baseline_batch_compilation_threshold.to_i32() {
            if V8_FLAGS.trace_baseline_batch_compilation.to_bool() {
                rt::scoped!(
                    CodeTracerScope,
                    trace_scope = CodeTracerScope::new(Isolate::get_code_tracer((*this).isolate))
                );
                print_f_io_file(
                    CodeTracerScope::file(&raw const trace_scope),
                    c"[Baseline batch compilation] Compiling current batch of %d functions\n".as_ptr(),
                    rt::va!((*this).last_index.wrapping_add(1)),
                );
            }
            return true;
        }
        false
    }

    /// Tries to compile |maybe_sfi|. Returns false if compilation was not possible
    /// (e.g. bytecode was fushed, weak handle no longer valid, ...).
    pub unsafe fn maybe_compile_function(
        this: *mut Self,
        maybe_sfi: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        let mut heapobj = TaggedHeapObject::new();
        // Skip functions where the weak reference is no longer valid.
        if !maybe_sfi.base.get_heap_object_if_weak_weak(&raw mut heapobj) {
            return false;
        }
        let shared = handle::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(
            cast::<TaggedHeapObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(heapobj),
            (*this).isolate,
        );
        // Skip functions where the bytecode has been flushed.
        if !SharedFunctionInfo::is_compiled(shared.arrow().arrow()) {
            return false;
        }
        let mut is_compiled_scope =
            SharedFunctionInfo::is_compiled_scope_isolate(shared.arrow().arrow(), (*this).isolate);
        Compiler::compile_shared_with_baseline(
            (*this).isolate,
            shared,
            ClearExceptionFlag::CLEAR_EXCEPTION,
            &raw mut is_compiled_scope,
        )
    }

    /// Resets the current batch.
    pub unsafe fn clear_batch(this: *mut Self) {
        (*this).estimated_instruction_size = 0;
        (*this).last_index = 0;
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/baseline/baseline_batch_compiler.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
