// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/array-buffer-sweeper.cc, src/heap/array-buffer-sweeper.h

use crate::include::v8_external_memory_accounter::ExternalMemoryAccounter;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_platform::{JobDelegate, JobDelegate_vtable, JobHandle_vtable, JobTask, Platform, task_priority};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, __Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, atomic_usize};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_JobTask_1a2db, make_unique_T_712, unique_ptr_JobHandle, unique_ptr_SweepingState,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::exchange::exchange_isize_i32;
use crate::lib::source_location::{__Cr_source_location___impl_value_0019e, source_location};
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::common::globals::{ThreadKind, thread_kind};
use crate::src::copies::lib::__memory::unique_ptr::make_unique_SweepingState_0;
use crate::src::execution::isolate::SetCurrentIsolateScope;
use crate::src::flags::flags::v8_flags;
use crate::src::heap::gc_tracer::{GCTracer, GCTracer_Scope, GCTracer_Scope_ScopeId};
use crate::src::heap::heap::Heap;
use crate::src::heap::sweeper::Sweeper_LocalSweeper;
use crate::src::init::v8::V8;
use crate::src::objects::js_array_buffer::{
    ArrayBufferExtension, ArrayBufferExtension_AccountingState, ArrayBufferExtension_Age, array_buffer_extension_age,
};
use crate::src::sandbox::external_pointer_table::ExternalPointerTable_ManagedResource;
use crate::src::utils::allocation::Malloced;

impl ArrayBufferList {
    pub unsafe fn Append_ArrayBufferExtension_ptr(this: *mut Self, mut extension: *mut ArrayBufferExtension) -> usize {
        if (*this).head_.is_null() {
            (*this).tail_ = extension;
            (*this).head_ = (*this).tail_;
        } else {
            ArrayBufferExtension::set_next((*this).tail_, extension);
            (*this).tail_ = extension;
        }
        let accounting_length = ArrayBufferList_Append_Lambda::call(&ArrayBufferList_Append_Lambda {
            this_: this,
            extension: &raw mut extension,
        });
        // On 32-bit this addition can overflow. This is okay because it changes at
        // most GC scheduling and the counter will be re-computed from scratch in the
        // next GC cycle.
        (*this).bytes_ = (*this).bytes_.wrapping_add(accounting_length);
        ArrayBufferExtension::set_next(extension, std::ptr::null_mut::<ArrayBufferExtension>());
        accounting_length
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferList_Append_Lambda {
    pub this_: *mut ArrayBufferList,
    pub extension: *mut *mut ArrayBufferExtension,
}

impl ArrayBufferList_Append_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        if (*(*this).this_).age_ == array_buffer_extension_age::kOld {
            ArrayBufferExtension::SetOld(*(*this).extension).accounting_length()
        } else {
            ArrayBufferExtension::SetYoung(*(*this).extension).accounting_length()
        }
    }
}

impl ArrayBufferList {
    pub unsafe fn Append(this: *mut Self, list: *mut Self) {
        if (*this).head_.is_null() {
            (*this).head_ = (*list).head_;
            (*this).tail_ = (*list).tail_;
        } else if !(*list).head_.is_null() {
            ArrayBufferExtension::set_next((*this).tail_, (*list).head_);
            (*this).tail_ = (*list).tail_;
        }
        (*this).bytes_ = (*this).bytes_.wrapping_add(Self::ApproximateBytes(list));
        Self::op_assign(list, &mut Self::new((*this).age_));
    }

    pub unsafe fn ContainsSlow(this: *const Self, extension: *mut ArrayBufferExtension) -> bool {
        let mut current = (*this).head_;
        while !current.is_null() {
            if current == extension {
                return true;
            }
            current = ArrayBufferExtension::next(current);
        }
        false
    }

    pub unsafe fn BytesSlow(this: *const Self) -> usize {
        let mut current = (*this).head_;
        let mut sum: usize = 0;
        while !current.is_null() {
            sum = sum.wrapping_add(ArrayBufferExtension::accounting_length(current));
            current = ArrayBufferExtension::next(current);
        }
        sum
    }

