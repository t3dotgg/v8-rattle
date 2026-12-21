// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/array-buffer-sweeper.cc, src/heap/array-buffer-sweeper.h

use std::ptr;
use crate::include::v8_external_memory_accounter::ExternalMemoryAccounter;
use crate::include::v8_platform::{JobDelegate, JobHandle, JobTask, TaskPriority};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::atomic::{
    AtomicBaseFalse, AtomicSweepingStateStatus, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl, atomic,
};
use crate::lib::memory::{default_delete, make_unique, unique_ptr};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_343_VALUE, source_location};
use crate::lib::string_view::string_view;
use crate::lib::utility::exchange;
use crate::src::base::logging::check;
use crate::src::base::synchronization_point_support::{synchronization_point, synchronization_point_test_only};
use crate::src::common::globals::ThreadKind;
use crate::src::copies::lib::memory::make_unique_sweeping_state;
use crate::src::execution::isolate::SetCurrentIsolateScope;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::gc_tracer::{GCTracerScope, ScopeId};
use crate::src::heap::heap::Heap;
use crate::src::heap::sweeper::LocalSweeper;
use crate::src::init::v8::V8;
use crate::src::objects::js_array_buffer::{AccountingState, ArrayBufferExtension, ArrayBufferExtensionAge};
use crate::src::utils::allocation::Malloced;
use rt::{Place as _, Ptr, Text as _};

/// Singly linked-list of ArrayBufferExtensions that stores head and tail of the
/// list to allow for concatenation of lists.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferList {
    pub head: Ptr<ArrayBufferExtension>,
    pub tail: Ptr<ArrayBufferExtension>,
    /// Bytes are approximate as they may be subtracted eagerly, while the
    /// `ArrayBufferExtension` is still in the list. The extension will only be
    /// dropped on next sweep.
    pub bytes: usize,
    pub age: ArrayBufferExtensionAge,
}

impl ArrayBufferList {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().head = other.head;
        self.m().tail = other.tail;
        self.m().bytes = other.bytes;
        self.m().age = other.age;
        self.p()
    }

    #[inline]
    pub unsafe fn new(age: ArrayBufferExtensionAge) -> Self {
        Self { head: Ptr::null(), tail: Ptr::null(), bytes: 0, age }
    }

    #[inline]
    pub unsafe fn approximate_bytes(&self) -> usize { self.bytes }
}

/// The ArrayBufferSweeper iterates and deletes ArrayBufferExtensions
/// concurrently to the application.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeper {
    pub heap: Ptr<Heap>,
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
    pub marked_bytes: atomic<usize, __atomic_base<usize>>,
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
    pub unsafe fn young(&self) -> Ptr<ArrayBufferList> { self.young.p() }

    #[inline]
    pub unsafe fn old(&self) -> Ptr<ArrayBufferList> { self.old.p() }

    /// Bytes accounted in the young generation. Rebuilt during sweeping. Used for
    /// triggering Minor GCs.
    #[inline]
    pub unsafe fn young_bytes(&self) -> usize { self.young().approximate_bytes() }

    #[inline]
    pub unsafe fn sweeping_in_progress(&self) -> bool { !self.state.get().is_null() }

    /// Called when an extension transitions from unmarked to marked. Thread-safe.
    #[inline]
    pub unsafe fn account_marked_extension(&self, bytes: usize) {
        self.marked_bytes.fetch_add(bytes, MEMORY_ORDER_RELAXED);
    }
}

impl ArrayBufferList {
    pub unsafe fn append(&self, extension: Ptr<ArrayBufferExtension>) -> usize {
        if self.head.is_null() {
            rt::dcheck!(self.tail.is_null());
            self.m().tail = extension;
            self.m().head = self.tail;
        } else {
            self.tail.set_next(extension);
            self.m().tail = extension;
        }
        let accounting_length: usize = if matches!(self.age, ArrayBufferExtensionAge::Old) {
            extension.set_old().accounting_length()
        } else {
            extension.set_young().accounting_length()
        };
        // On 32-bit this addition can overflow. This is okay because it changes at
        // most GC scheduling and the counter will be re-computed from scratch in the
        // next GC cycle.
        self.m().bytes = self.bytes.wrapping_add(accounting_length);
        extension.set_next(Ptr::null());
        accounting_length
    }

