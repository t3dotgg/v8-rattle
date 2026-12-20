// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/baseline/baseline-batch-compiler.cc, src/baseline/baseline-batch-compiler.h

use crate::include::v8_platform::{
    JobDelegate, JobDelegate_vtable, JobHandle_vtable, JobTask, Platform, TaskPriority, task_priority,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::source_location::{__Cr_source_location___impl_value_58c53, source_location};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::src::base::numerics::checked_math::CheckedNumeric_i32;
use crate::src::base::platform::elapsed_timer::ScopedTimer;
use crate::src::base::platform::platform::{Stack, Stack_PreventNonDefaultParameters};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::baseline::baseline::CanCompileWithBaseline;
use crate::src::baseline::baseline_compiler::BaselineCompiler;
use crate::src::codegen::compiler::Compiler;
use crate::src::common::globals::{allocation_type, kMaxInt, kReleaseStore, thread_kind};
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_JobTask_1a2db, make_unique_2b0c, make_unique_59a0, make_unique_JobDispatcher_9731,
    unique_ptr_BaselineBatchCompilerJob, unique_ptr_ConcurrentBaselineCompiler, unique_ptr_JobHandle,
    unique_ptr_PersistentHandles,
};
use crate::src::copies::lib::__vector::vector::vector_BaselineCompilerTask;
use crate::src::diagnostics::code_tracer::CodeTracer_Scope;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{
    DirectHandle_AbstractCode, DirectHandle_FeedbackVector, DirectHandle_JSFunction, DirectHandle_SharedFunctionInfo,
    DirectHandle_WeakFixedArray, HandleScope, Handle_BytecodeArray, Handle_Code, Handle_SharedFunctionInfo,
    Handle_WeakFixedArray, direct_handle_Script_Tagged_Script_Isolate_ptr_140, handle_SharedFunctionInfo,
};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::maybe_handles::MaybeHandle_Code;
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::init::v8::V8;
use crate::src::logging::code_events::log_event_listener_code_tag;
use crate::src::objects::casting::{Cast_AbstractCode_Code_Handle, Cast_Script_HeapObject_Tagged, Cast_d483};
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::fixed_array::TaggedArrayBase_WeakFixedArray_MaybeObject;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::IsScript_Tagged_HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::maybe_object::kClearedWeakValue;
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{
    MakeWeak_SharedFunctionInfo, Tagged_HeapObject, Tagged_MaybeObject, Tagged_SharedFunctionInfo,
};
use crate::src::objects::tagged_impl::{Print_1_usize, ShortPrint_1_usize};
use crate::src::utils::locked_queue::LockedQueue_bf67;
use crate::src::utils::ostreams::OFStream;
use crate::src::utils::utils::PrintF__IO_FILE_ptr;

