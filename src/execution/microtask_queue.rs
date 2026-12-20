// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/microtask-queue.cc, src/execution/microtask-queue.h

use crate::include::cppgc::allocation::MakeGarbageCollected_MicrotaskQueue;
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_data::Data;
use crate::include::v8_function::Function;
use crate::include::v8_isolate::Isolate_SuppressMicrotaskExecutionScope;
use crate::include::v8_local_handle::Local;
use crate::include::v8_microtask::{MicrotasksPolicy, microtasks_policy};
use crate::include::v8_microtask_queue::MicrotasksScope;
use crate::include::v8_platform::TracingController_vtable;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::find::find___wrap_iter_pair_fn_void_ptr_ptr;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::__optional::optional::{
    __Cr___optional_destruct_base_85709, __Cr_optional_695cf, __optional_move_base_MicrotasksScope_0,
    __optional_move_base_vector_pair_fn_void_ptr_0, __optional_storage_base_vector_pair_fn_void_ptr,
};
use crate::lib::__utility::pair::__Cr_pair_fn_void_ptr_77475;
use crate::lib::__vector::vector::__Cr_vector_pair_fn_void_ptr_13e9a;
use crate::src::api::api::Utils;
use crate::src::base::atomicops::{Acquire_Load_isize, Relaxed_Load_i8, Release_Store_isize};
use crate::src::common::globals::allocation_type;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::handles::handle_scope_implementer::HandleScopeImplementer_EnteredContextRewindScope;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::heap::Heap;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
    internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::heap_object::{
    IsAsyncResumeTask_Tagged_HeapObject, IsCallableTask, IsJSBoundFunction, IsJSFunction, IsJSGeneratorObject,
    IsPromiseReactionJobTask_Tagged_HeapObject, IsScript_Tagged_HeapObject,
};
use crate::src::objects::js_function::{JSBoundFunction, JSFunction};
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::microtask::{AsyncResumeTask, CallableTask, CallbackTask, Microtask};
use crate::src::objects::objects::Object;
use crate::src::objects::promise::PromiseReactionJobTask;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::visitors::{RootVisitor, RootVisitor_vtable, root};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::tracing::trace_event::{
    TraceEventHelper, kEnabledForEventCallback_CategoryGroupEnabledFlags,
    kEnabledForRecording_CategoryGroupEnabledFlags,
};
use rt::offset_of;

pub static MicrotaskQueue_kRingBufferOffset: rt::Const<usize> =
    rt::Const::new(offset_of!(MicrotaskQueue, ring_buffer_));

pub static MicrotaskQueue_kCapacityOffset: rt::Const<usize> = rt::Const::new(offset_of!(MicrotaskQueue, capacity_));

pub static MicrotaskQueue_kSizeOffset: rt::Const<usize> = rt::Const::new(offset_of!(MicrotaskQueue, size_));

pub static MicrotaskQueue_kStartOffset: rt::Const<usize> = rt::Const::new(offset_of!(MicrotaskQueue, start_));

pub static MicrotaskQueue_kFinishedMicrotaskCountOffset: rt::Const<usize> =
    rt::Const::new(offset_of!(MicrotaskQueue, finished_microtask_count_));

pub static MicrotaskQueue_kMinimumCapacity: rt::Const<isize> = rt::Const::new(8);

impl MicrotaskQueue {
    pub unsafe fn SetUpDefaultMicrotaskQueue(isolate: *mut Isolate) {
        let handle = CppHeap::GetAllocationHandle(Heap::cpp_heap(Isolate::heap(isolate)));
        let microtask_queue = MakeGarbageCollected_MicrotaskQueue(handle);
        Isolate::RegisterMicrotaskQueue(isolate, microtask_queue);
        Isolate::set_default_microtask_queue(isolate, microtask_queue);
    }