    pub unsafe fn append_array_buffer_list(&self, list: Ptr<Self>) {
        rt::dcheck!(self.age == list.age);
        if self.head.is_null() {
            rt::dcheck!(self.tail.is_null());
            self.m().head = list.head;
            self.m().tail = list.tail;
        } else if !list.head.is_null() {
            rt::dcheck!(!list.tail.is_null());
            self.tail.set_next(list.head);
            self.m().tail = list.tail;
            // DCHECK_NULL(list.tail);
        }
        self.m().bytes = self.bytes.wrapping_add(list.approximate_bytes());
        list.assign_move(Ptr::to(&mut Self::new(self.age)));
    }

    pub unsafe fn contains_slow(&self, extension: Ptr<ArrayBufferExtension>) -> bool {
        let mut current = self.head;
        while !current.is_null() {
            if current == extension {
                return true;
            }
            current = current.next();
        }
        false
    }

    pub unsafe fn bytes_slow(&self) -> usize {
        let mut current = self.head;
        let mut sum: usize = 0;
        while !current.is_null() {
            sum = sum.wrapping_add(current.accounting_length());
            current = current.next();
        }
        rt::dcheck!(sum >= self.approximate_bytes());
        sum
    }

    // DCHECK_IMPLIES(head, tail);
    // DCHECK_IMPLIES(!head, bytes == 0);
    pub unsafe fn is_empty(&self) -> bool { self.head.is_null() }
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
    pub unsafe fn destroy(&self) {
        // DCHECK(job_handle && !job_handle->is_valid());
        self.job_handle.destroy::<(), (), (), ()>();
    }