pub unsafe fn CanCompileWithConcurrentBaseline(shared: Tagged_SharedFunctionInfo, isolate: *mut Isolate) -> bool {
    !SharedFunctionInfo::HasBaselineCode(shared.op_arrow()) && CanCompileWithBaseline(isolate, shared)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompilerTask {
    pub shared_function_info_: Handle_SharedFunctionInfo,
    pub bytecode_: Handle_BytecodeArray,
    pub maybe_code_: MaybeHandle_Code,
    pub time_taken_: TimeDelta,
}

impl BaselineCompilerTask {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, handles: *mut PersistentHandles, sfi: Tagged_SharedFunctionInfo) -> Self {
        let this = Self {
            shared_function_info_: PersistentHandles::NewHandle_SharedFunctionInfo_Tagged_SharedFunctionInfo(
                handles, sfi,
            ),
            bytecode_: PersistentHandles::NewHandle_BytecodeArray(
                handles,
                SharedFunctionInfo::GetBytecodeArray_Isolate(sfi.op_arrow(), isolate),
            ),
            maybe_code_: MaybeHandle_Code::new(),
            time_taken_: TimeDelta::new(),
        };
        SharedFunctionInfo::set_is_sparkplug_compiling(this.shared_function_info_.op_arrow().op_arrow(), true);
        this
    }

    // Executed in the background thread.
    #[inline]
    pub unsafe fn Compile(this: *mut Self, local_isolate: *mut LocalIsolate) {
        let _timer = rt::scoped(ScopedTimer::new(if (*v8_flags.p()).log_function_events.to_bool() {
            &raw mut (*this).time_taken_
        } else {
            std::ptr::null_mut::<TimeDelta>()
        }));
        rt::large!(compiler, BaselineCompiler);
        BaselineCompiler::ctor(compiler, local_isolate, (*this).shared_function_info_, (*this).bytecode_);
        let _compiler = rt::guard(compiler);
        BaselineCompiler::GenerateCode(compiler);
        (*this).maybe_code_ = LocalHeap::NewPersistentMaybeHandle_Code_MaybeHandle(
            LocalIsolate::heap(local_isolate),
            BaselineCompiler::Build(compiler),
        );
    }

    // Executed in the main thread.
    #[inline]
    pub unsafe fn Install(this: *mut Self, isolate: *mut Isolate) {
        SharedFunctionInfo::set_is_sparkplug_compiling((*this).shared_function_info_.op_arrow().op_arrow(), false);
        let mut code = Handle_Code::new();
        if !(*this).maybe_code_.ToHandle_Code(&raw mut code) {
            return;
        }
        if FlagValues::print_code.to_bool() {
            Print_1_usize(code.op_deref().base.base);
        }
        // Don't install the code if the bytecode has been flushed or has
        // already some baseline code installed.
        if !CanCompileWithConcurrentBaseline((*this).shared_function_info_.op_deref(), isolate) {
            return;
        }
        SharedFunctionInfo::set_baseline_code(
            (*this).shared_function_info_.op_arrow().op_arrow(),
            code.op_deref(),
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
        SharedFunctionInfo::set_age((*this).shared_function_info_.op_arrow().op_arrow(), 0);
        if (*v8_flags.p()).trace_baseline.to_bool() {
            let mut scope = CodeTracer_Scope::new(Isolate::GetCodeTracer(isolate));
            let _scope = rt::guard(&raw mut scope);
            rt::large!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss = rt::guard(ss);
            op_shl_char_traits_i8_i8_ptr(
                (ss as *mut u8).add(16) as *mut ostream,
                c"[Concurrent Sparkplug Off Thread] Function ".as_ptr(),
            );
            ShortPrint_1_usize(
                (*this).shared_function_info_.op_deref().base.base,
                (ss as *mut u8).add(16) as *mut ostream,
            );
            op_shl_char_traits_i8_i8_ptr((ss as *mut u8).add(16) as *mut ostream, c" installed\n".as_ptr());
            rt::large!(os, OFStream);
            OFStream::ctor(os, CodeTracer_Scope::file(&raw const scope));
            let _os = rt::guard(os);
            {
                rt::temp!(t_1, string);
                stringstream::str__const(t_1.p(), ss);
                op_shl_i8_char_traits_i8_allocator_i8(os as *mut ostream, t_1.live())
            };
        }
        if IsScript_Tagged_HeapObject(SharedFunctionInfo::script((*this).shared_function_info_.op_arrow().op_arrow())) {
            Compiler::LogFunctionCompilation(
                isolate,
                log_event_listener_code_tag::kFunction,
                direct_handle_Script_Tagged_Script_Isolate_ptr_140(
                    Cast_Script_HeapObject_Tagged(
                        SharedFunctionInfo::script((*this).shared_function_info_.op_arrow().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                ),
                DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo((*this).shared_function_info_),
                DirectHandle_FeedbackVector::new(),
                DirectHandle_AbstractCode::new_AbstractCode(Cast_AbstractCode_Code_Handle(
                    code,
                    SourceLocation::CurrentIfDebug(),
                )),
                code_kind::BASELINE,
                TimeDelta::InMillisecondsF(&raw const (*this).time_taken_),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineBatchCompilerJob {
    pub tasks_: vector_BaselineCompilerTask,
    pub handles_: unique_ptr_PersistentHandles,
}

impl BaselineBatchCompilerJob {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_PersistentHandles::dtor(&raw mut (*this).handles_);
        vector_BaselineCompilerTask::dtor(&raw mut (*this).tasks_);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        mut isolate: *mut Isolate,
        task_queue: DirectHandle_WeakFixedArray,
        batch_size: i32,
    ) {
        (*this).tasks_ = vector_BaselineCompilerTask::new();
        (*this).handles_ = unique_ptr_PersistentHandles::new_98e8();
        unique_ptr_PersistentHandles::op_assign(
            &raw mut (*this).handles_,
            &mut rt::scoped(Isolate::NewPersistentHandles(isolate)).0,
        );
        vector_BaselineCompilerTask::reserve(&raw mut (*this).tasks_, batch_size as usize);
        for i in 0..batch_size {
            let maybe_sfi = TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                task_queue.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                i as u32,
            );
            // TODO(victorgomes): Do I need to clear the value?
            TaggedArrayBase_WeakFixedArray_MaybeObject::set(
                task_queue.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
                i as u32,
                Tagged_MaybeObject::new_ClearedWeakValue(kClearedWeakValue),
                TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
            );
            let mut obj = Tagged_HeapObject::new();
            // Skip functions where weak reference is no longer valid.
            if !maybe_sfi.base.GetHeapObjectIfWeak(&raw mut obj) {
                continue;
            }
            // Skip functions where the bytecode has been flushed.
            let mut shared = Cast_d483(obj, SourceLocation::CurrentIfDebug());
            if !CanCompileWithConcurrentBaseline(shared, isolate) {
                continue;
            }
            // Skip functions that are already being compiled.
            if SharedFunctionInfo::is_sparkplug_compiling(shared.op_arrow()) {
                continue;
            }
            vector_BaselineCompilerTask::emplace_back_Isolate_ptr_ref_2377(
                &raw mut (*this).tasks_,
                &raw mut isolate,
                &mut (*this).handles_.get(),
                &raw mut shared,
            );
        }
        if (*v8_flags.p()).trace_baseline.to_bool() {
            let mut scope = CodeTracer_Scope::new(Isolate::GetCodeTracer(isolate));
            let _scope = rt::guard(&raw mut scope);
            PrintF__IO_FILE_ptr(
                CodeTracer_Scope::file(&raw const scope),
                c"[Concurrent Sparkplug] compiling %zu functions\n".as_ptr(),
                rt::va!(vector_BaselineCompilerTask::size(&raw const (*this).tasks_)),
            );
        }
    }

    // Executed in the background thread.
    #[inline]
    pub unsafe fn Compile(this: *mut Self, local_isolate: *mut LocalIsolate) {
        LocalHeap::AttachPersistentHandles(
            LocalIsolate::heap(local_isolate),
            unique_ptr_PersistentHandles::new(&raw mut (*this).handles_),
        );
        for task in rt::each(
            vector_BaselineCompilerTask::begin(&raw mut (*this).tasks_).__i_,
            vector_BaselineCompilerTask::end(&raw mut (*this).tasks_).__i_,
        ) {
            BaselineCompilerTask::Compile(task, local_isolate);
        }
        // Get the handle back since we'd need them to install the code later.
        unique_ptr_PersistentHandles::op_assign(
            &raw mut (*this).handles_,
            &mut rt::scoped(LocalHeap::DetachPersistentHandles(LocalIsolate::heap(local_isolate))).0,
        );
    }

    // Executed in the main thread.
    #[inline]
    pub unsafe fn Install(this: *mut Self, isolate: *mut Isolate) {
        let _local_scope = rt::scoped(HandleScope::new(isolate));
        for task in rt::each(
            vector_BaselineCompilerTask::begin(&raw mut (*this).tasks_).__i_,
            vector_BaselineCompilerTask::end(&raw mut (*this).tasks_).__i_,
        ) {
            BaselineCompilerTask::Install(task, isolate);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentBaselineCompiler {
    pub isolate_: *mut Isolate,
    pub job_handle_: unique_ptr_JobHandle,
    pub incoming_queue_: LockedQueue_bf67,
    pub outgoing_queue_: LockedQueue_bf67,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentBaselineCompiler_JobDispatcher {
    pub base: JobTask,
    pub isolate_: *mut Isolate,
    pub incoming_queue_: *mut LockedQueue_bf67,
    pub outgoing_queue_: *mut LockedQueue_bf67,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentBaselineCompiler_JobDispatcher_vtable {
    pub destroy: unsafe fn(*mut ConcurrentBaselineCompiler_JobDispatcher),
    pub delete: unsafe fn(*mut ConcurrentBaselineCompiler_JobDispatcher),
    pub Run: unsafe fn(*mut ConcurrentBaselineCompiler_JobDispatcher, *mut JobDelegate),
    pub GetMaxConcurrency: unsafe fn(*const ConcurrentBaselineCompiler_JobDispatcher, usize) -> usize,
}

pub static ConcurrentBaselineCompiler_JobDispatcher_VTABLE: rt::Const<(
    rt::VTable<ConcurrentBaselineCompiler_JobDispatcher_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentBaselineCompiler_JobDispatcher_vtable {
        destroy: ConcurrentBaselineCompiler_JobDispatcher::dtor,
        delete: |p0| unsafe {
            ConcurrentBaselineCompiler_JobDispatcher::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: ConcurrentBaselineCompiler_JobDispatcher::Run,
        GetMaxConcurrency: ConcurrentBaselineCompiler_JobDispatcher::GetMaxConcurrency,
    },
},));

impl ConcurrentBaselineCompiler_JobDispatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JobTask::dtor(this as *mut JobTask); }

    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        incoming_queue: *mut LockedQueue_bf67,
        outcoming_queue: *mut LockedQueue_bf67,
    ) -> Self {
        let mut this = Self {
            base: JobTask::new(),
            isolate_: isolate,
            incoming_queue_: incoming_queue,
            outgoing_queue_: outcoming_queue,
        };
        this.base.vptr = &raw const ConcurrentBaselineCompiler_JobDispatcher_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, delegate: *mut JobDelegate) {
        rt::large!(local_isolate, LocalIsolate);
        LocalIsolate::ctor(
            local_isolate,
            (*this).isolate_,
            thread_kind::kBackground,
            Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
        );
        let _local_isolate = rt::guard(local_isolate);
        let _unparked_scope = rt::scoped(UnparkedScope::new_LocalIsolate_ptr(local_isolate));
        let mut handle_scope = rt::room!(LocalHandleScope);
        LocalHandleScope::ctor_LocalIsolate_ptr(&raw mut handle_scope, local_isolate);
        let _handle_scope = rt::guard(&raw mut handle_scope);
        while !LockedQueue_bf67::IsEmpty((*this).incoming_queue_)
            && !((**(delegate as *const *const JobDelegate_vtable)).ShouldYield)(delegate)
        {
            let mut job = unique_ptr_BaselineBatchCompilerJob::new_065c();
            let _job = rt::guard(&raw mut job);
            if !LockedQueue_bf67::Dequeue((*this).incoming_queue_, &raw mut job) {
                break;
            }
            BaselineBatchCompilerJob::Compile(job.op_arrow(), local_isolate);
            LockedQueue_bf67::Enqueue((*this).outgoing_queue_, unique_ptr_BaselineBatchCompilerJob::new(&raw mut job));
        }
        StackGuard::RequestInstallBaselineCode(Isolate::stack_guard((*this).isolate_));
    }

    #[inline]
    pub unsafe fn GetMaxConcurrency(this: *const Self, worker_count: usize) -> usize {
        let max_threads = (*v8_flags.p()).concurrent_sparkplug_max_threads.to_u32() as usize;
        let num_tasks: usize = LockedQueue_bf67::size((*this).incoming_queue_).wrapping_add(worker_count);
        if max_threads > 0 {
            return max_threads.min(num_tasks);
        }
        num_tasks
    }
}

impl ConcurrentBaselineCompiler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).job_handle_ =
            unique_ptr_JobHandle::new_default_delete_JobHandle_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        LockedQueue_bf67::ctor(&raw mut (*this).incoming_queue_);
        LockedQueue_bf67::ctor(&raw mut (*this).outgoing_queue_);
        if (*v8_flags.p()).concurrent_sparkplug.to_bool() {
            let priority: TaskPriority = if (*v8_flags.p()).concurrent_sparkplug_high_priority_threads.to_bool() {
                task_priority::kUserBlocking
            } else {
                task_priority::kUserVisible
            };
            unique_ptr_JobHandle::op_assign_unique_ptr_JobHandle_ref(
                &raw mut (*this).job_handle_,
                &mut rt::scoped(Platform::PostJob(
                    V8::GetCurrentPlatform(),
                    priority,
                    __Cr_unique_ptr_JobTask_1a2db::new_JobDispatcher_70e2(
                        &mut rt::scoped(make_unique_JobDispatcher_9731(
                            (*this).isolate_,
                            &raw mut (*this).incoming_queue_,
                            &raw mut (*this).outgoing_queue_,
                        ))
                        .0,
                    ),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_58c53.p() }),
                ))
                .0,
            );
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).job_handle_.to_bool() && {
            let this_1 = (*this).job_handle_.op_arrow();
            ((**(this_1 as *const *const JobHandle_vtable)).IsValid)(this_1)
        } {
            // Wait for the job handle to complete, so that we know the queue
            // pointers are safe.
            let this_2 = (*this).job_handle_.op_arrow();
            ((**(this_2 as *const *const JobHandle_vtable)).Cancel)(this_2);
        }
        LockedQueue_bf67::dtor(&raw mut (*this).outgoing_queue_);
        LockedQueue_bf67::dtor(&raw mut (*this).incoming_queue_);
        unique_ptr_JobHandle::dtor(&raw mut (*this).job_handle_);
    }

    #[inline]
    pub unsafe fn CompileBatch(this: *mut Self, task_queue: Handle_WeakFixedArray, batch_size: i32) {
        LockedQueue_bf67::Enqueue(
            &raw mut (*this).incoming_queue_,
            make_unique_59a0((*this).isolate_, task_queue, batch_size),
        );
        let this_1 = (*this).job_handle_.op_arrow();
        ((**(this_1 as *const *const JobHandle_vtable)).NotifyConcurrencyIncrease)(this_1);
    }

    #[inline]
    pub unsafe fn InstallBatch(this: *mut Self) {
        while !LockedQueue_bf67::IsEmpty(&raw const (*this).outgoing_queue_) {
            let mut job = unique_ptr_BaselineBatchCompilerJob::new_065c();
            let _job = rt::guard(&raw mut job);
            LockedQueue_bf67::Dequeue(&raw mut (*this).outgoing_queue_, &raw mut job);
            BaselineBatchCompilerJob::Install(job.op_arrow(), (*this).isolate_);
        }
    }
}

impl BaselineBatchCompiler {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).compilation_queue_ = Handle_WeakFixedArray::null();
        (*this).last_index_ = 0;
        (*this).estimated_instruction_size_ = 0;
        (*this).enabled_ = true;
        (*this).concurrent_compiler_ = unique_ptr_ConcurrentBaselineCompiler::new_283a();
        if (*v8_flags.p()).concurrent_sparkplug.to_bool() {
            unique_ptr_ConcurrentBaselineCompiler::op_assign(
                &raw mut (*this).concurrent_compiler_,
                &mut rt::scoped(make_unique_2b0c((*this).isolate_)).0,
            );
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).compilation_queue_.base.is_null() {
            GlobalHandles::Destroy((*this).compilation_queue_.base.location());
            (*this).compilation_queue_ = Handle_WeakFixedArray::null();
        }
        unique_ptr_ConcurrentBaselineCompiler::dtor(&raw mut (*this).concurrent_compiler_);
    }

    pub unsafe fn concurrent(this: *const Self) -> bool {
        (*v8_flags.p()).concurrent_sparkplug.to_bool() && !Isolate::EfficiencyModeEnabled((*this).isolate_)
    }

    pub unsafe fn EnqueueFunction(this: *mut Self, function: DirectHandle_JSFunction) {
        let shared = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
            JSFunction::shared(function.op_arrow().op_arrow().op_arrow()),
            (*this).isolate_,
        );
        // Immediately compile the function if batch compilation is disabled.
        if !Self::is_enabled(this) {
            let mut is_compiled_scope = SharedFunctionInfo::is_compiled_scope_Isolate(
                JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
                (*this).isolate_,
            );
            Compiler::CompileBaseline(
                (*this).isolate_,
                function,
                Compiler::CLEAR_EXCEPTION,
                &raw mut is_compiled_scope,
            );
            return;
        }
        if Self::ShouldCompileBatch(this, shared.op_deref()) {
            if Self::concurrent(this) {
                Self::CompileBatchConcurrent(this, shared.op_deref());
            } else {
                Self::CompileBatch(this, function);
            }
        } else {
            Self::Enqueue(this, shared);
        }
    }

    pub unsafe fn EnqueueSFI(this: *mut Self, shared: Tagged_SharedFunctionInfo) {
        if !(*v8_flags.p()).concurrent_sparkplug.to_bool() || !Self::is_enabled(this) {
            return;
        }
        if Self::ShouldCompileBatch(this, shared) {
            Self::CompileBatchConcurrent(this, shared);
        } else {
            Self::Enqueue(
                this,
                DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(shared, (*this).isolate_),
            );
        }
    }

    pub unsafe fn Enqueue(this: *mut Self, shared: DirectHandle_SharedFunctionInfo) {
        Self::EnsureQueueCapacity(this);
        TaggedArrayBase_WeakFixedArray_MaybeObject::set(
            (*this).compilation_queue_.op_arrow().op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
            {
                let v_1 = (*this).last_index_;
                (*this).last_index_ = v_1.wrapping_add(1);
                v_1
            },
            Tagged_MaybeObject::new_Weak_SharedFunctionInfo(MakeWeak_SharedFunctionInfo(shared.op_deref())),
            TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
        );
    }

    pub unsafe fn InstallBatch(this: *mut Self) {
        ConcurrentBaselineCompiler::InstallBatch((*this).concurrent_compiler_.op_arrow());
    }

    pub unsafe fn EnsureQueueCapacity(this: *mut Self) {
        if (*this).compilation_queue_.base.is_null() {
            (*this).compilation_queue_ = GlobalHandles::Create_WeakFixedArray(
                Isolate::global_handles((*this).isolate_),
                FactoryBase_Factory::NewWeakFixedArray(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                    Self::kInitialQueueSize,
                    allocation_type::kOld,
                )
                .op_deref(),
            );
            return;
        }
        if (*this).last_index_
            >= *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                &raw const (*(*this).compilation_queue_.op_arrow().op_arrow()).base.base,
            ))
        {
            let new_queue = Factory::CopyWeakFixedArrayAndGrow(
                Isolate::factory((*this).isolate_),
                DirectHandle_WeakFixedArray::new_WeakFixedArray((*this).compilation_queue_),
                (*this).last_index_,
            );
            GlobalHandles::Destroy((*this).compilation_queue_.base.location());
            (*this).compilation_queue_ =
                GlobalHandles::Create_WeakFixedArray(Isolate::global_handles((*this).isolate_), new_queue.op_deref());
        }
    }

    pub unsafe fn CompileBatch(this: *mut Self, function: DirectHandle_JSFunction) {
        let mut is_compiled_scope = SharedFunctionInfo::is_compiled_scope_Isolate(
            JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
            (*this).isolate_,
        );
        Compiler::CompileBaseline((*this).isolate_, function, Compiler::CLEAR_EXCEPTION, &raw mut is_compiled_scope);
        let mut i: u32 = 0;
        while i < (*this).last_index_ {
            let maybe_sfi = TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                (*this).compilation_queue_.op_arrow().op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                i,
            );
            Self::MaybeCompileFunction(this, maybe_sfi);
            TaggedArrayBase_WeakFixedArray_MaybeObject::set(
                (*this).compilation_queue_.op_arrow().op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
                i,
                Tagged_MaybeObject::new_ClearedWeakValue(kClearedWeakValue),
                TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
            );
            i = i.wrapping_add(1);
        }
        Self::ClearBatch(this);
    }

    pub unsafe fn CompileBatchConcurrent(this: *mut Self, shared: Tagged_SharedFunctionInfo) {
        Self::Enqueue(
            this,
            DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(shared, (*this).isolate_),
        );
        ConcurrentBaselineCompiler::CompileBatch(
            (*this).concurrent_compiler_.op_arrow(),
            (*this).compilation_queue_,
            (*this).last_index_ as i32,
        );
        Self::ClearBatch(this);
    }

    pub unsafe fn ShouldCompileBatch(this: *mut Self, shared: Tagged_SharedFunctionInfo) -> bool {
        // Early return if the function is compiled with baseline already or it is not
        // suitable for baseline compilation.
        if SharedFunctionInfo::HasBaselineCode(shared.op_arrow()) {
            return false;
        }
        // If we're already compiling this function, return.
        if SharedFunctionInfo::is_sparkplug_compiling(shared.op_arrow()) {
            return false;
        }
        if !CanCompileWithBaseline((*this).isolate_, shared) {
            return false;
        }
        let mut estimated_size = CheckedNumeric_i32::new();
        estimated_size = BaselineCompiler::EstimateInstructionSize(SharedFunctionInfo::GetBytecodeArray_Isolate(
            shared.op_arrow(),
            (*this).isolate_,
        ));
        let raw_estimated_size: i32 = estimated_size.ValueOrDefault_i32_i32(kMaxInt).to_i32_i32();
        let mut new_size = CheckedNumeric_i32::new_i32((*this).estimated_instruction_size_);
        CheckedNumeric_i32::op_add_assign_i32(&raw mut new_size, raw_estimated_size);
        (*this).estimated_instruction_size_ = new_size.ValueOrDefault_i32_i32(kMaxInt).to_i32_i32();
        if (*v8_flags.p()).trace_baseline_batch_compilation.to_bool() {
            let mut trace_scope = CodeTracer_Scope::new(Isolate::GetCodeTracer((*this).isolate_));
            let _trace_scope = rt::guard(&raw mut trace_scope);
            PrintF__IO_FILE_ptr(
                CodeTracer_Scope::file(&raw const trace_scope),
                c"[Baseline batch compilation] Enqueued SFI %s".as_ptr(),
                rt::va!(rt::scoped(SharedFunctionInfo::DebugNameCStr(shared.op_arrow())).0.get()),
            );
            PrintF__IO_FILE_ptr(
                CodeTracer_Scope::file(&raw const trace_scope),
                c" with estimated size %d (current budget: %d/%d)\n".as_ptr(),
                rt::va!(
                    raw_estimated_size,
                    (*this).estimated_instruction_size_,
                    (*v8_flags.p()).baseline_batch_compilation_threshold.value()
                ),
            );
        }
        if (*this).estimated_instruction_size_ >= (*v8_flags.p()).baseline_batch_compilation_threshold.to_i32() {
            if (*v8_flags.p()).trace_baseline_batch_compilation.to_bool() {
                let mut trace_scope = CodeTracer_Scope::new(Isolate::GetCodeTracer((*this).isolate_));
                let _trace_scope_2 = rt::guard(&raw mut trace_scope);
                PrintF__IO_FILE_ptr(
                    CodeTracer_Scope::file(&raw const trace_scope),
                    c"[Baseline batch compilation] Compiling current batch of %d functions\n".as_ptr(),
                    rt::va!((*this).last_index_.wrapping_add(1)),
                );
            }
            return true;
        }
        false
    }

    pub unsafe fn MaybeCompileFunction(this: *mut Self, maybe_sfi: Tagged_MaybeObject) -> bool {
        let mut heapobj = Tagged_HeapObject::new();
        // Skip functions where the weak reference is no longer valid.
        if !maybe_sfi.base.GetHeapObjectIfWeak(&raw mut heapobj) {
            return false;
        }
        let shared = handle_SharedFunctionInfo(Cast_d483(heapobj, SourceLocation::CurrentIfDebug()), (*this).isolate_);
        // Skip functions where the bytecode has been flushed.
        if !SharedFunctionInfo::is_compiled(shared.op_arrow().op_arrow()) {
            return false;
        }
        let mut is_compiled_scope =
            SharedFunctionInfo::is_compiled_scope_Isolate(shared.op_arrow().op_arrow(), (*this).isolate_);
        Compiler::CompileSharedWithBaseline(
            (*this).isolate_,
            shared,
            Compiler::CLEAR_EXCEPTION,
            &raw mut is_compiled_scope,
        )
    }

    pub unsafe fn ClearBatch(this: *mut Self) {
        (*this).estimated_instruction_size_ = 0;
        (*this).last_index_ = 0;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineBatchCompiler {
    pub isolate_: *mut Isolate,
    // Global handle to shared function infos enqueued for compilation in the
    // current batch.
    pub compilation_queue_: Handle_WeakFixedArray,
    // Last index set in compilation_queue_;
    pub last_index_: u32,
    // Estimated insturction size of current batch.
    pub estimated_instruction_size_: i32,
    // Flag indicating whether batch compilation is enabled.
    // Batch compilation can be dynamically disabled e.g. when creating snapshots.
    pub enabled_: bool,
    // Handle to the background compilation jobs.
    pub concurrent_compiler_: unique_ptr_ConcurrentBaselineCompiler,
}

impl BaselineBatchCompiler {
    pub const kInitialQueueSize: u32 = 32;

    #[inline]
    pub unsafe fn set_enabled(this: *mut Self, enabled: bool) { (*this).enabled_ = enabled; }

    #[inline]
    pub unsafe fn is_enabled(this: *mut Self) -> bool { (*this).enabled_ }
}
