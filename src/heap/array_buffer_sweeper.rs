// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/array-buffer-sweeper.cc, src/heap/array-buffer-sweeper.h

use crate::include::v8_external_memory_accounter::ExternalMemoryAccounter;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_maybe::Dtor;
use crate::include::v8_platform::{JobDelegate, JobHandle, JobTask, Platform, TaskPriority};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::atomic::{AtomicBaseTrue, AtomicSweepingStateStatus, MEMORY_ORDER_RELAXED, __atomic_base, atomic};
use crate::lib::memory::{default_delete, make_unique, unique_ptr};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_284_VALUE, source_location};
use crate::lib::string_view::string_view;
use crate::lib::utility::exchange;
use crate::src::base::logging::check;
use crate::src::base::synchronization_point_support::{synchronization_point, synchronization_point_test_only};
use crate::src::common::globals::ThreadKind;
use crate::src::copies::lib::memory::make_unique_sweeping_state;
use crate::src::execution::isolate::SetCurrentIsolateScope;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::gc_tracer::{GCTracer, GCTracerScope, ScopeId};
use crate::src::heap::heap::Heap;
use crate::src::heap::sweeper::LocalSweeper;
use crate::src::init::v8::V8;
use crate::src::objects::js_array_buffer::{AccountingState, ArrayBufferExtension, ArrayBufferExtensionAge};
use crate::src::sandbox::external_pointer_table::ManagedResource;
use crate::src::utils::allocation::Malloced;
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::Delete;
#[cfg(feature = "dchecks")]
use crate::{lib::atomic::__cxx_atomic_base_impl, src::heap::sweeper::Sweeper};

/// Singly linked-list of ArrayBufferExtensions that stores head and tail of the
/// list to allow for concatenation of lists.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferList {
    pub head: *mut ArrayBufferExtension,
    pub tail: *mut ArrayBufferExtension,
    /// Bytes are approximate as they may be subtracted eagerly, while the
    /// `ArrayBufferExtension` is still in the list. The extension will only be
    /// dropped on next sweep.
    pub bytes: usize,
    pub age: ArrayBufferExtensionAge,
}

impl ArrayBufferList {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).head = (*other).head;
        (*this).tail = (*other).tail;
        (*this).bytes = (*other).bytes;
        (*this).age = (*other).age;
        this
    }

    #[inline]
    pub unsafe fn new(age: ArrayBufferExtensionAge) -> Self {
        Self { head: ptr::null_mut(), tail: ptr::null_mut(), bytes: 0, age }
    }

    #[inline]
    pub unsafe fn approximate_bytes(this: *const Self) -> usize { (*this).bytes }
}