    #[inline]
    pub unsafe fn set_done(&self) {
        AtomicBaseFalse::<SweepingStateStatus, __cxx_atomic_base_impl<SweepingStateStatus>>::store(
            &self.status,
            SweepingStateStatus::Done,
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn is_done(&self) -> bool {
        matches!(
            AtomicBaseFalse::<SweepingStateStatus, __cxx_atomic_base_impl<SweepingStateStatus>>::load(
                &self.status,
                MEMORY_ORDER_RELAXED
            ),
            SweepingStateStatus::Done
        )
    }

    #[inline]
    pub unsafe fn merge_to(&self, sweeper: Ptr<ArrayBufferSweeper>) {
        // the worker may see a difference between `young/old_bytes_accounted_` and
        // `initial_young/old_bytes_` due to concurrent main thread adjustments
        // (resizing).
        sweeper.m().young_bytes_adjustment_while_sweeping = (sweeper.young_bytes_adjustment_while_sweeping as usize)
            .wrapping_add(self.initial_young_bytes.wrapping_sub(self.young_bytes_accounted))
            as isize;
        sweeper.m().old_bytes_adjustment_while_sweeping = (sweeper.old_bytes_adjustment_while_sweeping as usize)
            .wrapping_add(self.initial_old_bytes.wrapping_sub(self.old_bytes_accounted))
            as isize;
        rt::dcheck!(
            self.new_young
                .bytes
                .wrapping_add(sweeper.young_bytes_adjustment_while_sweeping as usize)
                .wrapping_add(sweeper.young.bytes)
                >= 0
        );
        rt::dcheck!(
            self.new_old
                .bytes
                .wrapping_add(sweeper.old_bytes_adjustment_while_sweeping as usize)
                .wrapping_add(sweeper.old.bytes)
                >= 0
        );
        sweeper.young.append_array_buffer_list(self.new_young.p());
        sweeper.old.append_array_buffer_list(self.new_old.p());
        // Apply pending adjustments from resizing and detaching.
        let v = exchange(sweeper.young_bytes_adjustment_while_sweeping.p(), 0) as usize;
        sweeper.m().young.bytes = sweeper.young.bytes.wrapping_add(v);
        let v_2 = exchange(sweeper.old_bytes_adjustment_while_sweeping.p(), 0) as usize;
        sweeper.m().old.bytes = sweeper.old.bytes.wrapping_add(v_2);
        // Bytes of dead extensions were already decremented in the atomic pause
        // based on marking (see `request_sweep()`).
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn start_background_sweeping(&self) { self.job_handle.notify_concurrency_increase(); }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn finish_sweeping(&self) {
        // DCHECK(job_handle && job_handle->is_valid());
        self.job_handle.join();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweepingJob {
    pub base: JobTask,
    pub heap: Ptr<Heap>,
    pub state: Ptr<ArrayBufferSweeperSweepingState>,
    pub young: ArrayBufferList,
    pub old: ArrayBufferList,
    pub type_: ArrayBufferSweeperSweepingType,
    pub treat_all_young_as_promoted: TreatAllYoungAsPromoted,
    pub trace_id: usize,
    pub local_sweeper: LocalSweeper,
}

rt::derives!(SweepingJob, base: JobTask);

impl SweepingJob {
    #[inline]
    pub unsafe fn new(
        heap: Ptr<Heap>,
        state: Ptr<ArrayBufferSweeperSweepingState>,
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
        this.vptr = Ptr::new(rt::table!(SWEEPING_JOB_VTABLE));
        this.local_sweeper = LocalSweeper::new(this.heap.sweeper());
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<SweepingJobVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { JobTask::destroy(self); }

    #[inline]
    pub unsafe fn get_max_concurrency(&self, worker_count: usize) -> usize {
        (if self.state.is_done() { 0i32 } else { 1i32 }) as usize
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
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
        get_max_concurrency: |p0, p1| unsafe { (*p0).get_max_concurrency(p1) },
    },
},));

#[cfg(not(feature = "libv8.so"))]
impl SweepingJob {
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(self.heap.isolate()));
        let thread_kind: ThreadKind =
            if delegate.is_joining_thread() { ThreadKind::Main } else { ThreadKind::Background };
        if matches!(self.treat_all_young_as_promoted, TreatAllYoungAsPromoted::No) {
            // Waiting for promoted page iteration is only needed when not all young
            // array buffers are promoted.
            let scope_id: ScopeId = if matches!(self.type_, ArrayBufferSweeperSweepingType::Young) {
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
                rt::scoped(GCTracerScope::with_thread_kind(self.heap.tracer(), scope_id, thread_kind));
            let finished = self.local_sweeper.contribute_and_wait_for_promoted_pages_iteration_with_delegate(delegate);
            rt::dcheck!(!delegate.is_joining_thread() || finished);
            if !finished {
                return;
            }
            rt::dcheck!(!self.heap.sweeper().is_iterating_promoted_pages());
        }
        let scope_id: ScopeId = if matches!(self.type_, ArrayBufferSweeperSweepingType::Young) {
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
        let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(self.heap.tracer(), scope_id, thread_kind));
        self.sweep(delegate);
    }
}

impl ArrayBufferSweeperSweepingState {
    pub unsafe fn construct(
        &self,
        heap: Ptr<Heap>,
        young: ArrayBufferList,
        old: ArrayBufferList,
        type_: ArrayBufferSweeperSweepingType,
        treat_all_young_as_promoted: TreatAllYoungAsPromoted,
        trace_id: usize,
    ) {
        self.m().status = AtomicSweepingStateStatus::from_value(SweepingStateStatus::InProgress);
        self.m().new_young = ArrayBufferList::new(ArrayBufferExtensionAge::Young);
        self.m().new_old = ArrayBufferList::new(ArrayBufferExtensionAge::Old);
        self.m().initial_young_bytes = young.bytes;
        self.m().initial_old_bytes = old.bytes;
        self.m().young_bytes_accounted = 0;
        self.m().old_bytes_accounted = 0;
        self.m().job_handle = {
            V8::get_current_platform().create_job(
                TaskPriority::UserVisible,
                unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(make_unique::<_, unique_ptr<SweepingJob, default_delete<SweepingJob>>>(
                        SweepingJob::new(heap, self.p(), young, old, type_, treat_all_young_as_promoted, trace_id),
                    ))
                    .0,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_343_VALUE.p() }),
            )
        };
    }
}

impl ArrayBufferSweeper {
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        self.m().heap = heap;
        self.m().state =
            unique_ptr::<ArrayBufferSweeperSweepingState, default_delete<ArrayBufferSweeperSweepingState>>::new();
        self.m().young = ArrayBufferList::new(ArrayBufferExtensionAge::Young);
        self.m().old = ArrayBufferList::new(ArrayBufferExtensionAge::Old);
        self.m().young_bytes_adjustment_while_sweeping = 0;
        self.m().old_bytes_adjustment_while_sweeping = 0;
        self.m().total_bytes = 0;
        self.m().marked_bytes = atomic::<usize, __atomic_base<usize>>::from_value(0);
    }

