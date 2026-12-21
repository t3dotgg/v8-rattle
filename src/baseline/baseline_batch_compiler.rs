// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/baseline/baseline-batch-compiler.cc, src/baseline/baseline-batch-compiler.h

use std::ptr;
use crate::include::v8_platform::{JobDelegate, JobHandle, JobTask, TaskPriority};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{NewWith3Values, allocator, default_delete, make_unique, unique_ptr};
use crate::lib::ostream::{print_str, print_string};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_121_VALUE, source_location};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::numerics::checked_math::CheckedNumeric;
use crate::src::base::platform::elapsed_timer::ScopedTimer;
use crate::src::base::platform::platform::{PreventNonDefaultParameters, Stack, default_current_frame_address};
use crate::src::base::platform::time::TimeDelta;
use crate::src::baseline::baseline::can_compile_with_baseline;
use crate::src::baseline::baseline_compiler::BaselineCompiler;
use crate::src::codegen::compiler::{ClearExceptionFlag, Compiler};
use crate::src::common::globals::{AllocationType, HeapObjectReferenceType, MAX_INT, RELEASE_STORE, ThreadKind};
use crate::src::copies::lib::memory::make_unique_concurrent_baseline_compiler;
use crate::src::diagnostics::code_tracer::CodeTracerScope;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{DirectHandle, HandleScope, Handle_2, direct_handle_tagged, handle};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::init::v8::V8;
use crate::src::logging::code_events::CodeTag;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::fixed_array::{DEFAULT_MODE, WeakFixedArray};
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
use crate::src::utils::utils::printf_io_file;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineBatchCompiler {
    pub isolate: Ptr<Isolate>,
    /// Global handle to shared function infos enqueued for compilation in the
    /// current batch.
    pub compilation_queue: Handle_2<WeakFixedArray>,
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
    pub unsafe fn set_enabled(&self, enabled: bool) { self.m().enabled = enabled; }

    #[inline]
    pub unsafe fn is_enabled(&self) -> bool { self.enabled }
}

pub unsafe fn can_compile_with_concurrent_baseline(shared: Tagged<SharedFunctionInfo>, isolate: Ptr<Isolate>) -> bool {
    !shared.has_baseline_code() && can_compile_with_baseline(isolate, shared)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompilerTask {
    pub shared_function_info: Handle_2<SharedFunctionInfo>,
    pub bytecode: Handle_2<BytecodeArray>,
    pub maybe_code: MaybeHandle<Code>,
    pub time_taken: TimeDelta,
}

impl BaselineCompilerTask {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, handles: Ptr<PersistentHandles>, sfi: Tagged<SharedFunctionInfo>) -> Self {
        let this = Self {
            shared_function_info: handles.new_handle(sfi),
            bytecode: handles.new_handle(sfi.get_bytecode_array_isolate(isolate)),
            maybe_code: MaybeHandle::new(),
            time_taken: TimeDelta::new(),
        };
        // DCHECK(sfi->is_compiled());
        this.shared_function_info.set_is_sparkplug_compiling(true);
        this
    }

    /// Executed in the background thread.
    #[inline]
    pub unsafe fn compile(&self, local_isolate: Ptr<LocalIsolate>) {
        let _timer = rt::scoped(ScopedTimer::new(if V8_FLAGS.log_function_events.to_value() {
            self.time_taken.p()
        } else {
            Ptr::null()
        }));
        rt::object!(compiler = BaselineCompiler::construct(local_isolate, self.shared_function_info, self.bytecode));
        compiler.generate_code();
        self.m().maybe_code = local_isolate.heap_mut().new_persistent_maybe_handle(compiler.build());
    }

    /// Executed in the main thread.
    #[inline]
    pub unsafe fn install(&self, isolate: Ptr<Isolate>) {
        self.shared_function_info.set_is_sparkplug_compiling(false);
        let mut code = Handle_2::<Code>::new();
        if !self.maybe_code.to_handle(code.p()) {
            return;
        }
        if FlagValues::PRINT_CODE.to_value() {
            print(code.deref().base.base);
        }
        // Don't install the code if the bytecode has been flushed or has
        // already some baseline code installed.
        if !can_compile_with_concurrent_baseline(self.shared_function_info.deref(), isolate) {
            return;
        }
        self.shared_function_info.set_baseline_code(
            code.deref(),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.shared_function_info.set_age(0);
        if V8_FLAGS.trace_baseline.to_value() {
            rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(isolate.get_code_tracer()));
            rt::object!(ss = stringstream::construct());
            print_str(
                ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                c"[Concurrent Sparkplug Off Thread] Function ".p(),
            );
            short_print_ostream(
                self.shared_function_info.deref().base.base,
                ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
            );
            print_str(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c" installed\n".p());
            rt::object!(os = OFStream::construct(scope.file()));
            rt::object!(string, t = ss.str());
            print_string(os.cast(), t);
        }
        if is_script_heap_object(self.shared_function_info.script()) {
            Compiler::log_function_compilation(
                isolate,
                CodeTag::Function,
                direct_handle_tagged(
                    cast::<Script, HeapObject, _, Tagged<Script>>(self.shared_function_info.script()),
                    isolate,
                ),
                DirectHandle::from_handle(self.shared_function_info),
                DirectHandle::new(),
                DirectHandle::from_handle(cast::<AbstractCode, Code, _, Handle_2<AbstractCode>>(code)),
                CodeKind::BASELINE,
                self.time_taken.in_milliseconds_f(),
            );
        }
    }
}