    pub unsafe fn IsEmpty(this: *const Self) -> bool { (*this).head_.is_null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeper_SweepingState {
    pub status_: __Cr_atomic_d82f7<i32>,
    pub new_young_: ArrayBufferList,
    pub new_old_: ArrayBufferList,
    pub initial_young_bytes_: usize,
    pub initial_old_bytes_: usize,
    /// Track bytes accounted bytes during sweeping, including freed and promoted
    /// bytes. This is used to compute adjustment when sweeping finishes.
    pub young_bytes_accounted_: usize,
    pub old_bytes_accounted_: usize,
    pub job_handle_: unique_ptr_JobHandle,
}

pub type ArrayBufferSweeper_SweepingState_Status = i32;
pub mod array_buffer_sweeper_sweeping_state_status {
    pub const kInProgress: i32 = 0;
    pub const kDone: i32 = 1;
}

impl ArrayBufferSweeper_SweepingState {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_JobHandle::__Cr_dtor_1a1d1(&raw mut (*this).job_handle_); }

    #[inline]
    pub unsafe fn SetDone(this: *mut Self) {
        <__Cr___atomic_base_65f19<i32>>::store(
            &raw mut (*this).status_.base,
            array_buffer_sweeper_sweeping_state_status::kDone,
            memory_order_relaxed,
        );
    }

    #[inline]
    pub unsafe fn IsDone(this: *const Self) -> bool {
        <__Cr___atomic_base_65f19<i32>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).status_.base,
            memory_order_relaxed,
        ) == array_buffer_sweeper_sweeping_state_status::kDone
    }

    #[inline]
    pub unsafe fn MergeTo(this: *mut Self, sweeper: *mut ArrayBufferSweeper) {
        // the worker may see a difference between `young/old_bytes_accounted_` and
        // `initial_young/old_bytes_` due to concurrent main thread adjustments
        // (resizing).
        (*sweeper).young_bytes_adjustment_while_sweeping_ = ((*sweeper).young_bytes_adjustment_while_sweeping_ as usize)
            .wrapping_add((*this).initial_young_bytes_.wrapping_sub((*this).young_bytes_accounted_))
            as isize;
        (*sweeper).old_bytes_adjustment_while_sweeping_ = ((*sweeper).old_bytes_adjustment_while_sweeping_ as usize)
            .wrapping_add((*this).initial_old_bytes_.wrapping_sub((*this).old_bytes_accounted_))
            as isize;
        ArrayBufferList::Append(&raw mut (*sweeper).young_, &raw mut (*this).new_young_);
        ArrayBufferList::Append(&raw mut (*sweeper).old_, &raw mut (*this).new_old_);
        // Apply pending adjustments from resizing and detaching.
        let v_1 = exchange_isize_i32(&raw mut (*sweeper).young_bytes_adjustment_while_sweeping_, 0) as usize;
        (*sweeper).young_.bytes_ = (*sweeper).young_.bytes_.wrapping_add(v_1);
        let v_2 = exchange_isize_i32(&raw mut (*sweeper).old_bytes_adjustment_while_sweeping_, 0) as usize;
        (*sweeper).old_.bytes_ = (*sweeper).old_.bytes_.wrapping_add(v_2);
        // Bytes of dead extensions were already decremented in the atomic pause
        // based on marking (see `RequestSweep()`).
    }

    #[inline]
    pub unsafe fn StartBackgroundSweeping(this: *mut Self) {
        let this_1 = (*this).job_handle_.op_arrow();
        ((**(this_1 as *const *const JobHandle_vtable)).NotifyConcurrencyIncrease)(this_1);
    }

    #[inline]
    pub unsafe fn FinishSweeping(this: *mut Self) {
        let this_1 = (*this).job_handle_.op_arrow();
        ((**(this_1 as *const *const JobHandle_vtable)).Join)(this_1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeper_SweepingState_SweepingJob {
    pub base: JobTask,
    pub heap_: *mut Heap,
    pub state_: *mut ArrayBufferSweeper_SweepingState,
    pub young_: ArrayBufferList,
    pub old_: ArrayBufferList,
    pub type_: ArrayBufferSweeper_SweepingType,
    pub treat_all_young_as_promoted_: ArrayBufferSweeper_TreatAllYoungAsPromoted,
    pub trace_id_: usize,
    pub local_sweeper_: Sweeper_LocalSweeper,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeper_SweepingState_SweepingJob_vtable {
    pub destroy: unsafe fn(*mut ArrayBufferSweeper_SweepingState_SweepingJob),
    pub delete: unsafe fn(*mut ArrayBufferSweeper_SweepingState_SweepingJob),
    pub Run: unsafe fn(*mut ArrayBufferSweeper_SweepingState_SweepingJob, *mut JobDelegate),
    pub GetMaxConcurrency: unsafe fn(*const ArrayBufferSweeper_SweepingState_SweepingJob, usize) -> usize,
}

pub static ArrayBufferSweeper_SweepingState_SweepingJob_VTABLE: rt::Const<(
    rt::VTable<ArrayBufferSweeper_SweepingState_SweepingJob_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ArrayBufferSweeper_SweepingState_SweepingJob_vtable {
        destroy: ArrayBufferSweeper_SweepingState_SweepingJob::dtor,
        delete: |p0| unsafe {
            ArrayBufferSweeper_SweepingState_SweepingJob::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: ArrayBufferSweeper_SweepingState_SweepingJob::Run,
        GetMaxConcurrency: ArrayBufferSweeper_SweepingState_SweepingJob::GetMaxConcurrency,
    },
},));

impl ArrayBufferSweeper_SweepingState_SweepingJob {
    #[inline]
    pub unsafe fn new(
        heap: *mut Heap,
        state: *mut ArrayBufferSweeper_SweepingState,
        young: ArrayBufferList,
        old: ArrayBufferList,
        type_: ArrayBufferSweeper_SweepingType,
        treat_all_young_as_promoted: ArrayBufferSweeper_TreatAllYoungAsPromoted,
        trace_id: usize,
    ) -> Self {
        let mut this = Self {
            base: JobTask::new(),
            heap_: heap,
            state_: state,
            young_: young,
            old_: old,
            type_,
            treat_all_young_as_promoted_: treat_all_young_as_promoted,
            trace_id_: trace_id,
            local_sweeper_: rt::room!(Sweeper_LocalSweeper),
        };
        this.base.vptr = &raw const ArrayBufferSweeper_SweepingState_SweepingJob_VTABLE.0.0.slots as *const rt::Table;
        this.local_sweeper_ = Sweeper_LocalSweeper::new(Heap::sweeper(this.heap_));
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JobTask::dtor(this as *mut JobTask); }

    #[inline]
    pub unsafe fn GetMaxConcurrency(this: *const Self, worker_count: usize) -> usize {
        (if ArrayBufferSweeper_SweepingState::IsDone((*this).state_) { 0i32 } else { 1i32 }) as usize
    }

    pub unsafe fn Run(this: *mut Self, delegate: *mut JobDelegate) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(Heap::isolate((*this).heap_)));
        let thread_kind: ThreadKind = if ((**(delegate as *const *const JobDelegate_vtable)).IsJoiningThread)(delegate)
        {
            thread_kind::kMain
        } else {
            thread_kind::kBackground
        };
        if (*this).treat_all_young_as_promoted_ == array_buffer_sweeper_treat_all_young_as_promoted::kNo {
            // Waiting for promoted page iteration is only needed when not all young
            // array buffers are promoted.
            let scope_id: GCTracer_Scope_ScopeId = if (*this).type_ == array_buffer_sweeper_sweeping_type::kYoung {
                if thread_kind == thread_kind::kMain {
                    GCTracer_Scope::MINOR_MS_SWEEP
                } else {
                    GCTracer_Scope::MINOR_MS_BACKGROUND_SWEEPING
                }
            } else if thread_kind == thread_kind::kMain {
                GCTracer_Scope::MC_SWEEP
            } else {
                GCTracer_Scope::MC_BACKGROUND_SWEEPING
            };
            let _gc_tracer_scope0 = rt::scoped(GCTracer_Scope::new(Heap::tracer((*this).heap_), scope_id, thread_kind));
            let finished = Sweeper_LocalSweeper::ContributeAndWaitForPromotedPagesIteration_JobDelegate_ptr(
                &raw mut (*this).local_sweeper_,
                delegate,
            );
            if !finished {
                return;
            }
        }
        let scope_id: GCTracer_Scope_ScopeId = if (*this).type_ == array_buffer_sweeper_sweeping_type::kYoung {
            if thread_kind == thread_kind::kMain {
                GCTracer_Scope::YOUNG_ARRAY_BUFFER_SWEEP
            } else {
                GCTracer_Scope::BACKGROUND_YOUNG_ARRAY_BUFFER_SWEEP
            }
        } else if thread_kind == thread_kind::kMain {
            GCTracer_Scope::FULL_ARRAY_BUFFER_SWEEP
        } else {
            GCTracer_Scope::BACKGROUND_FULL_ARRAY_BUFFER_SWEEP
        };
        let _gc_tracer_scope1 = rt::scoped(GCTracer_Scope::new(Heap::tracer((*this).heap_), scope_id, thread_kind));
        Self::Sweep(this, delegate);
    }
}