    pub unsafe fn destroy(&self) {
        self.ensure_finished();
        self.release_all(self.old.p());
        self.release_all(self.young.p());
        self.heap.p().cast::<ExternalMemoryAccounter>().destroy();
        self.state.destroy::<(), (), (), ()>();
    }

    pub unsafe fn ensure_finished(&self) {
        if !self.sweeping_in_progress() {
            return;
        }
        self.finish();
    }

    pub unsafe fn finish(&self) {
        self.state.finish_sweeping();
        self.finalize();
        rt::dcheck!(self.total_bytes <= usize::MAX);
        rt::dcheck!(!self.sweeping_in_progress());
    }

    /// Finishes sweeping if it is already done.
    pub unsafe fn finish_if_done(&self) {
        if self.sweeping_in_progress() {
            // DCHECK(state);
            if self.state.is_done() {
                self.finish();
            }
        }
    }

    pub unsafe fn request_sweep(
        &self,
        type_: ArrayBufferSweeperSweepingType,
        treat_all_young_as_promoted: TreatAllYoungAsPromoted,
    ) {
        rt::dcheck!(!self.sweeping_in_progress());
        if self.young.is_empty() && (self.old.is_empty() || matches!(type_, ArrayBufferSweeperSweepingType::Young)) {
            // DCHECK_EQ(0, marked_bytes.load(std::memory_order_relaxed));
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
        let trace_id = self.get_trace_id_for_flow_event();
        rt::dcheck!(!matches!(scope_id, ScopeId::MC_SWEEP));
        rt::dcheck!(!matches!(scope_id, ScopeId::MC_BACKGROUND_SWEEPING));
        let _gc_tracer_scope =
            rt::scoped(GCTracerScope::with_thread_kind(self.heap.tracer(), scope_id, ThreadKind::Main));
        // All live extensions in the swept generation(s) were marked during marking.
        // Decrement the bytes of dead extensions now, so that allocation limits
        // computed in this atomic pause don't account for them. Sweeping doesn't
        // decrement them again.
        let total_sweep_bytes: usize =
            if matches!(type_, ArrayBufferSweeperSweepingType::Full) { self.total_bytes } else { self.young_bytes() };
        let marked_bytes = self.marked_bytes.exchange(0, MEMORY_ORDER_RELAXED);
        rt::dcheck!(total_sweep_bytes >= marked_bytes);
        let dead_bytes = total_sweep_bytes.wrapping_sub(marked_bytes);
        self.decrement_external_memory_counters(dead_bytes);
        self.prepare(type_, treat_all_young_as_promoted, trace_id);
        // DCHECK_IMPLIES(v8_flags.minor_ms && type == SweepingType::Young, !heap->should_reduce_memory());
        if !self.heap.is_tearing_down()
            && !self.heap.should_reduce_memory()
            && V8_FLAGS.concurrent_array_buffer_sweeping.to_value()
            && self.heap.should_use_background_threads()
        {
            self.state.start_background_sweeping();
        } else {
            self.finish();
        }
    }

    pub unsafe fn prepare(
        &self,
        type_: ArrayBufferSweeperSweepingType,
        treat_all_young_as_promoted: TreatAllYoungAsPromoted,
        trace_id: usize,
    ) {
        rt::dcheck!(!self.sweeping_in_progress());
        rt::dcheck!(
            !matches!(type_, ArrayBufferSweeperSweepingType::Full)
                || matches!(treat_all_young_as_promoted, TreatAllYoungAsPromoted::Yes)
        );
        match type_ {
            ArrayBufferSweeperSweepingType::Young => {
                self.state.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(make_unique_sweeping_state(
                        self.heap,
                        self.young,
                        ArrayBufferList::new(ArrayBufferExtensionAge::Old),
                        type_,
                        treat_all_young_as_promoted,
                        trace_id,
                    ))
                    .0,
                ));
                self.m().young = ArrayBufferList::new(ArrayBufferExtensionAge::Young);
            }
            ArrayBufferSweeperSweepingType::Full => {
                self.state.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(make_unique_sweeping_state(
                        self.heap,
                        self.young,
                        self.old,
                        type_,
                        treat_all_young_as_promoted,
                        trace_id,
                    ))
                    .0,
                ));
                self.m().young = ArrayBufferList::new(ArrayBufferExtensionAge::Young);
                self.m().old = ArrayBufferList::new(ArrayBufferExtensionAge::Old);
            }
        }
        rt::dcheck!(self.sweeping_in_progress());
    }

    pub unsafe fn finalize(&self) {
        rt::dcheck!(self.sweeping_in_progress());
        check!(self.state.is_done(), c"state_->IsDone()");
        self.state.merge_to(self.p());
        self.state.reset::<(), (), (), ()>(Ptr::null());
        self.marked_bytes.store(0, MEMORY_ORDER_RELAXED);
        rt::dcheck!(!self.sweeping_in_progress());
    }

    pub unsafe fn release_all(&self, list: Ptr<ArrayBufferList>) {
        let mut current = list.head;
        while !current.is_null() {
            let next = current.next();
            let bytes = current.clear_accounting_length().accounting_length();
            self.decrement_external_memory_counters(bytes);
            Self::finalize_and_delete(current);
            current = next;
        }
        list.assign_move(Ptr::to(&mut ArrayBufferList::new(list.age)));
    }

    /// Track the given ArrayBufferExtension.
    pub unsafe fn append(&self, extension: Ptr<ArrayBufferExtension>) {
        let bytes = extension.accounting_length();
        self.finish_if_done();
        match extension.age() {
            ArrayBufferExtensionAge::Young => {
                self.young.append(extension);
            }
            ArrayBufferExtensionAge::Old => {
                self.old.append(extension);
            }
        }
        self.increment_external_memory_counters(bytes);
    }

    pub unsafe fn resize(&self, extension: Ptr<ArrayBufferExtension>, delta: isize) {
        synchronization_point_test_only!(string_view::of(c"ArrayBufferSweeper::Resize"));
        self.finish_if_done();
        let previous_value = extension.update_accounting_length(delta);
        self.update_approximate_bytes(delta, previous_value.age());
        self.adjust_marked_bytes(previous_value, delta);
        if delta > 0 {
            self.increment_external_memory_counters(delta as usize);
        } else {
            self.decrement_external_memory_counters(delta.wrapping_neg() as usize);
        }
    }

    /// Detaches an ArrayBufferExtension.
    pub unsafe fn detach(&self, extension: Ptr<ArrayBufferExtension>) {
        // Finish sweeping here first such that the code below is guaranteed to
        // observe the same sweeping state.
        self.finish_if_done();
        let previous_value = extension.clear_accounting_length();
        // We cannot free the extension eagerly here, since extensions are tracked in
        // a singly linked list. The next GC will remove it automatically.

        self.update_approximate_bytes(previous_value.accounting_length().wrapping_neg() as isize, previous_value.age());
        self.adjust_marked_bytes(previous_value, (previous_value.accounting_length() as isize).wrapping_neg());
        self.decrement_external_memory_counters(previous_value.accounting_length());
    }

    /// Adjusts `marked_bytes` when the accounting length of an extension that
    /// was already marked in the current marking cycle changes.
    pub unsafe fn adjust_marked_bytes(&self, previous_state: AccountingState, delta: isize) {
        // Mark bits are set during marking and cleared by sweeping. Changes after
        // marking finished (before sweeping clears the mark bit) are harmless, as
        // `marked_bytes` is reset when sweeping is finalized.
        if !previous_state.is_marked() {
            return;
        }
        // Unsigned arithmetic wraps around, see `marked_bytes`.
        self.marked_bytes.fetch_add(delta as usize, MEMORY_ORDER_RELAXED);
    }

    pub unsafe fn update_approximate_bytes(&self, delta: isize, age: ArrayBufferExtensionAge) {
        match age {
            ArrayBufferExtensionAge::Young => {
                if !self.sweeping_in_progress() {
                    rt::dcheck!(self.young.bytes as i128 >= delta.wrapping_neg() as i128);
                    self.m().young.bytes = self.young.bytes.wrapping_add(delta as usize);
                } else {
                    self.m().young_bytes_adjustment_while_sweeping =
                        self.young_bytes_adjustment_while_sweeping.wrapping_add(delta);
                }
            }
            ArrayBufferExtensionAge::Old => {
                if !self.sweeping_in_progress() {
                    rt::dcheck!(self.old.bytes as i128 >= delta.wrapping_neg() as i128);
                    self.m().old.bytes = self.old.bytes.wrapping_add(delta as usize);
                } else {
                    self.m().old_bytes_adjustment_while_sweeping =
                        self.old_bytes_adjustment_while_sweeping.wrapping_add(delta);
                }
            }
        }
    }

    /// Increments external memory counters outside of ArrayBufferSweeper.
    /// Increment may trigger GC.
    pub unsafe fn increment_external_memory_counters(&self, bytes: usize) {
        if bytes == 0 {
            return;
        }
        self.m().total_bytes = self.total_bytes.wrapping_add(bytes);
        self.heap.p().cast::<ExternalMemoryAccounter>().increase(self.heap.isolate().cast(), bytes);
    }

    pub unsafe fn decrement_external_memory_counters(&self, bytes: usize) {
        if bytes == 0 {
            return;
        }
        self.m().total_bytes = self.total_bytes.wrapping_sub(bytes);
        self.heap.p().cast::<ExternalMemoryAccounter>().decrease(self.heap.isolate().cast(), bytes);
    }

    pub unsafe fn finalize_and_delete(extension: Ptr<ArrayBufferExtension>) {
        extension.zap_external_pointer_table_entry();
        if !extension.is_null() {
            extension.destroy();
            Malloced::operator_delete(extension.cast());
        }
    }
}