rt::forward!(BaselineCompilerTask as NewWith3Values<Ptr<Isolate>, Ptr<PersistentHandles>, Tagged<SharedFunctionInfo>>: new(isolate: Ptr<Isolate>, handles: Ptr<PersistentHandles>, sfi: Tagged<SharedFunctionInfo>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineBatchCompilerJob {
    pub tasks: vector<BaselineCompilerTask, allocator<BaselineCompilerTask>>,
    pub handles: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
}

impl BaselineBatchCompilerJob {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.handles.destroy::<(), (), (), ()>();
        self.tasks.destroy();
    }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, task_queue: DirectHandle<WeakFixedArray>, batch_size: i32) -> Self {
        let this = Self { tasks: vector::new(), handles: unique_ptr::new() };
        this.handles.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(isolate.new_persistent_handles()).0));
        this.tasks.reserve(batch_size as usize);
        for i in 0..batch_size {
            let maybe_sfi = task_queue.get(i as u32);
            // TODO(victorgomes): Do I need to clear the value?
            task_queue.set_value(
                i as u32,
                TaggedUnion::from_tagged_cleared_weak_value(CLEARED_WEAK_VALUE),
                DEFAULT_MODE,
            );
            let mut obj = TaggedHeapObject::new();
            // Skip functions where weak reference is no longer valid.
            if !maybe_sfi.get_heap_object_if_weak_weak(obj.p()) {
                continue;
            }
            // Skip functions where the bytecode has been flushed.
            let shared = cast::<SharedFunctionInfo, HeapObject, _, Tagged<SharedFunctionInfo>>(obj);
            if !can_compile_with_concurrent_baseline(shared, isolate) {
                continue;
            }
            // Skip functions that are already being compiled.
            if shared.is_sparkplug_compiling() {
                continue;
            }
            this.tasks.emplace_back_with_3_args(isolate, this.handles.get(), shared);
        }
        if V8_FLAGS.trace_baseline.to_value() {
            rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(isolate.get_code_tracer()));
            printf_io_file(
                scope.file(),
                c"[Concurrent Sparkplug] compiling %zu functions\n".p(),
                rt::va!(this.tasks.size()),
            );
        }
        this
    }

    /// Executed in the background thread.
    #[inline]
    pub unsafe fn compile(&self, local_isolate: Ptr<LocalIsolate>) {
        local_isolate.heap_mut().attach_persistent_handles(unique_ptr::new_move(self.handles.p()));
        for task in rt::each(self.tasks.begin_mut().__i, self.tasks.end_mut().__i) {
            task.compile(local_isolate);
        }
        // Get the handle back since we'd need them to install the code later.
        self.handles.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(local_isolate.heap_mut().detach_persistent_handles()).0,
        ));
    }

    /// Executed in the main thread.
    #[inline]
    pub unsafe fn install(&self, isolate: Ptr<Isolate>) {
        let _local_scope = rt::scoped(HandleScope::new(isolate));
        for task in rt::each(self.tasks.begin_mut().__i, self.tasks.end_mut().__i) {
            task.install(isolate);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentBaselineCompiler {
    pub isolate: Ptr<Isolate>,
    pub job_handle: unique_ptr<JobHandle, default_delete<JobHandle>>,
    pub incoming_queue: LockedQueue<unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>>,
    pub outgoing_queue: LockedQueue<unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JobDispatcher {
    pub base: JobTask,
    pub isolate: Ptr<Isolate>,
    pub incoming_queue:
        Ptr<LockedQueue<unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>>>,
    pub outgoing_queue:
        Ptr<LockedQueue<unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>>>,
}

rt::derives!(JobDispatcher, base: JobTask);

impl JobDispatcher {
    #[inline]
    pub unsafe fn new(
        isolate: Ptr<Isolate>,
        incoming_queue: Ptr<
            LockedQueue<unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>>,
        >,
        outcoming_queue: Ptr<
            LockedQueue<unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>>,
        >,
    ) -> Self {
        let mut this = Self { base: JobTask::new(), isolate, incoming_queue, outgoing_queue: outcoming_queue };
        this.vptr = Ptr::new(rt::table!(JOB_DISPATCHER_VTABLE));
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        rt::object!(
            local_isolate = LocalIsolate::construct(
                self.isolate,
                ThreadKind::Background,
                Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!()
                )
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::new(local_isolate));
        rt::object!(handle_scope = LocalHandleScope::construct(local_isolate));
        while !self.incoming_queue.is_empty() && !delegate.should_yield() {
            rt::scoped!(unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>, job = unique_ptr::<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>::new());
            if !self.incoming_queue.dequeue(job.p()) {
                break;
            }
            // DCHECK_NOT_NULL(job);
            job.compile(local_isolate);
            self.outgoing_queue.enqueue(unique_ptr::new_move(job.p()));
        }
        self.isolate.stack_guard().request_install_baseline_code();
    }

    #[inline]
    pub unsafe fn get_max_concurrency(&self, worker_count: usize) -> usize {
        let max_threads = V8_FLAGS.concurrent_sparkplug_max_threads.to_value() as usize;
        let num_tasks = self.incoming_queue.size().wrapping_add(worker_count);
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
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<JobDispatcherVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { JobTask::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
pub static JOB_DISPATCHER_VTABLE: rt::Const<(rt::VTable<JobDispatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JobDispatcherVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
        get_max_concurrency: |p0, p1| unsafe { (*p0).get_max_concurrency(p1) },
    },
},));

impl ConcurrentBaselineCompiler {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().job_handle = unique_ptr::<JobHandle, default_delete<JobHandle>>::from_ptrrtcvoid(Ptr::null());
        self.incoming_queue.construct();
        self.outgoing_queue.construct();
        if V8_FLAGS.concurrent_sparkplug.to_value() {
            let priority: TaskPriority = if V8_FLAGS.concurrent_sparkplug_high_priority_threads.to_value() {
                TaskPriority::UserBlocking
            } else {
                TaskPriority::UserVisible
            };
            self.job_handle.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(
                    V8::get_current_platform().post_job(
                        priority,
                        unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(Ptr::to(
                            &mut rt::scoped(
                                make_unique::<_, unique_ptr<JobDispatcher, default_delete<JobDispatcher>>>(
                                    JobDispatcher::new(self.isolate, self.incoming_queue.p(), self.outgoing_queue.p()),
                                ),
                            )
                            .0,
                        )),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_121_VALUE.p() }),
                    ),
                )
                .0,
            ));
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.job_handle.to_bool() && self.job_handle.is_valid() {
            // Wait for the job handle to complete, so that we know the queue
            // pointers are safe.
            self.job_handle.cancel();
        }
        self.outgoing_queue.destroy();
        self.incoming_queue.destroy();
        self.job_handle.destroy::<(), (), (), ()>();
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn compile_batch(&self, task_queue: Handle_2<WeakFixedArray>, batch_size: i32) {
        // DCHECK(v8_flags.concurrent_sparkplug);
        self.incoming_queue.enqueue(make_unique::<
            _,
            unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>,
        >(BaselineBatchCompilerJob::new(
            self.isolate,
            DirectHandle::from_handle(task_queue),
            batch_size,
        )));
        self.job_handle.notify_concurrency_increase();
    }

    #[inline]
    pub unsafe fn install_batch(&self) {
        while !self.outgoing_queue.is_empty() {
            rt::scoped!(unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>, job = unique_ptr::<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>::new());
            self.outgoing_queue.dequeue(job.p());
            job.install(self.isolate);
        }
    }
}