impl ArrayBufferSweeper_SweepingState {
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut Heap,
        young: ArrayBufferList,
        old: ArrayBufferList,
        type_: ArrayBufferSweeper_SweepingType,
        treat_all_young_as_promoted: ArrayBufferSweeper_TreatAllYoungAsPromoted,
        trace_id: usize,
    ) {
        (*this).status_ =
            <__Cr_atomic_d82f7<i32>>::__Cr_new_T_e4ee5(array_buffer_sweeper_sweeping_state_status::kInProgress);
        (*this).new_young_ = ArrayBufferList::new(array_buffer_extension_age::kYoung);
        (*this).new_old_ = ArrayBufferList::new(array_buffer_extension_age::kOld);
        (*this).initial_young_bytes_ = young.bytes_;
        (*this).initial_old_bytes_ = old.bytes_;
        (*this).young_bytes_accounted_ = 0;
        (*this).old_bytes_accounted_ = 0;
        (*this).job_handle_ = {
            Platform::CreateJob(
                V8::GetCurrentPlatform(),
                task_priority::kUserVisible,
                __Cr_unique_ptr_JobTask_1a2db::__Cr_new_T_192_5224d::<ArrayBufferSweeper_SweepingState_SweepingJob>(
                    &mut rt::scoped(make_unique_T_712::<ArrayBufferSweeper_SweepingState_SweepingJob>(
                        ArrayBufferSweeper_SweepingState_SweepingJob::new(
                            heap,
                            this,
                            young,
                            old,
                            type_,
                            treat_all_young_as_promoted,
                            trace_id,
                        ),
                    ))
                    .0,
                ),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0019e.p() }),
            )
        };
    }
}