    pub unsafe fn New(isolate: *mut Isolate) -> *mut Self {
        let handle = CppHeap::GetAllocationHandle(Heap::cpp_heap(Isolate::heap(isolate)));
        let microtask_queue = MakeGarbageCollected_MicrotaskQueue(handle);
        Isolate::RegisterMicrotaskQueue(isolate, microtask_queue);
        microtask_queue
    }

    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut crate::include::v8_microtask_queue::MicrotaskQueue) =
            crate::include::v8_microtask_queue::MicrotaskQueue::new();
        (*this).base.base.vptr = &raw const MicrotaskQueue_VTABLE.0.0.slots as *const rt::Table;
        (*this).size_ = 0;
        (*this).capacity_ = 0;
        (*this).start_ = 0;
        (*this).ring_buffer_ = std::ptr::null_mut::<usize>();
        (*this).finished_microtask_count_ = 0;
        (*this).microtasks_depth_ = 0;
        (*this).microtasks_suppressions_ = 0;
        (*this).microtasks_policy_ = microtasks_policy::kAuto;
        (*this).is_running_microtasks_ = false;
        (*this).is_running_completed_callbacks_ = false;
        (*this).microtasks_completed_callbacks_ = __Cr_vector_pair_fn_void_ptr_13e9a::new();
        (*this).microtasks_completed_callbacks_cow_ = __Cr_optional_695cf::<
            __Cr_vector_pair_fn_void_ptr_13e9a,
            __optional_move_base_vector_pair_fn_void_ptr_0,
        >::__Cr_new_5e35f();
    }

    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).ring_buffer_.is_null() {
            rt::operator_delete((*this).ring_buffer_ as *mut rt::c_void);
        }
        __Cr_optional_695cf::<__Cr_vector_pair_fn_void_ptr_13e9a, __optional_move_base_vector_pair_fn_void_ptr_0>::__Cr_dtor_baffd(&raw mut (*this).microtasks_completed_callbacks_cow_);
        __Cr_vector_pair_fn_void_ptr_13e9a::__Cr_dtor_6810b(&raw mut (*this).microtasks_completed_callbacks_);
        crate::include::v8_microtask_queue::MicrotaskQueue::dtor(
            this as *mut crate::include::v8_microtask_queue::MicrotaskQueue,
        );
    }

    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {}

    /// Uses raw Address values because it's called via ExternalReference.
    /// {raw_microtask} is a tagged Microtask pointer.
    /// Returns Smi::kZero due to CallCFunction.
    pub unsafe fn CallEnqueueMicrotask(
        isolate: *mut Isolate,
        microtask_queue_pointer: isize,
        raw_microtask: usize,
    ) -> usize {
        let microtask = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Microtask>(
            Tagged_Object::new_usize(raw_microtask),
            SourceLocation::CurrentIfDebug(),
        );
        Self::EnqueueMicrotask(microtask_queue_pointer as usize as *mut Self, microtask);
        Smi::zero().base.ptr()
    }

    /// v8::MicrotaskQueue implementations.
    pub unsafe fn EnqueueMicrotask_Isolate_ptr_Local_Function(
        this: *mut Self,
        v8_isolate: *mut crate::include::v8_isolate::Isolate,
        function: Local<Function>,
    ) {
        let isolate = v8_isolate as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let microtask = Factory::NewCallableTask(
            Isolate::factory(isolate),
            Utils::OpenDirectHandle_Function_ptr(Local::<Function>::op_deref(&raw const function), false),
            DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate)),
        );
        Self::EnqueueMicrotask(
            this,
            internal_Tagged_c3d49::<Microtask, Tagged_HeapObject>::internal_new_T_768_2b277::<CallableTask>(
                microtask.internal_op_deref_const_6bcd5(),
            ),
        );
    }

    pub unsafe fn EnqueueMicrotask_Isolate_ptr_fn_void_ptr(
        this: *mut Self,
        v8_isolate: *mut crate::include::v8_isolate::Isolate,
        callback: Option<unsafe fn(*mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        let isolate = v8_isolate as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let microtask = Factory::NewCallbackTask(
            Isolate::factory(isolate),
            DirectHandle::<Foreign>::internal_new_T_674_f08ef(Factory::NewForeign::<83>(
                Isolate::factory(isolate),
                rt::fn_address(callback),
                allocation_type::kYoung,
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Foreign>(Factory::NewForeign::<84>(
                Isolate::factory(isolate),
                data as usize,
                allocation_type::kYoung,
            )),
        );
        Self::EnqueueMicrotask(
            this,
            internal_Tagged_c3d49::<Microtask, Tagged_HeapObject>::internal_new_T_768_2b277::<CallbackTask>(
                microtask.internal_op_deref_const_6bcd5(),
            ),
        );
    }

    pub unsafe fn EnqueueMicrotask_Isolate_ptr_fn_Local_Data(
        this: *mut Self,
        v8_isolate: *mut crate::include::v8_isolate::Isolate,
        callback: Option<unsafe fn(usize)>,
        data: Local<Data>,
    ) {
        let isolate = v8_isolate as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let microtask = Factory::NewCallbackTask(
            Isolate::factory(isolate),
            DirectHandle::<Foreign>::internal_new_T_674_f08ef(Factory::NewForeign::<83>(
                Isolate::factory(isolate),
                rt::fn_address(callback),
                allocation_type::kYoung,
            )),
            Utils::OpenDirectHandle_Data_ptr(Local::<Data>::op_deref(&raw const data), false),
        );
        Self::EnqueueMicrotask(
            this,
            internal_Tagged_c3d49::<Microtask, Tagged_HeapObject>::internal_new_T_768_2b277::<CallbackTask>(
                microtask.internal_op_deref_const_6bcd5(),
            ),
        );
    }

    pub unsafe fn EnqueueMicrotask(this: *mut Self, microtask: internal_Tagged_c3d49<Microtask, Tagged_HeapObject>) {
        if (*this).size_ == (*this).capacity_ {
            // Keep the capacity of |ring_buffer_| power of 2, so that the JIT
            // implementation can calculate the modulo easily.
            let new_capacity = (*MicrotaskQueue_kMinimumCapacity.p()).max((*this).capacity_ << 1);
            Self::ResizeBuffer(this, new_capacity);
        }
        *(*this).ring_buffer_.offset(rt::rem((*this).start_.wrapping_add((*this).size_), (*this).capacity_)) =
            microtask.base.base.ptr();
        (*this).size_ = (*this).size_.wrapping_add(1);
    }

    pub unsafe fn ShouldPerformCheckpoint(
        this: *const Self,
        v8_isolate: *mut crate::include::v8_isolate::Isolate,
    ) -> bool {
        let isolate = v8_isolate as *mut Isolate;
        !Self::IsRunningMicrotasks(this)
            && Self::GetMicrotasksScopeDepth(this) == 0
            && !Self::HasMicrotasksSuppressions(this)
            && Isolate::is_javascript_execution_allowed(isolate)
    }

    pub unsafe fn PerformCheckpointInternal(this: *mut Self, mut v8_isolate: *mut crate::include::v8_isolate::Isolate) {
        let isolate = v8_isolate as *mut Isolate;
        // Fast path: Checkpoints occur frequently when exiting script or microtask
        // scopes. If there are no microtasks to drain, no completion callbacks to
        // notify, and no kept objects from FinalizationRegistry / WeakRefs to clear,
        // we can bail out immediately and avoid artificial MicrotasksScope setup and
        // RunMicrotasks overhead.
        if Self::size(this) == 0
            && __Cr_vector_pair_fn_void_ptr_13e9a::empty(&raw const (*this).microtasks_completed_callbacks_)
            && Heap::weak_refs_keep_during_job(Isolate::heap(isolate))
                .base
                .op_eq::<1>(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
        {
            return;
        }
        let mut microtasks_scope =
            __Cr_optional_695cf::<MicrotasksScope, __optional_move_base_MicrotasksScope_0>::__Cr_new_5e35f();
        let _microtasks_scope = rt::guard(&raw mut microtasks_scope);
        if (*this).microtasks_policy_ == microtasks_policy::kScoped {
            // If we're using microtask scopes to schedule microtask execution, V8
            // API calls will check that there's always a microtask scope on the
            // stack. As the microtasks we're about to execute could invoke embedder
            // callbacks which then calls back into V8, we create an artificial
            // microtask scope here to avoid running into the CallDepthScope check.
            __Cr_optional_695cf::<MicrotasksScope, __optional_move_base_MicrotasksScope_0>::emplace_Isolate_ptr_ref_MicrotaskQueue_ptr_ref_Type_ref(&raw mut microtasks_scope, &raw mut v8_isolate, &mut { this }, &mut MicrotasksScope::kDoNotRunMicrotasks);
        }
        Self::RunMicrotasks(this, isolate);
        Isolate::ClearKeptObjects(isolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetIsRunningMicrotasks {
    pub flag_: *mut bool,
}

impl rt::Destroy for SetIsRunningMicrotasks {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetIsRunningMicrotasks) { SetIsRunningMicrotasks::dtor(this) }
}

impl SetIsRunningMicrotasks {
    #[inline]
    pub unsafe fn new(flag: *mut bool) -> Self {
        let this = Self { flag_: flag };
        *this.flag_ = true;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { *(*this).flag_ = false; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskAttribution {
    pub script_id: i32,
    pub start_pos: i32,
    pub end_pos: i32,
    pub func_name: unique_ptr_i8_array,
}

impl rt::Destroy for MicrotaskAttribution {
    #[inline(always)]
    unsafe fn destroy(this: *mut MicrotaskAttribution) { MicrotaskAttribution::dtor(this) }
}

impl MicrotaskAttribution {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { script_id: -1, start_pos: -1, end_pos: -1, func_name: unique_ptr_i8_array::__Cr_new_435_2f58f() }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_i8_array::__Cr_dtor_1d923(&raw mut (*this).func_name); }
}

pub unsafe fn ExtractMicrotaskAttribution(
    task: internal_Tagged_c3d49<Microtask, Tagged_HeapObject>,
) -> MicrotaskAttribution {
    let mut attr = MicrotaskAttribution::new();
    let _attr = rt::guard(&raw mut attr);
    let mut sfi = internal_Tagged_c3d49::<SharedFunctionInfo, Tagged_HeapObject>::new();
    if IsAsyncResumeTask_Tagged_HeapObject(task.base) {
        sfi = JSFunction::shared(
            JSGeneratorObject::function(
                AsyncResumeTask::generator(
                    internal_Cast_T_SourceLocation_520_d1ea1::<Microtask, AsyncResumeTask>(
                        task,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                )
                .op_arrow(),
            )
            .op_arrow(),
        );
    } else {
        let mut target = Tagged_Object::new();
        if IsCallableTask(task.base) {
            Tagged_Object::op_assign(
                &raw mut target,
                CallableTask::callable(
                    internal_Cast_T_SourceLocation_520_d1ea1::<Microtask, CallableTask>(
                        task,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                )
                .base
                .base,
            );
        } else if IsPromiseReactionJobTask_Tagged_HeapObject(task.base) {
            Tagged_Object::op_assign(
                &raw mut target,
                PromiseReactionJobTask::handler(
                    internal_Cast_T_SourceLocation_520_d1ea1::<Microtask, PromiseReactionJobTask>(
                        task,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                )
                .base
                .base,
            );
            if IsJSGeneratorObject(target) {
                sfi = JSFunction::shared(
                    JSGeneratorObject::function(
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSGeneratorObject>(
                            target,
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                    )
                    .op_arrow(),
                );
            }
        } else {
            core::mem::forget(_attr);
            return attr;
        }
        if sfi.base.is_null() {
            while IsJSBoundFunction(target) {
                Tagged_Object::op_assign(
                    &raw mut target,
                    JSBoundFunction::bound_target_function(
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSBoundFunction>(
                            target,
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                    )
                    .base
                    .base,
                );
            }
            if !IsJSFunction(target) {
                core::mem::forget(_attr);
                return attr;
            }
            sfi = JSFunction::shared(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
                    target,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            );
        }
    }
    unique_ptr_i8_array::__Cr_op_assign_T_2ad63(
        &raw mut attr.func_name,
        &mut rt::scoped(SharedFunctionInfo::DebugNameCStr(sfi.op_arrow())).0,
    );
    attr.start_pos = SharedFunctionInfo::StartPosition(sfi.op_arrow());
    attr.end_pos = SharedFunctionInfo::EndPosition(sfi.op_arrow());
    if IsScript_Tagged_HeapObject(SharedFunctionInfo::script(sfi.op_arrow())) {
        attr.script_id = Script::id(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                SharedFunctionInfo::script(sfi.op_arrow()),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        );
    }
    core::mem::forget(_attr);
    attr
}

impl MicrotaskQueue {
    /// Runs all queued Microtasks.
    /// Returns -1 if the execution is terminating, otherwise, returns the number
    /// of microtasks that ran in this round.
    pub unsafe fn RunMicrotasks(this: *mut Self, isolate: *mut Isolate) -> i32 {
        let _scope = rt::scoped(SetIsRunningMicrotasks::new(&raw mut (*this).is_running_microtasks_));
        rt::local!(suppress, Isolate_SuppressMicrotaskExecutionScope);
        Isolate_SuppressMicrotaskExecutionScope::ctor(
            suppress,
            isolate as *mut crate::include::v8_isolate::Isolate,
            this as *mut crate::include::v8_microtask_queue::MicrotaskQueue,
        );
        let _suppress = rt::guard(suppress);
        if Self::size(this) == 0 {
            Self::OnCompleted(this, isolate);
            return 0;
        }
        // We should not enter V8 if it's marked for termination.
        let base_count = (*this).finished_microtask_count_;
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let continuation_preserved_embedder_data = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            IsolateData::continuation_preserved_embedder_data(Isolate::isolate_data(isolate)),
            isolate,
        );
        IsolateData::set_continuation_preserved_embedder_data(
            Isolate::isolate_data(isolate),
            Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
            ),
        );
        let maybe_result: MaybeDirectHandle<Object>;
        let processed_microtask_count: i32;
        {
            let _rewind_scope = rt::scoped(HandleScopeImplementer_EnteredContextRewindScope::new(
                Isolate::handle_scope_implementer(isolate),
            ));
            let mut trace_event_unique_category_group_enabled270 =
                Acquire_Load_isize(MicrotaskQueue_RunMicrotasks_trace_event_unique_atomic270.p()) as usize as *const u8;
            if trace_event_unique_category_group_enabled270.is_null() {
                let this_1 = TraceEventHelper::GetTracingController();
                trace_event_unique_category_group_enabled270 = ((**(this_1 as *const *const TracingController_vtable))
                    .GetCategoryGroupEnabled)(
                    this_1,
                    c"disabled-by-default-devtools.v8-source-rundown".as_ptr(),
                );
                Release_Store_isize(
                    MicrotaskQueue_RunMicrotasks_trace_event_unique_atomic270.p(),
                    trace_event_unique_category_group_enabled270 as usize as isize,
                );
            }
            let trace_microtasks: bool = if (Relaxed_Load_i8(trace_event_unique_category_group_enabled270 as *const i8)
                as i32
                & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                    | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
                != 0
            {
                true
            } else {
                false
            };
            if trace_microtasks {
                let mut i: isize = 0;
                while i < (*this).size_ {
                    {
                        let raw_task =
                            *(*this).ring_buffer_.offset(rt::rem((*this).start_.wrapping_add(i), (*this).capacity_));
                        let mut parts =
                            ExtractMicrotaskAttribution(internal_Cast_Tagged_Object_SourceLocation_520_19179::<
                                Microtask,
                            >(
                                Tagged_Object::new_usize(raw_task),
                                SourceLocation::CurrentIfDebug(),
                            ));
                        let _parts = rt::guard(&raw mut parts);
                    }
                    i = i.wrapping_add(1);
                }
            }
            maybe_result = Execution::TryRunMicrotasks(isolate, this);
            processed_microtask_count = (*this).finished_microtask_count_.wrapping_sub(base_count) as i32;
        }
        IsolateData::set_continuation_preserved_embedder_data(
            Isolate::isolate_data(isolate),
            continuation_preserved_embedder_data.internal_op_deref_const_1a7e3(),
        );
        if Isolate::is_execution_terminating(isolate) {
            if !(*this).ring_buffer_.is_null() {
                rt::operator_delete((*this).ring_buffer_ as *mut rt::c_void);
            }
            (*this).ring_buffer_ = std::ptr::null_mut::<usize>();
            (*this).capacity_ = 0;
            (*this).size_ = 0;
            (*this).start_ = 0;
            Isolate::OnTerminationDuringRunMicrotasks(isolate);
            Self::OnCompleted(this, isolate);
            return -1;
        }
        Self::OnCompleted(this, isolate);
        processed_microtask_count
    }
}

pub static MicrotaskQueue_RunMicrotasks_trace_event_unique_atomic270: rt::Global<isize> = rt::Global::new(0);

impl MicrotaskQueue {
    /// Iterate all pending Microtasks in this queue as strong roots, so that
    /// builtins can update the queue directly without the write barrier.
    pub unsafe fn IterateMicrotasks(this: *mut Self, visitor: *mut RootVisitor) {
        if (*this).size_ != 0 {
            // Iterate pending Microtasks as root objects to avoid the write barrier for
            // all single Microtask. If this hurts the GC performance, use a FixedArray.
            ((**(visitor as *const *const RootVisitor_vtable)).VisitRootPointers)(
                visitor,
                root::kMicroTasks,
                std::ptr::null::<i8>(),
                rt::same_bytes(FullObjectSlot::new_usize_ptr((*this).ring_buffer_.offset((*this).start_))),
                rt::same_bytes(FullObjectSlot::new_usize_ptr(
                    (*this).ring_buffer_.offset((*this).start_.wrapping_add((*this).size_).min((*this).capacity_)),
                )),
            );
            ((**(visitor as *const *const RootVisitor_vtable)).VisitRootPointers)(
                visitor,
                root::kMicroTasks,
                std::ptr::null::<i8>(),
                rt::same_bytes(FullObjectSlot::new_usize_ptr((*this).ring_buffer_)),
                rt::same_bytes(FullObjectSlot::new_usize_ptr(
                    (*this)
                        .ring_buffer_
                        .offset((*this).start_.wrapping_add((*this).size_).wrapping_sub((*this).capacity_).max(0)),
                )),
            );
        }
        if (*this).capacity_ <= *MicrotaskQueue_kMinimumCapacity.p() {
            return;
        }
        let mut new_capacity = (*this).capacity_;
        while new_capacity > 2isize.wrapping_mul((*this).size_) {
            new_capacity >>= 1;
        }
        new_capacity = new_capacity.max(*MicrotaskQueue_kMinimumCapacity.p());
        if new_capacity < (*this).capacity_ {
            Self::ResizeBuffer(this, new_capacity);
        }
    }

    /// Clears the queue by discarding all queued Microtasks.
    pub unsafe fn ClearMicrotasks(this: *mut Self) {
        if !(*this).ring_buffer_.is_null() {
            rt::operator_delete((*this).ring_buffer_ as *mut rt::c_void);
        }
        (*this).ring_buffer_ = std::ptr::null_mut::<usize>();
        (*this).capacity_ = 0;
        (*this).size_ = 0;
        (*this).start_ = 0;
    }

    pub unsafe fn AddMicrotasksCompletedCallback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, *mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        let mut microtasks_completed_callbacks = &raw mut (*this).microtasks_completed_callbacks_;
        if (*this).is_running_completed_callbacks_ {
            if !__optional_storage_base_vector_pair_fn_void_ptr::__Cr_has_value_const_c7ad7(
                &raw const (*this).microtasks_completed_callbacks_cow_.base.base.base.base.base,
            ) {
                __Cr_optional_695cf::<__Cr_vector_pair_fn_void_ptr_13e9a, __optional_move_base_vector_pair_fn_void_ptr_0>::emplace_vector_pair_fn_void_ptr_ref_0(&raw mut (*this).microtasks_completed_callbacks_cow_, &raw mut (*this).microtasks_completed_callbacks_);
            }
            // Use the COW vector if we are iterating the callbacks right now.
            microtasks_completed_callbacks = __Cr_optional_695cf::<
                __Cr_vector_pair_fn_void_ptr_13e9a,
                __optional_move_base_vector_pair_fn_void_ptr_0,
            >::__Cr_value_cdb01(
                &raw mut (*this).microtasks_completed_callbacks_cow_
            );
        }
        let callback_with_data = __Cr_pair_fn_void_ptr_77475::__Cr_new_T_T_155_a811d(callback, data);
        let pos = find___wrap_iter_pair_fn_void_ptr_ptr::<
            unsafe fn(*mut crate::include::v8_isolate::Isolate, *mut rt::c_void),
        >(
            __Cr_vector_pair_fn_void_ptr_13e9a::begin(microtasks_completed_callbacks),
            __Cr_vector_pair_fn_void_ptr_13e9a::end(microtasks_completed_callbacks),
            &raw const callback_with_data,
        );
        if !__Cr_op_eq_T_T_bc68b::<__Cr_pair_fn_void_ptr_77475>(
            pos,
            __Cr_vector_pair_fn_void_ptr_13e9a::end(microtasks_completed_callbacks),
        ) {
            return;
        }
        __Cr_vector_pair_fn_void_ptr_13e9a::__Cr_push_back_T_7444b(microtasks_completed_callbacks, callback_with_data);
    }

    pub unsafe fn RemoveMicrotasksCompletedCallback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, *mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        let mut microtasks_completed_callbacks = &raw mut (*this).microtasks_completed_callbacks_;
        if (*this).is_running_completed_callbacks_ {
            if !__optional_storage_base_vector_pair_fn_void_ptr::__Cr_has_value_const_c7ad7(
                &raw const (*this).microtasks_completed_callbacks_cow_.base.base.base.base.base,
            ) {
                __Cr_optional_695cf::<__Cr_vector_pair_fn_void_ptr_13e9a, __optional_move_base_vector_pair_fn_void_ptr_0>::emplace_vector_pair_fn_void_ptr_ref_0(&raw mut (*this).microtasks_completed_callbacks_cow_, &raw mut (*this).microtasks_completed_callbacks_);
            }
            // Use the COW vector if we are iterating the callbacks right now.
            microtasks_completed_callbacks = __Cr_optional_695cf::<
                __Cr_vector_pair_fn_void_ptr_13e9a,
                __optional_move_base_vector_pair_fn_void_ptr_0,
            >::__Cr_value_cdb01(
                &raw mut (*this).microtasks_completed_callbacks_cow_
            );
        }
        let callback_with_data = __Cr_pair_fn_void_ptr_77475::__Cr_new_T_T_155_a811d(callback, data);
        let pos = find___wrap_iter_pair_fn_void_ptr_ptr::<
            unsafe fn(*mut crate::include::v8_isolate::Isolate, *mut rt::c_void),
        >(
            __Cr_vector_pair_fn_void_ptr_13e9a::begin(microtasks_completed_callbacks),
            __Cr_vector_pair_fn_void_ptr_13e9a::end(microtasks_completed_callbacks),
            &raw const callback_with_data,
        );
        if __Cr_op_eq_T_T_bc68b::<__Cr_pair_fn_void_ptr_77475>(
            pos,
            __Cr_vector_pair_fn_void_ptr_13e9a::end(microtasks_completed_callbacks),
        ) {
            return;
        }
        __Cr_vector_pair_fn_void_ptr_13e9a::__Cr_erase_T_56839(
            microtasks_completed_callbacks,
            __wrap_iter::<*const __Cr_pair_fn_void_ptr_77475>::new_T_56(pos),
        );
    }

    pub unsafe fn OnCompleted(this: *mut Self, isolate: *mut Isolate) {
        if __Cr_vector_pair_fn_void_ptr_13e9a::empty(&raw const (*this).microtasks_completed_callbacks_) {
            return;
        }
        (*this).is_running_completed_callbacks_ = true;
        for callback in rt::each(
            __Cr_vector_pair_fn_void_ptr_13e9a::begin(&raw mut (*this).microtasks_completed_callbacks_).__i_,
            __Cr_vector_pair_fn_void_ptr_13e9a::end(&raw mut (*this).microtasks_completed_callbacks_).__i_,
        ) {
            rt::known((*callback).first)(isolate as *mut crate::include::v8_isolate::Isolate, (*callback).second);
        }
        (*this).is_running_completed_callbacks_ = false;
        if __optional_storage_base_vector_pair_fn_void_ptr::__Cr_has_value_const_c7ad7(
            &raw const (*this).microtasks_completed_callbacks_cow_.base.base.base.base.base,
        ) {
            __Cr_vector_pair_fn_void_ptr_13e9a::__Cr_op_assign_T_3184f(&raw mut (*this).microtasks_completed_callbacks_, __Cr_optional_695cf::<__Cr_vector_pair_fn_void_ptr_13e9a, __optional_move_base_vector_pair_fn_void_ptr_0>::__Cr_value_cdb01(&raw mut (*this).microtasks_completed_callbacks_cow_));
            __Cr___optional_destruct_base_85709::<__Cr_vector_pair_fn_void_ptr_13e9a>::__Cr_reset_54809(
                &raw mut (*this).microtasks_completed_callbacks_cow_.base.base.base.base.base.base,
            );
        }
    }

    pub unsafe fn get(this: *const Self, index: isize) -> internal_Tagged_c3d49<Microtask, Tagged_HeapObject> {
        let microtask = Tagged_Object::new_usize(
            *(*this).ring_buffer_.offset(rt::rem(index.wrapping_add((*this).start_), (*this).capacity_)),
        );
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Microtask>(microtask, SourceLocation::CurrentIfDebug())
    }

    pub unsafe fn ResizeBuffer(this: *mut Self, new_capacity: isize) {
        let new_ring_buffer = rt::operator_new(rt::array_size::<usize>(new_capacity as usize, 0)) as *mut usize;
        let mut i: isize = 0;
        while i < (*this).size_ {
            *new_ring_buffer.offset(i) =
                *(*this).ring_buffer_.offset(rt::rem((*this).start_.wrapping_add(i), (*this).capacity_));
            i = i.wrapping_add(1);
        }
        if !(*this).ring_buffer_.is_null() {
            rt::operator_delete((*this).ring_buffer_ as *mut rt::c_void);
        }
        (*this).ring_buffer_ = new_ring_buffer;
        (*this).capacity_ = new_capacity;
        (*this).start_ = 0;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueue {
    pub base: crate::include::v8_microtask_queue::MicrotaskQueue,
    /// A ring buffer to hold Microtask instances.
    /// ring_buffer_[(start_ + i) % capacity_] contains |i|th Microtask for each
    /// |i| in [0, size_).
    pub size_: isize,
    pub capacity_: isize,
    pub start_: isize,
    pub ring_buffer_: *mut usize,
    /// The number of finished microtask.
    pub finished_microtask_count_: isize,
    pub microtasks_depth_: i32,
    pub microtasks_suppressions_: i32,
    pub microtasks_policy_: MicrotasksPolicy,
    pub is_running_microtasks_: bool,
    pub is_running_completed_callbacks_: bool,
    pub microtasks_completed_callbacks_: __Cr_vector_pair_fn_void_ptr_13e9a,
    pub microtasks_completed_callbacks_cow_:
        __Cr_optional_695cf<__Cr_vector_pair_fn_void_ptr_13e9a, __optional_move_base_vector_pair_fn_void_ptr_0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueue_vtable {
    pub destroy: unsafe fn(*mut MicrotaskQueue),
    pub delete: unsafe fn(*mut MicrotaskQueue),
    pub GetHumanReadableName: unsafe fn(*const MicrotaskQueue) -> *const i8,
    pub Trace: unsafe fn(*const MicrotaskQueue, *mut Visitor),
    pub EnqueueMicrotask: unsafe fn(*mut MicrotaskQueue, *mut crate::include::v8_isolate::Isolate, usize),
    pub EnqueueMicrotask_2: unsafe fn(
        *mut MicrotaskQueue,
        *mut crate::include::v8_isolate::Isolate,
        Option<unsafe fn(*mut rt::c_void)>,
        *mut rt::c_void,
    ),
    pub EnqueueMicrotask_3:
        unsafe fn(*mut MicrotaskQueue, *mut crate::include::v8_isolate::Isolate, Option<unsafe fn(usize)>, usize),
    pub AddMicrotasksCompletedCallback: unsafe fn(
        *mut MicrotaskQueue,
        Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, *mut rt::c_void)>,
        *mut rt::c_void,
    ),
    pub RemoveMicrotasksCompletedCallback: unsafe fn(
        *mut MicrotaskQueue,
        Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, *mut rt::c_void)>,
        *mut rt::c_void,
    ),
    pub PerformCheckpoint: unsafe fn(*mut MicrotaskQueue, *mut crate::include::v8_isolate::Isolate),
    pub IsRunningMicrotasks: unsafe fn(*const MicrotaskQueue) -> bool,
    pub GetMicrotasksScopeDepth: unsafe fn(*const MicrotaskQueue) -> i32,
    pub SetMicrotasksPolicy: unsafe fn(*mut MicrotaskQueue, MicrotasksPolicy),
    pub GetMicrotasksPolicy: unsafe fn(*const MicrotaskQueue) -> MicrotasksPolicy,
}

pub static MicrotaskQueue_VTABLE: rt::Const<(rt::VTable<MicrotaskQueue_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MicrotaskQueue_vtable {
        destroy: MicrotaskQueue::dtor,
        delete: |p0| unsafe {
            MicrotaskQueue::dtor(p0);
            GarbageCollected::<crate::include::v8_microtask_queue::MicrotaskQueue>::op_delete(p0 as *mut rt::c_void);
        },
        GetHumanReadableName: MicrotaskQueue::GetHumanReadableName,
        Trace: MicrotaskQueue::Trace,
        EnqueueMicrotask: |p0, p1, p2| unsafe {
            MicrotaskQueue::EnqueueMicrotask_Isolate_ptr_Local_Function(p0, p1, rt::same_bytes(p2))
        },
        EnqueueMicrotask_2: MicrotaskQueue::EnqueueMicrotask_Isolate_ptr_fn_void_ptr,
        EnqueueMicrotask_3: |p0, p1, p2, p3| unsafe {
            MicrotaskQueue::EnqueueMicrotask_Isolate_ptr_fn_Local_Data(p0, p1, p2, rt::same_bytes(p3))
        },
        AddMicrotasksCompletedCallback: MicrotaskQueue::AddMicrotasksCompletedCallback,
        RemoveMicrotasksCompletedCallback: MicrotaskQueue::RemoveMicrotasksCompletedCallback,
        PerformCheckpoint: MicrotaskQueue::PerformCheckpoint,
        IsRunningMicrotasks: MicrotaskQueue::IsRunningMicrotasks,
        GetMicrotasksScopeDepth: MicrotaskQueue::GetMicrotasksScopeDepth,
        SetMicrotasksPolicy: MicrotaskQueue::SetMicrotasksPolicy,
        GetMicrotasksPolicy: MicrotaskQueue::GetMicrotasksPolicy,
    },
},));

impl MicrotaskQueue {
    #[inline]
    pub unsafe fn GetHumanReadableName(this: *const Self) -> *const i8 { c"MicrotaskQueue".as_ptr() }

    #[inline]
    pub unsafe fn PerformCheckpoint(this: *mut Self, isolate: *mut crate::include::v8_isolate::Isolate) {
        if !Self::ShouldPerformCheckpoint(this, isolate) {
            return;
        }
        Self::PerformCheckpointInternal(this, isolate);
    }

    #[inline]
    pub unsafe fn IsRunningMicrotasks(this: *const Self) -> bool { (*this).is_running_microtasks_ }

    /// Microtasks scope depth represents nested scopes controlling microtasks
    /// invocation, which happens when depth reaches zero.
    #[inline]
    pub unsafe fn IncrementMicrotasksScopeDepth(this: *mut Self) {
        (*this).microtasks_depth_ = (*this).microtasks_depth_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn DecrementMicrotasksScopeDepth(this: *mut Self) {
        (*this).microtasks_depth_ = (*this).microtasks_depth_.wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn GetMicrotasksScopeDepth(this: *const Self) -> i32 { (*this).microtasks_depth_ }

    /// Possibly nested microtasks suppression scopes prevent microtasks
    /// from running.
    #[inline]
    pub unsafe fn IncrementMicrotasksSuppressions(this: *mut Self) {
        (*this).microtasks_suppressions_ = (*this).microtasks_suppressions_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn DecrementMicrotasksSuppressions(this: *mut Self) {
        (*this).microtasks_suppressions_ = (*this).microtasks_suppressions_.wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn HasMicrotasksSuppressions(this: *const Self) -> bool { (*this).microtasks_suppressions_ != 0 }

    #[inline]
    pub unsafe fn set_microtasks_policy(this: *mut Self, microtasks_policy: MicrotasksPolicy) {
        (*this).microtasks_policy_ = microtasks_policy;
    }

    #[inline]
    pub unsafe fn microtasks_policy(this: *const Self) -> MicrotasksPolicy { (*this).microtasks_policy_ }

    /// v8::MicrotaskQueue implementation of the above.
    #[inline]
    pub unsafe fn SetMicrotasksPolicy(this: *mut Self, policy: MicrotasksPolicy) {
        Self::set_microtasks_policy(this, policy);
    }

    #[inline]
    pub unsafe fn GetMicrotasksPolicy(this: *const Self) -> MicrotasksPolicy { Self::microtasks_policy(this) }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> isize { (*this).capacity_ }

    #[inline]
    pub unsafe fn size(this: *const Self) -> isize { (*this).size_ }

    #[inline]
    pub unsafe fn start(this: *const Self) -> isize { (*this).start_ }
}