impl SweepingJob {
    pub unsafe fn sweep(&self, delegate: Ptr<JobDelegate>) {
        check!(!self.state.is_done(), c"!state_.IsDone()");
        let is_finished: bool = match self.type_ {
            ArrayBufferSweeperSweepingType::Young => self.sweep_young(delegate),
            ArrayBufferSweeperSweepingType::Full => self.sweep_full(delegate),
        };
        if is_finished {
            self.state.set_done();
        }
    }

    pub unsafe fn sweep_full(&self, delegate: Ptr<JobDelegate>) -> bool {
        synchronization_point!(string_view::of(c"SweepArrayBufferFull"));
        rt::dcheck!(matches!(self.type_, ArrayBufferSweeperSweepingType::Full));
        if !self.sweep_list_full(delegate, self.young.p(), ArrayBufferExtensionAge::Young) {
            return false;
        }
        self.sweep_list_full(delegate, self.old.p(), ArrayBufferExtensionAge::Old)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn sweep_list_full(
        &self,
        delegate: Ptr<JobDelegate>,
        list: Ptr<ArrayBufferList>,
        age: ArrayBufferExtensionAge,
    ) -> bool {
        let mut current = list.head;
        let new_old = self.state.new_old.p();
        let mut freed_bytes: usize = 0;
        let mut accounted_bytes: usize = 0;
        let mut swept_extensions: usize = 0;
        while !current.is_null() {
            rt::dcheck!(list.age == current.age());
            let is = (swept_extensions & (256 - 1)) == 0;
            swept_extensions = swept_extensions.wrapping_add(1);
            if is {
                if delegate.should_yield() {
                    break;
                }
            }
            let next = current.next();
            if !current.is_marked() {
                freed_bytes = freed_bytes.wrapping_add(current.accounting_length());
                ArrayBufferSweeper::finalize_and_delete(current);
            } else {
                current.unmark();
                accounted_bytes = accounted_bytes.wrapping_add(new_old.append(current));
            }
            current = next;
        }
        if matches!(age, ArrayBufferExtensionAge::Young) {
            self.state.m().young_bytes_accounted =
                self.state.young_bytes_accounted.wrapping_add(freed_bytes.wrapping_add(accounted_bytes));
        } else {
            self.state.m().old_bytes_accounted =
                self.state.old_bytes_accounted.wrapping_add(freed_bytes.wrapping_add(accounted_bytes));
        }
        list.m().head = current;
        current.is_null()
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns true if sweeping finished. Returns false if sweeping yielded while
    /// there are still array buffers left to sweep.
    pub unsafe fn sweep_young(&self, delegate: Ptr<JobDelegate>) -> bool {
        synchronization_point!(string_view::of(c"SweepArrayBufferYoung"));
        rt::dcheck!(matches!(self.type_, ArrayBufferSweeperSweepingType::Young));
        let mut current = self.young.head;
        let new_old = self.state.new_old.p();
        let new_young = self.state.new_young.p();
        let mut freed_bytes: usize = 0;
        let mut accounted_bytes: usize = 0;
        let mut swept_extensions: usize = 0;
        while !current.is_null() {
            rt::dcheck!(matches!(current.age(), ArrayBufferExtensionAge::Young));
            let is = (swept_extensions & (256 - 1)) == 0;
            swept_extensions = swept_extensions.wrapping_add(1);
            if is {
                if delegate.should_yield() {
                    break;
                }
            }
            let next = current.next();
            if !current.is_young_marked() {
                let bytes = current.accounting_length();
                // Minor GCs don't run during major marking, and full sweeping clears all
                // mark bits before the next minor GC.
                rt::dcheck!(!current.is_marked());
                ArrayBufferSweeper::finalize_and_delete(current);
                if bytes != 0 {
                    freed_bytes = freed_bytes.wrapping_add(bytes);
                }
            } else if matches!(self.treat_all_young_as_promoted, TreatAllYoungAsPromoted::Yes)
                || current.is_young_promoted()
            {
                current.young_unmark();
                accounted_bytes = accounted_bytes.wrapping_add(new_old.append(current));
            } else {
                current.young_unmark();
                accounted_bytes = accounted_bytes.wrapping_add(new_young.append(current));
            }
            current = next;
        }
        // Update young/old_bytes_accounted_; the worker may see a difference between
        // this and `initial_young/old_bytes_` due to concurrent main thread
        // adjustments.
        self.state.m().young_bytes_accounted =
            self.state.young_bytes_accounted.wrapping_add(freed_bytes.wrapping_add(accounted_bytes));
        self.m().young.head = current;
        synchronization_point_test_only!(string_view::of(c"SweepArrayBufferYoungFinished"));
        current.is_null()
    }
}

impl ArrayBufferSweeper {
    pub unsafe fn get_trace_id_for_flow_event(&self) -> usize {
        self.p().raw() as usize ^ self.heap.tracer().current_epoch() as usize
    }

    pub unsafe fn get_bytes(&self) -> usize { self.total_bytes }

    pub unsafe fn bytes_for_testing(&self) -> usize { self.young().bytes_slow().wrapping_add(self.old().bytes_slow()) }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/array_buffer_sweeper.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