impl ArrayBufferSweeper {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        (*this).heap_ = heap;
        (*this).state_ = unique_ptr_SweepingState::new_157();
        (*this).young_ = ArrayBufferList::new(array_buffer_extension_age::kYoung);
        (*this).old_ = ArrayBufferList::new(array_buffer_extension_age::kOld);
        (*this).young_bytes_adjustment_while_sweeping_ = 0;
        (*this).old_bytes_adjustment_while_sweeping_ = 0;
        (*this).total_bytes_ = 0;
        (*this).marked_bytes_ = atomic_usize::__Cr_new_T_c444d(0);
    }

    pub unsafe fn dtor(this: *mut Self) {
        Self::EnsureFinished(this);
        Self::ReleaseAll(this, &raw mut (*this).old_);
        Self::ReleaseAll(this, &raw mut (*this).young_);
        ExternalMemoryAccounter::dtor(&raw mut (*this).heap_ as *mut ExternalMemoryAccounter);
        unique_ptr_SweepingState::__Cr_dtor_faf11(&raw mut (*this).state_);
    }

    pub unsafe fn EnsureFinished(this: *mut Self) {
        if !Self::sweeping_in_progress(this) {
            return;
        }
        Self::Finish(this);
    }

    pub unsafe fn Finish(this: *mut Self) {
        ArrayBufferSweeper_SweepingState::FinishSweeping((*this).state_.op_arrow());
        Self::Finalize(this);
    }

    /// Finishes sweeping if it is already done.
    pub unsafe fn FinishIfDone(this: *mut Self) {
        if Self::sweeping_in_progress(this) {
            if ArrayBufferSweeper_SweepingState::IsDone((*this).state_.op_arrow()) {
                Self::Finish(this);
            }
        }
    }

    pub unsafe fn RequestSweep(
        this: *mut Self,
        type_: ArrayBufferSweeper_SweepingType,
        treat_all_young_as_promoted: ArrayBufferSweeper_TreatAllYoungAsPromoted,
    ) {
        if ArrayBufferList::IsEmpty(&raw const (*this).young_)
            && (ArrayBufferList::IsEmpty(&raw const (*this).old_)
                || type_ == array_buffer_sweeper_sweeping_type::kYoung)
        {
            return;
        }
        let scope_id: GCTracer_Scope_ScopeId = if type_ == array_buffer_sweeper_sweeping_type::kYoung {
            if (*v8_flags.p()).minor_ms.to_bool() {
                GCTracer_Scope::MINOR_MS_FINISH_SWEEP_ARRAY_BUFFERS
            } else {
                GCTracer_Scope::SCAVENGER_SWEEP_ARRAY_BUFFERS
            }
        } else {
            GCTracer_Scope::MC_FINISH_SWEEP_ARRAY_BUFFERS
        };
        let trace_id = Self::GetTraceIdForFlowEvent(this);
        let _gc_tracer_scope2 =
            rt::scoped(GCTracer_Scope::new(Heap::tracer((*this).heap_), scope_id, thread_kind::kMain));
        // All live extensions in the swept generation(s) were marked during marking.
        // Decrement the bytes of dead extensions now, so that allocation limits
        // computed in this atomic pause don't account for them. Sweeping doesn't
        // decrement them again.
        let total_sweep_bytes: usize = if type_ == array_buffer_sweeper_sweeping_type::kFull {
            (*this).total_bytes_
        } else {
            Self::YoungBytes(this)
        };
        let marked_bytes = <__Cr___atomic_base_65f19<usize>>::exchange(
            &raw mut (*this).marked_bytes_.base.base,
            0,
            memory_order_relaxed,
        );
        let dead_bytes = total_sweep_bytes.wrapping_sub(marked_bytes);
        Self::DecrementExternalMemoryCounters(this, dead_bytes);
        Self::Prepare(this, type_, treat_all_young_as_promoted, trace_id);
        if !Heap::IsTearingDown((*this).heap_)
            && !Heap::ShouldReduceMemory((*this).heap_)
            && (*v8_flags.p()).concurrent_array_buffer_sweeping.to_bool()
            && Heap::ShouldUseBackgroundThreads((*this).heap_)
        {
            ArrayBufferSweeper_SweepingState::StartBackgroundSweeping((*this).state_.op_arrow());
        } else {
            Self::Finish(this);
        }
    }

    pub unsafe fn Prepare(
        this: *mut Self,
        type_: ArrayBufferSweeper_SweepingType,
        treat_all_young_as_promoted: ArrayBufferSweeper_TreatAllYoungAsPromoted,
        trace_id: usize,
    ) {
        match type_ {
            array_buffer_sweeper_sweeping_type::kYoung => {
                unique_ptr_SweepingState::op_assign_unique_ptr_SweepingState_ref(
                    &raw mut (*this).state_,
                    &mut rt::scoped(make_unique_SweepingState_0(
                        (*this).heap_,
                        (*this).young_,
                        ArrayBufferList::new(array_buffer_extension_age::kOld),
                        type_,
                        treat_all_young_as_promoted,
                        trace_id,
                    ))
                    .0,
                );
                (*this).young_ = ArrayBufferList::new(array_buffer_extension_age::kYoung);
            }
            array_buffer_sweeper_sweeping_type::kFull => {
                unique_ptr_SweepingState::op_assign_unique_ptr_SweepingState_ref(
                    &raw mut (*this).state_,
                    &mut rt::scoped(make_unique_SweepingState_0(
                        (*this).heap_,
                        (*this).young_,
                        (*this).old_,
                        type_,
                        treat_all_young_as_promoted,
                        trace_id,
                    ))
                    .0,
                );
                (*this).young_ = ArrayBufferList::new(array_buffer_extension_age::kYoung);
                (*this).old_ = ArrayBufferList::new(array_buffer_extension_age::kOld);
            }
            _ => {}
        }
    }

    pub unsafe fn Finalize(this: *mut Self) {
        rt::check!(ArrayBufferSweeper_SweepingState::IsDone((*this).state_.op_arrow()), V8_Fatal, c"state_->IsDone()");
        ArrayBufferSweeper_SweepingState::MergeTo((*this).state_.op_arrow(), this);
        unique_ptr_SweepingState::reset_SweepingState_ptr(
            &raw mut (*this).state_,
            std::ptr::null_mut::<ArrayBufferSweeper_SweepingState>(),
        );
        <__Cr___atomic_base_65f19<usize>>::store(&raw mut (*this).marked_bytes_.base.base, 0, memory_order_relaxed);
    }

    pub unsafe fn ReleaseAll(this: *mut Self, list: *mut ArrayBufferList) {
        let mut current = (*list).head_;
        while !current.is_null() {
            let next = ArrayBufferExtension::next(current);
            let bytes = ArrayBufferExtension::ClearAccountingLength(current).accounting_length();
            Self::DecrementExternalMemoryCounters(this, bytes);
            Self::FinalizeAndDelete(current);
            current = next;
        }
        ArrayBufferList::op_assign(list, &mut ArrayBufferList::new((*list).age_));
    }

    /// Track the given ArrayBufferExtension.
    pub unsafe fn Append(this: *mut Self, extension: *mut ArrayBufferExtension) {
        let bytes = ArrayBufferExtension::accounting_length(extension);
        Self::FinishIfDone(this);
        match ArrayBufferExtension::age(extension) {
            array_buffer_extension_age::kYoung => {
                ArrayBufferList::Append_ArrayBufferExtension_ptr(&raw mut (*this).young_, extension);
            }
            array_buffer_extension_age::kOld => {
                ArrayBufferList::Append_ArrayBufferExtension_ptr(&raw mut (*this).old_, extension);
            }
            _ => {}
        }
        Self::IncrementExternalMemoryCounters(this, bytes);
    }

    pub unsafe fn Resize(this: *mut Self, extension: *mut ArrayBufferExtension, delta: isize) {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"ArrayBufferSweeper::Resize".as_ptr(),
                __size_: 26,
                _of: std::marker::PhantomData,
            },
        );
        Self::FinishIfDone(this);
        let previous_value = ArrayBufferExtension::UpdateAccountingLength(extension, delta);
        Self::UpdateApproximateBytes(this, delta, previous_value.age());
        Self::AdjustMarkedBytes(this, previous_value, delta);
        if delta > 0 {
            Self::IncrementExternalMemoryCounters(this, delta as usize);
        } else {
            Self::DecrementExternalMemoryCounters(this, delta.wrapping_neg() as usize);
        }
    }

    /// Detaches an ArrayBufferExtension.
    pub unsafe fn Detach(this: *mut Self, extension: *mut ArrayBufferExtension) {
        // Finish sweeping here first such that the code below is guaranteed to
        // observe the same sweeping state.
        Self::FinishIfDone(this);
        let previous_value = ArrayBufferExtension::ClearAccountingLength(extension);
        // We cannot free the extension eagerly here, since extensions are tracked in
        // a singly linked list. The next GC will remove it automatically.

        Self::UpdateApproximateBytes(
            this,
            previous_value.accounting_length().wrapping_neg() as isize,
            previous_value.age(),
        );
        Self::AdjustMarkedBytes(this, previous_value, (previous_value.accounting_length() as isize).wrapping_neg());
        Self::DecrementExternalMemoryCounters(this, previous_value.accounting_length());
    }

    /// Adjusts `marked_bytes_` when the accounting length of an extension that
    /// was already marked in the current marking cycle changes.
    pub unsafe fn AdjustMarkedBytes(
        this: *mut Self,
        previous_state: ArrayBufferExtension_AccountingState,
        delta: isize,
    ) {
        // Mark bits are set during marking and cleared by sweeping. Changes after
        // marking finished (before sweeping clears the mark bit) are harmless, as
        // `marked_bytes_` is reset when sweeping is finalized.
        if !previous_state.is_marked() {
            return;
        }
        // Unsigned arithmetic wraps around, see `marked_bytes_`.
        __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
            &raw mut (*this).marked_bytes_.base,
            delta as usize,
            memory_order_relaxed,
        );
    }

    pub unsafe fn UpdateApproximateBytes(this: *mut Self, delta: isize, age: ArrayBufferExtension_Age) {
        match age {
            array_buffer_extension_age::kYoung => {
                if !Self::sweeping_in_progress(this) {
                    (*this).young_.bytes_ = (*this).young_.bytes_.wrapping_add(delta as usize);
                } else {
                    (*this).young_bytes_adjustment_while_sweeping_ =
                        (*this).young_bytes_adjustment_while_sweeping_.wrapping_add(delta);
                }
            }
            array_buffer_extension_age::kOld => {
                if !Self::sweeping_in_progress(this) {
                    (*this).old_.bytes_ = (*this).old_.bytes_.wrapping_add(delta as usize);
                } else {
                    (*this).old_bytes_adjustment_while_sweeping_ =
                        (*this).old_bytes_adjustment_while_sweeping_.wrapping_add(delta);
                }
            }
            _ => {}
        }
    }

    /// Increments external memory counters outside of ArrayBufferSweeper.
    /// Increment may trigger GC.
    pub unsafe fn IncrementExternalMemoryCounters(this: *mut Self, bytes: usize) {
        if bytes == 0 {
            return;
        }
        (*this).total_bytes_ = (*this).total_bytes_.wrapping_add(bytes);
        ExternalMemoryAccounter::Increase(
            &raw mut (*this).heap_ as *mut ExternalMemoryAccounter,
            Heap::isolate((*this).heap_) as *mut Isolate,
            bytes,
        );
    }

    pub unsafe fn DecrementExternalMemoryCounters(this: *mut Self, bytes: usize) {
        if bytes == 0 {
            return;
        }
        (*this).total_bytes_ = (*this).total_bytes_.wrapping_sub(bytes);
        ExternalMemoryAccounter::Decrease(
            &raw mut (*this).heap_ as *mut ExternalMemoryAccounter,
            Heap::isolate((*this).heap_) as *mut Isolate,
            bytes,
        );
    }

    pub unsafe fn FinalizeAndDelete(extension: *mut ArrayBufferExtension) {
        ExternalPointerTable_ManagedResource::ZapExternalPointerTableEntry(
            extension as *mut ExternalPointerTable_ManagedResource,
        );
        if !extension.is_null() {
            ArrayBufferExtension::dtor(extension);
            Malloced::op_delete(extension as *mut rt::c_void);
        }
    }
}

