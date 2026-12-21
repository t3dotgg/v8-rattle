// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/array-buffer-sweeper.cc, src/heap/array-buffer-sweeper.h
// What libv8.so has in another form than src/heap/array_buffer_sweeper.rs, or alone.

use super::*;
use crate::include::v8_platform::{JobDelegateVtable, JobHandleVtable};

impl ArrayBufferSweeperSweepingState {
    #[inline]
    pub unsafe fn start_background_sweeping(&self) {
        let object = self.job_handle.arrow();
        ((*object.cast::<Ptr<JobHandleVtable>>()).notify_concurrency_increase)(object.raw());
    }

    #[inline]
    pub unsafe fn finish_sweeping(&self) {
        let object = self.job_handle.arrow();
        ((*object.cast::<Ptr<JobHandleVtable>>()).join)(object.raw());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweepingJobVtable {
    pub destroy: unsafe extern "C" fn(*mut SweepingJob),
    pub delete: unsafe extern "C" fn(*mut SweepingJob),
    pub run: unsafe extern "C" fn(*mut SweepingJob, *mut JobDelegate),
    pub get_max_concurrency: unsafe extern "C" fn(*const SweepingJob, usize) -> usize,
}

unsafe extern "C" fn sweeping_job_vtable_destroy(p0: *mut SweepingJob) { (*p0).destroy() }

unsafe extern "C" fn sweeping_job_vtable_delete(p0: *mut SweepingJob) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn sweeping_job_vtable_run(p0: *mut SweepingJob, p1: *mut JobDelegate) { (*p0).run(Ptr::new(p1)) }

unsafe extern "C" fn sweeping_job_vtable_get_max_concurrency(p0: *const SweepingJob, p1: usize) -> usize {
    (*p0).get_max_concurrency(p1)
}

pub static SWEEPING_JOB_VTABLE: rt::Const<(rt::VTable<SweepingJobVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SweepingJobVtable {
        destroy: sweeping_job_vtable_destroy,
        delete: sweeping_job_vtable_delete,
        run: sweeping_job_vtable_run,
        get_max_concurrency: sweeping_job_vtable_get_max_concurrency,
    },
},));

impl SweepingJob {
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(self.heap.isolate()));
        let thread_kind: ThreadKind =
            if ((*delegate.cast::<Ptr<JobDelegateVtable>>()).is_joining_thread)(delegate.raw()) {
                ThreadKind::Main
            } else {
                ThreadKind::Background
            };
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
            if !finished {
                return;
            }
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

impl SweepingJob {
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
            let is = (swept_extensions & (256 - 1)) == 0;
            swept_extensions = swept_extensions.wrapping_add(1);
            if is {
                if ((*delegate.cast::<Ptr<JobDelegateVtable>>()).should_yield)(delegate.raw()) {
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

    /// Returns true if sweeping finished. Returns false if sweeping yielded while
    /// there are still array buffers left to sweep.
    pub unsafe fn sweep_young(&self, delegate: Ptr<JobDelegate>) -> bool {
        synchronization_point!(string_view::of(c"SweepArrayBufferYoung"));
        let mut current = self.young.head;
        let new_old = self.state.new_old.p();
        let new_young = self.state.new_young.p();
        let mut freed_bytes: usize = 0;
        let mut accounted_bytes: usize = 0;
        let mut swept_extensions: usize = 0;
        while !current.is_null() {
            let is = (swept_extensions & (256 - 1)) == 0;
            swept_extensions = swept_extensions.wrapping_add(1);
            if is {
                if ((*delegate.cast::<Ptr<JobDelegateVtable>>()).should_yield)(delegate.raw()) {
                    break;
                }
            }
            let next = current.next();
            if !current.is_young_marked() {
                let bytes = current.accounting_length();
                // Minor GCs don't run during major marking, and full sweeping clears all
                // mark bits before the next minor GC.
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