impl BaselineBatchCompiler {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().compilation_queue = Handle_2::<WeakFixedArray>::null();
        self.m().last_index = 0;
        self.m().estimated_instruction_size = 0;
        self.m().enabled = true;
        self.m().concurrent_compiler =
            unique_ptr::<ConcurrentBaselineCompiler, default_delete<ConcurrentBaselineCompiler>>::new();
        if V8_FLAGS.concurrent_sparkplug.to_value() {
            self.concurrent_compiler.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(make_unique_concurrent_baseline_compiler(self.isolate)).0,
            ));
        }
    }

    pub unsafe fn destroy(&self) {
        if !self.compilation_queue.base.is_null() {
            GlobalHandles::destroy_with_location(self.compilation_queue.base.location());
            self.m().compilation_queue = Handle_2::<WeakFixedArray>::null();
        }
        self.concurrent_compiler.destroy::<(), (), (), ()>();
    }

    pub unsafe fn concurrent(&self) -> bool {
        V8_FLAGS.concurrent_sparkplug.to_value() && !self.isolate.efficiency_mode_enabled()
    }

    /// Enqueues SharedFunctionInfo of |function| for compilation.
    pub unsafe fn enqueue_function(&self, function: DirectHandle<JSFunction>) {
        let shared = <DirectHandle<SharedFunctionInfo>>::with_object(function.shared(), self.isolate);
        // Immediately compile the function if batch compilation is disabled.
        if !self.is_enabled() {
            let mut is_compiled_scope = function.shared().is_compiled_scope_isolate(self.isolate);
            Compiler::compile_baseline(
                self.isolate,
                function,
                ClearExceptionFlag::CLEAR_EXCEPTION,
                is_compiled_scope.p(),
            );
            return;
        }
        if self.should_compile_batch(shared.deref()) {
            if self.concurrent() {
                self.compile_batch_concurrent(shared.deref());
            } else {
                self.compile_batch(function);
            }
        } else {
            self.enqueue(shared);
        }
    }

    pub unsafe fn enqueue_sfi(&self, shared: Tagged<SharedFunctionInfo>) {
        if !V8_FLAGS.concurrent_sparkplug.to_value() || !self.is_enabled() {
            return;
        }
        if self.should_compile_batch(shared) {
            self.compile_batch_concurrent(shared);
        } else {
            self.enqueue(<DirectHandle<SharedFunctionInfo>>::with_object(shared, self.isolate));
        }
    }

    /// Enqueues SharedFunctionInfo.
    pub unsafe fn enqueue(&self, shared: DirectHandle<SharedFunctionInfo>) {
        self.ensure_queue_capacity();
        self.compilation_queue.set_value(
            {
                let v = self.last_index;
                self.m().last_index = v.wrapping_add(1);
                v
            },
            TaggedUnion::from_tagged_weak(make_weak(shared.deref())),
            DEFAULT_MODE,
        );
    }

    pub unsafe fn install_batch(&self) {
        // DCHECK(v8_flags.concurrent_sparkplug);
        self.concurrent_compiler.install_batch();
    }

    /// Ensure there is enough space in the compilation queue to enqueue another
    /// function, growing the queue if necessary.
    pub unsafe fn ensure_queue_capacity(&self) {
        if self.compilation_queue.base.is_null() {
            self.m().compilation_queue = self.isolate.global_handles().create(
                self.isolate.factory().new_weak_fixed_array(Self::INITIAL_QUEUE_SIZE, AllocationType::Old).deref(),
            );
            return;
        }
        if self.last_index >= *Ptr::to(&mut self.compilation_queue.ulength()).value_move() {
            let new_queue = self
                .isolate
                .factory()
                .copy_weak_fixed_array_and_grow(DirectHandle::from_handle(self.compilation_queue), self.last_index);
            GlobalHandles::destroy_with_location(self.compilation_queue.base.location());
            self.m().compilation_queue = self.isolate.global_handles().create(new_queue.deref());
        }
    }

    /// Compiles the current batch.
    pub unsafe fn compile_batch(&self, function: DirectHandle<JSFunction>) {
        let mut is_compiled_scope = function.shared().is_compiled_scope_isolate(self.isolate);
        Compiler::compile_baseline(self.isolate, function, ClearExceptionFlag::CLEAR_EXCEPTION, is_compiled_scope.p());
        let mut i: u32 = 0;
        while i < self.last_index {
            let maybe_sfi = self.compilation_queue.get(i);
            self.maybe_compile_function(maybe_sfi);
            self.compilation_queue.set_value(
                i,
                TaggedUnion::from_tagged_cleared_weak_value(CLEARED_WEAK_VALUE),
                DEFAULT_MODE,
            );
            i += 1;
        }
        self.clear_batch();
    }

    /// Compiles the current batch concurrently.
    pub unsafe fn compile_batch_concurrent(&self, shared: Tagged<SharedFunctionInfo>) {
        self.enqueue(<DirectHandle<SharedFunctionInfo>>::with_object(shared, self.isolate));
        self.concurrent_compiler.compile_batch(self.compilation_queue, self.last_index as i32);
        self.clear_batch();
    }

    /// Returns true if the current batch exceeds the threshold and should be
    /// compiled.
    pub unsafe fn should_compile_batch(&self, shared: Tagged<SharedFunctionInfo>) -> bool {
        // Early return if the function is compiled with baseline already or it is not
        // suitable for baseline compilation.
        if shared.has_baseline_code() {
            return false;
        }
        // If we're already compiling this function, return.
        if shared.is_sparkplug_compiling() {
            return false;
        }
        if !can_compile_with_baseline(self.isolate, shared) {
            return false;
        }
        let mut estimated_size = CheckedNumeric::<i32>::new();
        estimated_size = BaselineCompiler::estimate_instruction_size(shared.get_bytecode_array_isolate(self.isolate));
        let raw_estimated_size = estimated_size.value_or_default(MAX_INT).to_value();
        let new_size = CheckedNumeric::from_value(self.estimated_instruction_size);
        new_size.add_assign(raw_estimated_size);
        self.m().estimated_instruction_size = new_size.value_or_default(MAX_INT).to_value();
        if V8_FLAGS.trace_baseline_batch_compilation.to_value() {
            rt::scoped!(CodeTracerScope, trace_scope = CodeTracerScope::new(self.isolate.get_code_tracer()));
            printf_io_file(
                trace_scope.file(),
                c"[Baseline batch compilation] Enqueued SFI %s".p(),
                rt::va!(rt::scoped(shared.debug_name_c_str()).0.get()),
            );
            printf_io_file(
                trace_scope.file(),
                c" with estimated size %d (current budget: %d/%d)\n".p(),
                rt::va!(
                    raw_estimated_size,
                    self.estimated_instruction_size,
                    V8_FLAGS.baseline_batch_compilation_threshold.value()
                ),
            );
        }
        if self.estimated_instruction_size >= V8_FLAGS.baseline_batch_compilation_threshold.to_value() {
            if V8_FLAGS.trace_baseline_batch_compilation.to_value() {
                rt::scoped!(CodeTracerScope, trace_scope = CodeTracerScope::new(self.isolate.get_code_tracer()));
                printf_io_file(
                    trace_scope.file(),
                    c"[Baseline batch compilation] Compiling current batch of %d functions\n".p(),
                    rt::va!(self.last_index.wrapping_add(1)),
                );
            }
            return true;
        }
        false
    }

    /// Tries to compile |maybe_sfi|. Returns false if compilation was not possible
    /// (e.g. bytecode was fushed, weak handle no longer valid, ...).
    pub unsafe fn maybe_compile_function(
        &self,
        maybe_sfi: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        let mut heapobj = TaggedHeapObject::new();
        // Skip functions where the weak reference is no longer valid.
        if !maybe_sfi.get_heap_object_if_weak_weak(heapobj.p()) {
            return false;
        }
        let shared = handle::<_, Handle_2<SharedFunctionInfo>>(
            cast::<SharedFunctionInfo, HeapObject, _, Tagged<SharedFunctionInfo>>(heapobj),
            self.isolate,
        );
        // Skip functions where the bytecode has been flushed.
        if !shared.is_compiled() {
            return false;
        }
        let mut is_compiled_scope = shared.is_compiled_scope_isolate(self.isolate);
        Compiler::compile_shared_with_baseline(
            self.isolate,
            shared,
            ClearExceptionFlag::CLEAR_EXCEPTION,
            is_compiled_scope.p(),
        )
    }

    /// Resets the current batch.
    pub unsafe fn clear_batch(&self) {
        self.m().estimated_instruction_size = 0;
        self.m().last_index = 0;
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/baseline/baseline_batch_compiler.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