impl ArrayBufferSweeper_SweepingState_SweepingJob {
    pub unsafe fn Sweep(this: *mut Self, delegate: *mut JobDelegate) {
        rt::check!(!ArrayBufferSweeper_SweepingState::IsDone((*this).state_), V8_Fatal, c"!state_.IsDone()");
        let mut is_finished = false;
        match (*this).type_ {
            array_buffer_sweeper_sweeping_type::kYoung => {
                is_finished = Self::SweepYoung(this, delegate);
            }
            array_buffer_sweeper_sweeping_type::kFull => {
                is_finished = Self::SweepFull(this, delegate);
            }
            _ => {}
        }
        if is_finished {
            ArrayBufferSweeper_SweepingState::SetDone((*this).state_);
        }
    }

    pub unsafe fn SweepFull(this: *mut Self, delegate: *mut JobDelegate) -> bool {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"SweepArrayBufferFull".as_ptr(),
                __size_: 20,
                _of: std::marker::PhantomData,
            },
        );
        if !Self::SweepListFull(this, delegate, &raw mut (*this).young_, array_buffer_extension_age::kYoung) {
            return false;
        }
        Self::SweepListFull(this, delegate, &raw mut (*this).old_, array_buffer_extension_age::kOld)
    }

    pub unsafe fn SweepListFull(
        this: *mut Self,
        delegate: *mut JobDelegate,
        list: *mut ArrayBufferList,
        age: ArrayBufferExtension_Age,
    ) -> bool {
        let mut current = (*list).head_;
        let new_old = &raw mut (*(*this).state_).new_old_;
        let mut freed_bytes: usize = 0;
        let mut accounted_bytes: usize = 0;
        let mut swept_extensions: usize = 0;
        while !current.is_null() {
            let is_1 = (swept_extensions & (256 - 1)) == 0;
            swept_extensions = swept_extensions.wrapping_add(1);
            if is_1 {
                if ((**(delegate as *const *const JobDelegate_vtable)).ShouldYield)(delegate) {
                    break;
                }
            }
            let next = ArrayBufferExtension::next(current);
            if !ArrayBufferExtension::IsMarked(current) {
                freed_bytes = freed_bytes.wrapping_add(ArrayBufferExtension::accounting_length(current));
                ArrayBufferSweeper::FinalizeAndDelete(current);
            } else {
                ArrayBufferExtension::Unmark(current);
                accounted_bytes =
                    accounted_bytes.wrapping_add(ArrayBufferList::Append_ArrayBufferExtension_ptr(new_old, current));
            }
            current = next;
        }
        if age == array_buffer_extension_age::kYoung {
            (*(*this).state_).young_bytes_accounted_ =
                (*(*this).state_).young_bytes_accounted_.wrapping_add(freed_bytes.wrapping_add(accounted_bytes));
        } else {
            (*(*this).state_).old_bytes_accounted_ =
                (*(*this).state_).old_bytes_accounted_.wrapping_add(freed_bytes.wrapping_add(accounted_bytes));
        }
        (*list).head_ = current;
        current.is_null()
    }

    /// Returns true if sweeping finished. Returns false if sweeping yielded while
    /// there are still array buffers left to sweep.
    pub unsafe fn SweepYoung(this: *mut Self, delegate: *mut JobDelegate) -> bool {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"SweepArrayBufferYoung".as_ptr(),
                __size_: 21,
                _of: std::marker::PhantomData,
            },
        );
        let mut current = (*this).young_.head_;
        let new_old = &raw mut (*(*this).state_).new_old_;
        let new_young = &raw mut (*(*this).state_).new_young_;
        let mut freed_bytes: usize = 0;
        let mut accounted_bytes: usize = 0;
        let mut swept_extensions: usize = 0;
        while !current.is_null() {
            let is_1 = (swept_extensions & (256 - 1)) == 0;
            swept_extensions = swept_extensions.wrapping_add(1);
            if is_1 {
                if ((**(delegate as *const *const JobDelegate_vtable)).ShouldYield)(delegate) {
                    break;
                }
            }
            let next = ArrayBufferExtension::next(current);
            if !ArrayBufferExtension::IsYoungMarked(current) {
                let bytes = ArrayBufferExtension::accounting_length(current);
                // Minor GCs don't run during major marking, and full sweeping clears all
                // mark bits before the next minor GC.
                ArrayBufferSweeper::FinalizeAndDelete(current);
                if bytes != 0 {
                    freed_bytes = freed_bytes.wrapping_add(bytes);
                }
            } else if (*this).treat_all_young_as_promoted_ == array_buffer_sweeper_treat_all_young_as_promoted::kYes
                || ArrayBufferExtension::IsYoungPromoted(current)
            {
                ArrayBufferExtension::YoungUnmark(current);
                accounted_bytes =
                    accounted_bytes.wrapping_add(ArrayBufferList::Append_ArrayBufferExtension_ptr(new_old, current));
            } else {
                ArrayBufferExtension::YoungUnmark(current);
                accounted_bytes =
                    accounted_bytes.wrapping_add(ArrayBufferList::Append_ArrayBufferExtension_ptr(new_young, current));
            }
            current = next;
        }
        // Update young/old_bytes_accounted_; the worker may see a difference between
        // this and `initial_young/old_bytes_` due to concurrent main thread
        // adjustments.
        (*(*this).state_).young_bytes_accounted_ =
            (*(*this).state_).young_bytes_accounted_.wrapping_add(freed_bytes.wrapping_add(accounted_bytes));
        (*this).young_.head_ = current;
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"SweepArrayBufferYoungFinished".as_ptr(),
                __size_: 29,
                _of: std::marker::PhantomData,
            },
        );
        current.is_null()
    }
}