/// The ArrayBufferSweeper iterates and deletes ArrayBufferExtensions
/// concurrently to the application.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeper {
    pub heap: *mut Heap,
    pub state: unique_ptr<ArrayBufferSweeperSweepingState, default_delete<ArrayBufferSweeperSweepingState>>,
    pub young: ArrayBufferList,
    pub old: ArrayBufferList,
    /// Track accounting bytes adjustment during sweeping including freeing, and
    /// resizing. Adjustment are applied to the accounted bytes when sweeping
    /// finishes.
    pub young_bytes_adjustment_while_sweeping: isize,
    pub old_bytes_adjustment_while_sweeping: isize,
    pub total_bytes: usize,
    /// Accounting bytes of extensions marked live during the current marking
    /// cycle. Updates may transiently wrap around as marking and resizing race,
    /// but the value is consistent once marking finished.
    pub marked_bytes: atomic<usize, AtomicBaseTrue<usize>>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ArrayBufferSweeperSweepingType {
    Young,
    Full,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TreatAllYoungAsPromoted {
    No,
    Yes,
}

impl ArrayBufferSweeper {
    #[inline]
    pub unsafe fn young(this: *const Self) -> *const ArrayBufferList { &raw const (*this).young }

    #[inline]
    pub unsafe fn old(this: *const Self) -> *const ArrayBufferList { &raw const (*this).old }

    /// Bytes accounted in the young generation. Rebuilt during sweeping. Used for
    /// triggering Minor GCs.
    #[inline]
    pub unsafe fn young_bytes(this: *const Self) -> usize { ArrayBufferList::approximate_bytes(Self::young(this)) }

    #[inline]
    pub unsafe fn sweeping_in_progress(this: *const Self) -> bool { !(*this).state.get().is_null() }

    /// Called when an extension transitions from unmarked to marked. Thread-safe.
    #[inline]
    pub unsafe fn account_marked_extension(this: *mut Self, bytes: usize) {
        AtomicBaseTrue::fetch_add(&raw mut (*this).marked_bytes.base, bytes, MEMORY_ORDER_RELAXED);
    }
}

impl ArrayBufferList {
    pub unsafe fn append(this: *mut Self, extension: *mut ArrayBufferExtension) -> usize {
        if (*this).head.is_null() {
            rt::dcheck!((*this).tail.is_null());
            (*this).tail = extension;
            (*this).head = (*this).tail;
        } else {
            ArrayBufferExtension::set_next((*this).tail, extension);
            (*this).tail = extension;
        }
        let accounting_length: usize = if matches!((*this).age, ArrayBufferExtensionAge::Old) {
            ArrayBufferExtension::set_old(extension).accounting_length()
        } else {
            ArrayBufferExtension::set_young(extension).accounting_length()
        };
        // On 32-bit this addition can overflow. This is okay because it changes at
        // most GC scheduling and the counter will be re-computed from scratch in the
        // next GC cycle.
        (*this).bytes = (*this).bytes.wrapping_add(accounting_length);
        ArrayBufferExtension::set_next(extension, ptr::null_mut());
        accounting_length
    }

    pub unsafe fn append_array_buffer_list(this: *mut Self, list: *mut Self) {
        rt::dcheck!((*this).age == (*list).age);
        if (*this).head.is_null() {
            rt::dcheck!((*this).tail.is_null());
            (*this).head = (*list).head;
            (*this).tail = (*list).tail;
        } else if !(*list).head.is_null() {
            rt::dcheck!(!(*list).tail.is_null());
            ArrayBufferExtension::set_next((*this).tail, (*list).head);
            (*this).tail = (*list).tail;
            // DCHECK_NULL(list.tail);
        }
        (*this).bytes = (*this).bytes.wrapping_add(Self::approximate_bytes(list));
        Self::assign_move(list, &mut Self::new((*this).age));
    }

    pub unsafe fn contains_slow(this: *const Self, extension: *mut ArrayBufferExtension) -> bool {
        let mut current = (*this).head;
        while !current.is_null() {
            if current == extension {
                return true;
            }
            current = ArrayBufferExtension::next(current);
        }
        false
    }

    pub unsafe fn bytes_slow(this: *const Self) -> usize {
        let mut current = (*this).head;
        let mut sum: usize = 0;
        while !current.is_null() {
            sum = sum.wrapping_add(ArrayBufferExtension::accounting_length(current));
            current = ArrayBufferExtension::next(current);
        }
        rt::dcheck!(sum >= Self::approximate_bytes(this));
        sum
    }

    // DCHECK_IMPLIES(head, tail);
    // DCHECK_IMPLIES(!head, bytes == 0);
    pub unsafe fn is_empty(this: *const Self) -> bool { (*this).head.is_null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperSweepingState {
    pub status: AtomicSweepingStateStatus,
    pub new_young: ArrayBufferList,
    pub new_old: ArrayBufferList,
    pub initial_young_bytes: usize,
    pub initial_old_bytes: usize,
    /// Track bytes accounted bytes during sweeping, including freed and promoted
    /// bytes. This is used to compute adjustment when sweeping finishes.
    pub young_bytes_accounted: usize,
    pub old_bytes_accounted: usize,
    pub job_handle: unique_ptr<JobHandle, default_delete<JobHandle>>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SweepingStateStatus {
    InProgress,
    Done,
}

impl ArrayBufferSweeperSweepingState {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        // DCHECK(job_handle && !job_handle->is_valid());
        unique_ptr::destroy::<(), (), ()>(&raw mut (*this).job_handle);
    }

    #[inline]
    pub unsafe fn set_done(this: *mut Self) {
        __atomic_base::store(&raw mut (*this).status.base, SweepingStateStatus::Done, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn is_done(this: *const Self) -> bool {
        matches!(__atomic_base::load(&raw const (*this).status.base, MEMORY_ORDER_RELAXED), SweepingStateStatus::Done)
    }

    #[inline]
    pub unsafe fn merge_to(this: *mut Self, sweeper: *mut ArrayBufferSweeper) {
        // the worker may see a difference between `young/old_bytes_accounted_` and
        // `initial_young/old_bytes_` due to concurrent main thread adjustments
        // (resizing).
        (*sweeper).young_bytes_adjustment_while_sweeping = ((*sweeper).young_bytes_adjustment_while_sweeping as usize)
            .wrapping_add((*this).initial_young_bytes.wrapping_sub((*this).young_bytes_accounted))
            as isize;
        (*sweeper).old_bytes_adjustment_while_sweeping = ((*sweeper).old_bytes_adjustment_while_sweeping as usize)
            .wrapping_add((*this).initial_old_bytes.wrapping_sub((*this).old_bytes_accounted))
            as isize;
        rt::dcheck!(
            (*this)
                .new_young
                .bytes
                .wrapping_add((*sweeper).young_bytes_adjustment_while_sweeping as usize)
                .wrapping_add((*sweeper).young.bytes)
                >= 0
        );
        rt::dcheck!(
            (*this)
                .new_old
                .bytes
                .wrapping_add((*sweeper).old_bytes_adjustment_while_sweeping as usize)
                .wrapping_add((*sweeper).old.bytes)
                >= 0
        );
        ArrayBufferList::append_array_buffer_list(&raw mut (*sweeper).young, &raw mut (*this).new_young);
        ArrayBufferList::append_array_buffer_list(&raw mut (*sweeper).old, &raw mut (*this).new_old);
        // Apply pending adjustments from resizing and detaching.
        let v = exchange(&raw mut (*sweeper).young_bytes_adjustment_while_sweeping, 0) as usize;
        (*sweeper).young.bytes = (*sweeper).young.bytes.wrapping_add(v);
        let v_2 = exchange(&raw mut (*sweeper).old_bytes_adjustment_while_sweeping, 0) as usize;
        (*sweeper).old.bytes = (*sweeper).old.bytes.wrapping_add(v_2);
        // Bytes of dead extensions were already decremented in the atomic pause
        // based on marking (see `request_sweep()`).
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn start_background_sweeping(this: *mut Self) {
        JobHandle::notify_concurrency_increase((*this).job_handle.arrow());
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn finish_sweeping(this: *mut Self) {
        // DCHECK(job_handle && job_handle->is_valid());
        JobHandle::join((*this).job_handle.arrow());
    }
}

rt::forward!(ArrayBufferSweeperSweepingState as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweepingJob {
    pub base: JobTask,
    pub heap: *mut Heap,
    pub state: *mut ArrayBufferSweeperSweepingState,
    pub young: ArrayBufferList,
    pub old: ArrayBufferList,
    pub type_: ArrayBufferSweeperSweepingType,
    pub treat_all_young_as_promoted: TreatAllYoungAsPromoted,
    pub trace_id: usize,
    pub local_sweeper: LocalSweeper,
}

impl SweepingJob {
    #[inline]
    pub unsafe fn new(
        heap: *mut Heap,
        state: *mut ArrayBufferSweeperSweepingState,
        young: ArrayBufferList,
        old: ArrayBufferList,
        type_: ArrayBufferSweeperSweepingType,
        treat_all_young_as_promoted: TreatAllYoungAsPromoted,
        trace_id: usize,
    ) -> Self {
        let mut this = Self {
            base: JobTask::new(),
            heap,
            state,
            young,
            old,
            type_,
            treat_all_young_as_promoted,
            trace_id,
            local_sweeper: rt::room!(LocalSweeper),
        };
        this.base.vptr = rt::table!(SWEEPING_JOB_VTABLE);
        this.local_sweeper = LocalSweeper::new(Heap::sweeper(this.heap));
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const SweepingJobVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JobTask::destroy(this as *mut JobTask); }

    #[inline]
    pub unsafe fn get_max_concurrency(this: *const Self, worker_count: usize) -> usize {
        (if ArrayBufferSweeperSweepingState::is_done((*this).state) { 0i32 } else { 1i32 }) as usize
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweepingJobVtable {
    pub destroy: unsafe fn(*mut SweepingJob),
    pub delete: unsafe fn(*mut SweepingJob),
    pub run: unsafe fn(*mut SweepingJob, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const SweepingJob, usize) -> usize,
}

#[cfg(not(feature = "libv8.so"))]
pub static SWEEPING_JOB_VTABLE: rt::Const<(rt::VTable<SweepingJobVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SweepingJobVtable {
        destroy: SweepingJob::destroy,
        delete: |p0| unsafe {
            SweepingJob::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: SweepingJob::run,
        get_max_concurrency: SweepingJob::get_max_concurrency,
    },
},));

#[cfg(not(feature = "libv8.so"))]
rt::forward!(SweepingJob as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[cfg(not(feature = "libv8.so"))]
impl SweepingJob {
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(Heap::isolate((*this).heap)));
        let thread_kind: ThreadKind =
            if JobDelegate::is_joining_thread(delegate) { ThreadKind::Main } else { ThreadKind::Background };
        if matches!((*this).treat_all_young_as_promoted, TreatAllYoungAsPromoted::No) {
            // Waiting for promoted page iteration is only needed when not all young
            // array buffers are promoted.
            let scope_id: ScopeId = if matches!((*this).type_, ArrayBufferSweeperSweepingType::Young) {
                if matches!(thread_kind, ThreadKind::Main) {
                    ScopeId::MINOR_MS_SWEEP
                } else {
                    ScopeId::MINOR_MS_BACKGROUND_SWEEPING
                }
            } else if matches!(thread_kind, ThreadKind::Main) {
                ScopeId::MC_SWEEP
            } else {
                ScopeId::MC_BACKGROUND_SWEEPING
            };
            let _gc_tracer_scope =
                rt::scoped(GCTracerScope::with_thread_kind(Heap::tracer((*this).heap), scope_id, thread_kind));
            let finished = LocalSweeper::contribute_and_wait_for_promoted_pages_iteration_with_delegate(
                &raw mut (*this).local_sweeper,
                delegate,
            );
            rt::dcheck!(!JobDelegate::is_joining_thread(delegate) || finished);
            if !finished {
                return;
            }
            rt::dcheck!(!Sweeper::is_iterating_promoted_pages(Heap::sweeper((*this).heap)));
        }
        let scope_id: ScopeId = if matches!((*this).type_, ArrayBufferSweeperSweepingType::Young) {
            if matches!(thread_kind, ThreadKind::Main) {
                ScopeId::YOUNG_ARRAY_BUFFER_SWEEP
            } else {
                ScopeId::BACKGROUND_YOUNG_ARRAY_BUFFER_SWEEP
            }
        } else if matches!(thread_kind, ThreadKind::Main) {
            ScopeId::FULL_ARRAY_BUFFER_SWEEP
        } else {
            ScopeId::BACKGROUND_FULL_ARRAY_BUFFER_SWEEP
        };
        let _gc_tracer_scope_2 =
            rt::scoped(GCTracerScope::with_thread_kind(Heap::tracer((*this).heap), scope_id, thread_kind));
        Self::sweep(this, delegate);
    }
}

impl ArrayBufferSweeperSweepingState {
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        young: ArrayBufferList,
        old: ArrayBufferList,
        type_: ArrayBufferSweeperSweepingType,
        treat_all_young_as_promoted: TreatAllYoungAsPromoted,
        trace_id: usize,
    ) {
        (*this).status = AtomicSweepingStateStatus::from_value(SweepingStateStatus::InProgress);
        (*this).new_young = ArrayBufferList::new(ArrayBufferExtensionAge::Young);
        (*this).new_old = ArrayBufferList::new(ArrayBufferExtensionAge::Old);
        (*this).initial_young_bytes = young.bytes;
        (*this).initial_old_bytes = old.bytes;
        (*this).young_bytes_accounted = 0;
        (*this).old_bytes_accounted = 0;
        (*this).job_handle = {
            Platform::create_job(
                V8::get_current_platform(),
                TaskPriority::UserVisible,
                unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(
                    &mut rt::scoped(make_unique::<_, unique_ptr<SweepingJob, default_delete<SweepingJob>>>(
                        SweepingJob::new(heap, this, young, old, type_, treat_all_young_as_promoted, trace_id),
                    ))
                    .0,
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_284_VALUE.p() }),
            )
        };
    }
}

impl ArrayBufferSweeper {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        (*this).heap = heap;
        (*this).state = unique_ptr::new();
        (*this).young = ArrayBufferList::new(ArrayBufferExtensionAge::Young);
        (*this).old = ArrayBufferList::new(ArrayBufferExtensionAge::Old);
        (*this).young_bytes_adjustment_while_sweeping = 0;
        (*this).old_bytes_adjustment_while_sweeping = 0;
        (*this).total_bytes = 0;
        (*this).marked_bytes = atomic::from_value(0);
    }

    pub unsafe fn destroy(this: *mut Self) {
        Self::ensure_finished(this);
        Self::release_all(this, &raw mut (*this).old);
        Self::release_all(this, &raw mut (*this).young);
        ExternalMemoryAccounter::destroy(&raw mut (*this).heap as *mut ExternalMemoryAccounter);
        unique_ptr::<ArrayBufferSweeperSweepingState, default_delete<ArrayBufferSweeperSweepingState>>::destroy_2::<()>(
            &raw mut (*this).state,
        );
    }
}

rt::forward!(ArrayBufferSweeper as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

impl ArrayBufferSweeper {
    pub unsafe fn ensure_finished(this: *mut Self) {
        if !Self::sweeping_in_progress(this) {
            return;
        }
        Self::finish(this);
    }

    pub unsafe fn finish(this: *mut Self) {
        ArrayBufferSweeperSweepingState::finish_sweeping((*this).state.arrow());
        Self::finalize(this);
        rt::dcheck!((*this).total_bytes <= usize::MAX);
        rt::dcheck!(!Self::sweeping_in_progress(this));
    }

    /// Finishes sweeping if it is already done.
    pub unsafe fn finish_if_done(this: *mut Self) {
        if Self::sweeping_in_progress(this) {
            // DCHECK(state);
            if ArrayBufferSweeperSweepingState::is_done((*this).state.arrow()) {
                Self::finish(this);
            }
        }
    }

    pub unsafe fn request_sweep(
        this: *mut Self,
        type_: ArrayBufferSweeperSweepingType,
        treat_all_young_as_promoted: TreatAllYoungAsPromoted,
    ) {
        rt::dcheck!(!Self::sweeping_in_progress(this));
        if ArrayBufferList::is_empty(&raw const (*this).young)
            && (ArrayBufferList::is_empty(&raw const (*this).old)
                || matches!(type_, ArrayBufferSweeperSweepingType::Young))
        {
            rt::dcheck!(
                0 == __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load_usize(
                    &raw const (*this).marked_bytes.base.base,
                    MEMORY_ORDER_RELAXED
                )
            );
            return;
        }
        let scope_id: ScopeId = if matches!(type_, ArrayBufferSweeperSweepingType::Young) {
            if V8_FLAGS.minor_ms.to_value() {
                ScopeId::MINOR_MS_FINISH_SWEEP_ARRAY_BUFFERS
            } else {
                ScopeId::SCAVENGER_SWEEP_ARRAY_BUFFERS
            }
        } else {
            ScopeId::MC_FINISH_SWEEP_ARRAY_BUFFERS
        };
        let trace_id = Self::get_trace_id_for_flow_event(this);
        rt::dcheck!(!matches!(scope_id, ScopeId::MC_SWEEP));
        rt::dcheck!(!matches!(scope_id, ScopeId::MC_BACKGROUND_SWEEPING));
        let _gc_tracer_scope =
            rt::scoped(GCTracerScope::with_thread_kind(Heap::tracer((*this).heap), scope_id, ThreadKind::Main));
        // All live extensions in the swept generation(s) were marked during marking.
        // Decrement the bytes of dead extensions now, so that allocation limits
        // computed in this atomic pause don't account for them. Sweeping doesn't
        // decrement them again.
        let total_sweep_bytes: usize = if matches!(type_, ArrayBufferSweeperSweepingType::Full) {
            (*this).total_bytes
        } else {
            Self::young_bytes(this)
        };
        let marked_bytes = __atomic_base::exchange(&raw mut (*this).marked_bytes.base.base, 0, MEMORY_ORDER_RELAXED);
        rt::dcheck!(total_sweep_bytes >= marked_bytes);
        let dead_bytes = total_sweep_bytes.wrapping_sub(marked_bytes);
        Self::decrement_external_memory_counters(this, dead_bytes);
        Self::prepare(this, type_, treat_all_young_as_promoted, trace_id);
        // DCHECK_IMPLIES(v8_flags.minor_ms && type == SweepingType::Young, !heap->should_reduce_memory());
        if !Heap::is_tearing_down((*this).heap)
            && !Heap::should_reduce_memory((*this).heap)
            && V8_FLAGS.concurrent_array_buffer_sweeping.to_value()
            && Heap::should_use_background_threads((*this).heap)
        {
            ArrayBufferSweeperSweepingState::start_background_sweeping((*this).state.arrow());
        } else {
            Self::finish(this);
        }
    }

    pub unsafe fn prepare(
        this: *mut Self,
        type_: ArrayBufferSweeperSweepingType,
        treat_all_young_as_promoted: TreatAllYoungAsPromoted,
        trace_id: usize,
    ) {
        rt::dcheck!(!Self::sweeping_in_progress(this));
        rt::dcheck!(
            !matches!(type_, ArrayBufferSweeperSweepingType::Full)
                || matches!(treat_all_young_as_promoted, TreatAllYoungAsPromoted::Yes)
        );
        match type_ {
            ArrayBufferSweeperSweepingType::Young => {
                unique_ptr::assign_move_unique_ptr(
                    &raw mut (*this).state,
                    &mut rt::scoped(make_unique_sweeping_state(
                        (*this).heap,
                        (*this).young,
                        ArrayBufferList::new(ArrayBufferExtensionAge::Old),
                        type_,
                        treat_all_young_as_promoted,
                        trace_id,
                    ))
                    .0,
                );
                (*this).young = ArrayBufferList::new(ArrayBufferExtensionAge::Young);
            }
            ArrayBufferSweeperSweepingType::Full => {
                unique_ptr::assign_move_unique_ptr(
                    &raw mut (*this).state,
                    &mut rt::scoped(make_unique_sweeping_state(
                        (*this).heap,
                        (*this).young,
                        (*this).old,
                        type_,
                        treat_all_young_as_promoted,
                        trace_id,
                    ))
                    .0,
                );
                (*this).young = ArrayBufferList::new(ArrayBufferExtensionAge::Young);
                (*this).old = ArrayBufferList::new(ArrayBufferExtensionAge::Old);
            }
        }
        rt::dcheck!(Self::sweeping_in_progress(this));
    }

    pub unsafe fn finalize(this: *mut Self) {
        rt::dcheck!(Self::sweeping_in_progress(this));
        check!(ArrayBufferSweeperSweepingState::is_done((*this).state.arrow()), c"state_->IsDone()");
        ArrayBufferSweeperSweepingState::merge_to((*this).state.arrow(), this);
        unique_ptr::<ArrayBufferSweeperSweepingState, default_delete<ArrayBufferSweeperSweepingState>>::reset::<()>(
            &raw mut (*this).state,
            ptr::null_mut(),
        );
        __atomic_base::store(&raw mut (*this).marked_bytes.base.base, 0, MEMORY_ORDER_RELAXED);
        rt::dcheck!(!Self::sweeping_in_progress(this));
    }

    pub unsafe fn release_all(this: *mut Self, list: *mut ArrayBufferList) {
        let mut current = (*list).head;
        while !current.is_null() {
            let next = ArrayBufferExtension::next(current);
            let bytes = ArrayBufferExtension::clear_accounting_length(current).accounting_length();
            Self::decrement_external_memory_counters(this, bytes);
            Self::finalize_and_delete(current);
            current = next;
        }
        ArrayBufferList::assign_move(list, &mut ArrayBufferList::new((*list).age));
    }

    /// Track the given ArrayBufferExtension.
    pub unsafe fn append(this: *mut Self, extension: *mut ArrayBufferExtension) {
        let bytes = ArrayBufferExtension::accounting_length(extension);
        Self::finish_if_done(this);
        match ArrayBufferExtension::age(extension) {
            ArrayBufferExtensionAge::Young => {
                ArrayBufferList::append(&raw mut (*this).young, extension);
            }
            ArrayBufferExtensionAge::Old => {
                ArrayBufferList::append(&raw mut (*this).old, extension);
            }
        }
        Self::increment_external_memory_counters(this, bytes);
    }

    pub unsafe fn resize(this: *mut Self, extension: *mut ArrayBufferExtension, delta: isize) {
        synchronization_point_test_only!(string_view::of(c"ArrayBufferSweeper::Resize"));
        Self::finish_if_done(this);
        let previous_value = ArrayBufferExtension::update_accounting_length(extension, delta);
        Self::update_approximate_bytes(this, delta, previous_value.age());
        Self::adjust_marked_bytes(this, previous_value, delta);
        if delta > 0 {
            Self::increment_external_memory_counters(this, delta as usize);
        } else {
            Self::decrement_external_memory_counters(this, delta.wrapping_neg() as usize);
        }
    }

    /// Detaches an ArrayBufferExtension.
    pub unsafe fn detach(this: *mut Self, extension: *mut ArrayBufferExtension) {
        // Finish sweeping here first such that the code below is guaranteed to
        // observe the same sweeping state.
        Self::finish_if_done(this);
        let previous_value = ArrayBufferExtension::clear_accounting_length(extension);
        // We cannot free the extension eagerly here, since extensions are tracked in
        // a singly linked list. The next GC will remove it automatically.

        Self::update_approximate_bytes(
            this,
            previous_value.accounting_length().wrapping_neg() as isize,
            previous_value.age(),
        );
        Self::adjust_marked_bytes(this, previous_value, (previous_value.accounting_length() as isize).wrapping_neg());
        Self::decrement_external_memory_counters(this, previous_value.accounting_length());
    }

    /// Adjusts `marked_bytes` when the accounting length of an extension that
    /// was already marked in the current marking cycle changes.
    pub unsafe fn adjust_marked_bytes(this: *mut Self, previous_state: AccountingState, delta: isize) {
        // Mark bits are set during marking and cleared by sweeping. Changes after
        // marking finished (before sweeping clears the mark bit) are harmless, as
        // `marked_bytes` is reset when sweeping is finalized.
        if !previous_state.is_marked() {
            return;
        }
        // Unsigned arithmetic wraps around, see `marked_bytes`.
        AtomicBaseTrue::fetch_add(&raw mut (*this).marked_bytes.base, delta as usize, MEMORY_ORDER_RELAXED);
    }

    pub unsafe fn update_approximate_bytes(this: *mut Self, delta: isize, age: ArrayBufferExtensionAge) {
        match age {
            ArrayBufferExtensionAge::Young => {
                if !Self::sweeping_in_progress(this) {
                    rt::dcheck!((*this).young.bytes as i128 >= delta.wrapping_neg() as i128);
                    (*this).young.bytes = (*this).young.bytes.wrapping_add(delta as usize);
                } else {
                    (*this).young_bytes_adjustment_while_sweeping =
                        (*this).young_bytes_adjustment_while_sweeping.wrapping_add(delta);
                }
            }
            ArrayBufferExtensionAge::Old => {
                if !Self::sweeping_in_progress(this) {
                    rt::dcheck!((*this).old.bytes as i128 >= delta.wrapping_neg() as i128);
                    (*this).old.bytes = (*this).old.bytes.wrapping_add(delta as usize);
                } else {
                    (*this).old_bytes_adjustment_while_sweeping =
                        (*this).old_bytes_adjustment_while_sweeping.wrapping_add(delta);
                }
            }
        }
    }

    /// Increments external memory counters outside of ArrayBufferSweeper.
    /// Increment may trigger GC.
    pub unsafe fn increment_external_memory_counters(this: *mut Self, bytes: usize) {
        if bytes == 0 {
            return;
        }
        (*this).total_bytes = (*this).total_bytes.wrapping_add(bytes);
        ExternalMemoryAccounter::increase(
            &raw mut (*this).heap as *mut ExternalMemoryAccounter,
            Heap::isolate((*this).heap) as *mut Isolate,
            bytes,
        );
    }

    pub unsafe fn decrement_external_memory_counters(this: *mut Self, bytes: usize) {
        if bytes == 0 {
            return;
        }
        (*this).total_bytes = (*this).total_bytes.wrapping_sub(bytes);
        ExternalMemoryAccounter::decrease(
            &raw mut (*this).heap as *mut ExternalMemoryAccounter,
            Heap::isolate((*this).heap) as *mut Isolate,
            bytes,
        );
    }

    pub unsafe fn finalize_and_delete(extension: *mut ArrayBufferExtension) {
        ManagedResource::zap_external_pointer_table_entry(extension as *mut ManagedResource);
        if !extension.is_null() {
            ArrayBufferExtension::destroy(extension);
            Malloced::operator_delete(extension as *mut rt::c_void);
        }
    }
}

impl SweepingJob {
    pub unsafe fn sweep(this: *mut Self, delegate: *mut JobDelegate) {
        check!(!ArrayBufferSweeperSweepingState::is_done((*this).state), c"!state_.IsDone()");
        let is_finished: bool = match (*this).type_ {
            ArrayBufferSweeperSweepingType::Young => Self::sweep_young(this, delegate),
            ArrayBufferSweeperSweepingType::Full => Self::sweep_full(this, delegate),
        };
        if is_finished {
            ArrayBufferSweeperSweepingState::set_done((*this).state);
        }
    }

    pub unsafe fn sweep_full(this: *mut Self, delegate: *mut JobDelegate) -> bool {
        synchronization_point!(string_view::of(c"SweepArrayBufferFull"));
        rt::dcheck!(matches!((*this).type_, ArrayBufferSweeperSweepingType::Full));
        if !Self::sweep_list_full(this, delegate, &raw mut (*this).young, ArrayBufferExtensionAge::Young) {
            return false;
        }
        Self::sweep_list_full(this, delegate, &raw mut (*this).old, ArrayBufferExtensionAge::Old)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn sweep_list_full(
        this: *mut Self,
        delegate: *mut JobDelegate,
        list: *mut ArrayBufferList,
        age: ArrayBufferExtensionAge,
    ) -> bool {
        let mut current = (*list).head;
        let new_old = &raw mut (*(*this).state).new_old;
        let mut freed_bytes: usize = 0;
        let mut accounted_bytes: usize = 0;
        let mut swept_extensions: usize = 0;
        while !current.is_null() {
            rt::dcheck!((*list).age == ArrayBufferExtension::age(current));
            let is = (swept_extensions & (256 - 1)) == 0;
            swept_extensions = swept_extensions.wrapping_add(1);
            if is {
                if JobDelegate::should_yield(delegate) {
                    break;
                }
            }
            let next = ArrayBufferExtension::next(current);
            if !ArrayBufferExtension::is_marked(current) {
                freed_bytes = freed_bytes.wrapping_add(ArrayBufferExtension::accounting_length(current));
                ArrayBufferSweeper::finalize_and_delete(current);
            } else {
                ArrayBufferExtension::unmark(current);
                accounted_bytes = accounted_bytes.wrapping_add(ArrayBufferList::append(new_old, current));
            }
            current = next;
        }
        if matches!(age, ArrayBufferExtensionAge::Young) {
            (*(*this).state).young_bytes_accounted =
                (*(*this).state).young_bytes_accounted.wrapping_add(freed_bytes.wrapping_add(accounted_bytes));
        } else {
            (*(*this).state).old_bytes_accounted =
                (*(*this).state).old_bytes_accounted.wrapping_add(freed_bytes.wrapping_add(accounted_bytes));
        }
        (*list).head = current;
        current.is_null()
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns true if sweeping finished. Returns false if sweeping yielded while
    /// there are still array buffers left to sweep.
    pub unsafe fn sweep_young(this: *mut Self, delegate: *mut JobDelegate) -> bool {
        synchronization_point!(string_view::of(c"SweepArrayBufferYoung"));
        rt::dcheck!(matches!((*this).type_, ArrayBufferSweeperSweepingType::Young));
        let mut current = (*this).young.head;
        let new_old = &raw mut (*(*this).state).new_old;
        let new_young = &raw mut (*(*this).state).new_young;
        let mut freed_bytes: usize = 0;
        let mut accounted_bytes: usize = 0;
        let mut swept_extensions: usize = 0;
        while !current.is_null() {
            rt::dcheck!(matches!(ArrayBufferExtension::age(current), ArrayBufferExtensionAge::Young));
            let is = (swept_extensions & (256 - 1)) == 0;
            swept_extensions = swept_extensions.wrapping_add(1);
            if is {
                if JobDelegate::should_yield(delegate) {
                    break;
                }
            }
            let next = ArrayBufferExtension::next(current);
            if !ArrayBufferExtension::is_young_marked(current) {
                let bytes = ArrayBufferExtension::accounting_length(current);
                // Minor GCs don't run during major marking, and full sweeping clears all
                // mark bits before the next minor GC.
                rt::dcheck!(!ArrayBufferExtension::is_marked(current));
                ArrayBufferSweeper::finalize_and_delete(current);
                if bytes != 0 {
                    freed_bytes = freed_bytes.wrapping_add(bytes);
                }
            } else if matches!((*this).treat_all_young_as_promoted, TreatAllYoungAsPromoted::Yes)
                || ArrayBufferExtension::is_young_promoted(current)
            {
                ArrayBufferExtension::young_unmark(current);
                accounted_bytes = accounted_bytes.wrapping_add(ArrayBufferList::append(new_old, current));
            } else {
                ArrayBufferExtension::young_unmark(current);
                accounted_bytes = accounted_bytes.wrapping_add(ArrayBufferList::append(new_young, current));
            }
            current = next;
        }
        // Update young/old_bytes_accounted_; the worker may see a difference between
        // this and `initial_young/old_bytes_` due to concurrent main thread
        // adjustments.
        (*(*this).state).young_bytes_accounted =
            (*(*this).state).young_bytes_accounted.wrapping_add(freed_bytes.wrapping_add(accounted_bytes));
        (*this).young.head = current;
        synchronization_point_test_only!(string_view::of(c"SweepArrayBufferYoungFinished"));
        current.is_null()
    }
}

impl ArrayBufferSweeper {
    pub unsafe fn get_trace_id_for_flow_event(this: *const Self) -> usize {
        this as usize ^ GCTracer::current_epoch(Heap::tracer((*this).heap)) as usize
    }

    pub unsafe fn get_bytes(this: *const Self) -> usize { (*this).total_bytes }

    pub unsafe fn bytes_for_testing(this: *const Self) -> usize {
        ArrayBufferList::bytes_slow(Self::young(this)).wrapping_add(ArrayBufferList::bytes_slow(Self::old(this)))
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/array_buffer_sweeper.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