impl ArrayBufferSweeper {
    pub unsafe fn GetTraceIdForFlowEvent(this: *const Self) -> usize {
        this as usize ^ GCTracer::CurrentEpoch(Heap::tracer((*this).heap_)) as usize
    }

    pub unsafe fn GetBytes(this: *const Self) -> usize { (*this).total_bytes_ }

    pub unsafe fn BytesForTesting(this: *const Self) -> usize {
        ArrayBufferList::BytesSlow(Self::young(this)).wrapping_add(ArrayBufferList::BytesSlow(Self::old(this)))
    }
}

/// Singly linked-list of ArrayBufferExtensions that stores head and tail of the
/// list to allow for concatenation of lists.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferList {
    pub head_: *mut ArrayBufferExtension,
    pub tail_: *mut ArrayBufferExtension,
    /// Bytes are approximate as they may be subtracted eagerly, while the
    /// `ArrayBufferExtension` is still in the list. The extension will only be
    /// dropped on next sweep.
    pub bytes_: usize,
    pub age_: ArrayBufferExtension_Age,
}

impl ArrayBufferList {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).head_ = (*p1).head_;
        (*this).tail_ = (*p1).tail_;
        (*this).bytes_ = (*p1).bytes_;
        (*this).age_ = (*p1).age_;
        this
    }

    #[inline]
    pub unsafe fn new(age: ArrayBufferExtension_Age) -> Self {
        Self {
            head_: std::ptr::null_mut::<ArrayBufferExtension>(),
            tail_: std::ptr::null_mut::<ArrayBufferExtension>(),
            bytes_: 0,
            age_: age,
        }
    }

    #[inline]
    pub unsafe fn ApproximateBytes(this: *const Self) -> usize { (*this).bytes_ }
}

/// The ArrayBufferSweeper iterates and deletes ArrayBufferExtensions
/// concurrently to the application.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeper {
    pub heap_: *mut Heap,
    pub state_: unique_ptr_SweepingState,
    pub young_: ArrayBufferList,
    pub old_: ArrayBufferList,
    /// Track accounting bytes adjustment during sweeping including freeing, and
    /// resizing. Adjustment are applied to the accounted bytes when sweeping
    /// finishes.
    pub young_bytes_adjustment_while_sweeping_: isize,
    pub old_bytes_adjustment_while_sweeping_: isize,
    pub total_bytes_: usize,
    /// Accounting bytes of extensions marked live during the current marking
    /// cycle. Updates may transiently wrap around as marking and resizing race,
    /// but the value is consistent once marking finished.
    pub marked_bytes_: atomic_usize,
}

pub type ArrayBufferSweeper_SweepingType = i32;
pub mod array_buffer_sweeper_sweeping_type {
    pub const kYoung: i32 = 0;
    pub const kFull: i32 = 1;
}

pub type ArrayBufferSweeper_TreatAllYoungAsPromoted = i32;
pub mod array_buffer_sweeper_treat_all_young_as_promoted {
    pub const kNo: i32 = 0;
    pub const kYes: i32 = 1;
}

impl ArrayBufferSweeper {
    #[inline]
    pub unsafe fn young(this: *const Self) -> *const ArrayBufferList { &raw const (*this).young_ }

    #[inline]
    pub unsafe fn old(this: *const Self) -> *const ArrayBufferList { &raw const (*this).old_ }

    /// Bytes accounted in the young generation. Rebuilt during sweeping. Used for
    /// triggering Minor GCs.
    #[inline]
    pub unsafe fn YoungBytes(this: *const Self) -> usize { ArrayBufferList::ApproximateBytes(Self::young(this)) }

    #[inline]
    pub unsafe fn sweeping_in_progress(this: *const Self) -> bool { !(*this).state_.get().is_null() }

    /// Called when an extension transitions from unmarked to marked. Thread-safe.
    #[inline]
    pub unsafe fn AccountMarkedExtension(this: *mut Self, bytes: usize) {
        __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
            &raw mut (*this).marked_bytes_.base,
            bytes,
            memory_order_relaxed,
        );
    }
}
