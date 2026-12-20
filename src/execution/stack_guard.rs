// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/stack-guard.cc, src/execution/stack-guard.h

use crate::include::v8_internal::KB;
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_6013};
use crate::lib::array::__Cr_array_b7f31;
use crate::src::base::atomicops::{
    Relaxed_CompareAndSwap_isize, Relaxed_Load_i8, Relaxed_Load_isize, Relaxed_Store_i8, Relaxed_Store_isize,
};
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::base::platform::platform::Stack;
use crate::src::baseline::baseline_batch_compiler::BaselineBatchCompiler;
use crate::src::common::assert_scope::DisallowSideEffectsInInterruptHandler;
use crate::src::common::globals::kSystemPointerSize;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileDispatcher;
use crate::src::debug::debug::Debug;
use crate::src::execution::futex_emulation::FutexWaitListNode;
use crate::src::execution::interrupts_scope::InterruptsScope;
use crate::src::execution::isolate::{ExecutionAccess, Isolate, Isolate_PerIsolateThreadData};
use crate::src::execution::simulator::SimulatorStack;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::logging::counters::{Counters, StatsCounter};
use crate::src::maglev::maglev_concurrent_dispatcher::MaglevConcurrentDispatcher;
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::visitors::RootVisitor;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::memcopy::MemCopy;
use crate::src::wasm::wasm_engine::{GetWasmEngine, WasmEngine};
use rt::offset_of;

impl StackGuard {
    /// You should hold the ExecutionAccess lock when calling this method.
    #[inline]
    pub unsafe fn update_interrupt_requests_and_stack_limits(this: *mut Self, lock: *const ExecutionAccess) {
        if Self::has_pending_interrupts(this, lock) {
            StackGuard_ThreadLocal::set_jslimit(&raw mut (*this).thread_local_, Self::kInterruptLimit);
        } else {
            StackGuard_ThreadLocal::set_jslimit(&raw mut (*this).thread_local_, (*this).thread_local_.real_jslimit_);
        }
        let mut range_1 = __Cr_array_b7f31::<i32, 3> {
            __elems_: [
                stack_guard_interrupt_level::kNoGC,
                stack_guard_interrupt_level::kNoHeapWrites,
                stack_guard_interrupt_level::kAnyEffect,
            ],
        };
        for level_ in rt::values(
            __Cr_array_b7f31::<i32, 3>::begin(&raw mut range_1).__i_,
            __Cr_array_b7f31::<i32, 3>::end(&raw mut range_1).__i_,
        ) {
            StackGuard_ThreadLocal::set_interrupt_requested(
                &raw mut (*this).thread_local_,
                level_,
                (Self::InterruptLevelMask(level_) & (*this).thread_local_.interrupt_flags_) != 0,
            );
        }
    }

    /// Pass the address beyond which the stack should not grow. The stack
    /// is assumed to grow downwards.
    /// When executing on the simulator, we set the stack limits to the limits of
    /// the simulator's stack instead of using {limit}.
    pub unsafe fn SetStackLimit(this: *mut Self, limit: usize) {
        let mut access = ExecutionAccess::new((*this).isolate_);
        let _access = rt::guard(&raw mut access);
        Self::SetStackLimitInternal(
            this,
            &raw const access,
            limit,
            SimulatorStack::JsLimitFromCLimit((*this).isolate_, limit),
        );
    }

    pub unsafe fn SetStackLimitInternal(this: *mut Self, lock: *const ExecutionAccess, limit: usize, jslimit: usize) {
        // If the current limits are special (e.g. due to a pending interrupt) then
        // leave them alone.
        if StackGuard_ThreadLocal::jslimit(&raw mut (*this).thread_local_) == (*this).thread_local_.real_jslimit_ {
            StackGuard_ThreadLocal::set_jslimit(&raw mut (*this).thread_local_, jslimit);
        }
        (*this).thread_local_.real_jslimit_ = jslimit;
    }

    /// Try to compare and swap the given jslimit without the ExecutionAccess lock.
    /// Expects potential concurrent writes of the interrupt limit, and of the
    /// interrupt limit only.
    pub unsafe fn SetStackLimitForStackSwitching(this: *mut Self, limit: usize) {
        // Try to compare and swap the new jslimit without the ExecutionAccess lock.
        Relaxed_CompareAndSwap_isize(
            &raw mut (*this).thread_local_.jslimit_,
            (*this).thread_local_.real_jslimit_ as isize,
            limit as isize,
        );
        // Either way, set the real limit. This does not require synchronization.
        (*this).thread_local_.real_jslimit_ = limit;
    }

    pub unsafe fn PushInterruptsScope(this: *mut Self, scope: *mut InterruptsScope) {
        let mut access = ExecutionAccess::new((*this).isolate_);
        let _access = rt::guard(&raw mut access);
        if (*scope).mode_ == InterruptsScope::kPostponeInterrupts {
            // Intercept already requested interrupts.
            let intercepted = (*this).thread_local_.interrupt_flags_ & (*scope).intercept_mask_;
            (*scope).intercepted_flags_ = intercepted;
            (*this).thread_local_.interrupt_flags_ &= !intercepted;
        } else {
            // Restore postponed interrupts.
            let mut restored_flags: u32 = 0;
            let mut current = (*this).thread_local_.interrupt_scopes_;
            while !current.is_null() {
                restored_flags |= (*current).intercepted_flags_ & (*scope).intercept_mask_;
                (*current).intercepted_flags_ &= !(*scope).intercept_mask_;
                current = (*current).prev_;
            }
            (*this).thread_local_.interrupt_flags_ |= restored_flags;
        }
        Self::update_interrupt_requests_and_stack_limits(this, &raw const access);
        // Add scope to the chain.
        (*scope).prev_ = (*this).thread_local_.interrupt_scopes_;
        (*this).thread_local_.interrupt_scopes_ = scope;
    }

    pub unsafe fn PopInterruptsScope(this: *mut Self) {
        let mut access = ExecutionAccess::new((*this).isolate_);
        let _access = rt::guard(&raw mut access);
        let top = (*this).thread_local_.interrupt_scopes_;
        if (*top).mode_ == InterruptsScope::kPostponeInterrupts {
            // Make intercepted interrupts active.
            (*this).thread_local_.interrupt_flags_ |= (*top).intercepted_flags_;
        } else {
            // Postpone existing interupts if needed.
            if !(*top).prev_.is_null() {
                let mut interrupt: u32 = 1;
                while interrupt < Self::ALL_INTERRUPTS {
                    let flag = interrupt;
                    if ((*this).thread_local_.interrupt_flags_ & flag) != 0
                        && InterruptsScope::Intercept((*top).prev_, flag)
                    {
                        (*this).thread_local_.interrupt_flags_ &= !flag;
                    }
                    interrupt = interrupt << 1;
                }
            }
        }
        Self::update_interrupt_requests_and_stack_limits(this, &raw const access);
        // Remove scope from chain.
        (*this).thread_local_.interrupt_scopes_ = (*top).prev_;
    }

    pub unsafe fn CheckInterrupt(this: *mut Self, flag: StackGuard_InterruptFlag) -> bool {
        let _access = rt::scoped(ExecutionAccess::new((*this).isolate_));
        ((*this).thread_local_.interrupt_flags_ & flag) != 0
    }

    pub unsafe fn RequestInterrupt(this: *mut Self, flag: StackGuard_InterruptFlag) {
        let mut access = ExecutionAccess::new((*this).isolate_);
        let _access = rt::guard(&raw mut access);
        // Check the chain of InterruptsScope for interception.
        if !(*this).thread_local_.interrupt_scopes_.is_null()
            && InterruptsScope::Intercept((*this).thread_local_.interrupt_scopes_, flag)
        {
            return;
        }
        // Not intercepted.  Set as active interrupt flag.
        (*this).thread_local_.interrupt_flags_ |= flag;
        Self::update_interrupt_requests_and_stack_limits(this, &raw const access);
        // If this isolate is waiting in a futex, notify it to wake up.
        FutexWaitListNode::NotifyWake(Isolate::futex_wait_list_node((*this).isolate_));
    }

    pub unsafe fn ClearInterrupt(this: *mut Self, flag: StackGuard_InterruptFlag) {
        let mut access = ExecutionAccess::new((*this).isolate_);
        let _access = rt::guard(&raw mut access);
        // Clear the interrupt flag from the chain of InterruptsScope.
        let mut current = (*this).thread_local_.interrupt_scopes_;
        while !current.is_null() {
            (*current).intercepted_flags_ &= !flag;
            current = (*current).prev_;
        }
        // Clear the interrupt flag from the active interrupt flags.
        (*this).thread_local_.interrupt_flags_ &= !flag;
        Self::update_interrupt_requests_and_stack_limits(this, &raw const access);
    }

    /// Special case of {HandleInterrupts}: checks for termination requests only.
    /// This is guaranteed to never cause GC, so can be used to interrupt
    /// long-running computations that are not GC-safe.
    pub unsafe fn HasTerminationRequest(this: *mut Self) -> bool {
        if !StackGuard_ThreadLocal::has_interrupt_requested(
            &raw mut (*this).thread_local_,
            stack_guard_interrupt_level::kNoGC,
        ) {
            return false;
        }
        let mut access = ExecutionAccess::new((*this).isolate_);
        let _access = rt::guard(&raw mut access);
        if ((*this).thread_local_.interrupt_flags_ & Self::TERMINATE_EXECUTION) != 0 {
            (*this).thread_local_.interrupt_flags_ &= !Self::TERMINATE_EXECUTION;
            Self::update_interrupt_requests_and_stack_limits(this, &raw const access);
            return true;
        }
        false
    }

    pub unsafe fn FetchAndClearInterrupts(this: *mut Self, level_: StackGuard_InterruptLevel) -> i32 {
        let mut access = ExecutionAccess::new((*this).isolate_);
        let _access = rt::guard(&raw mut access);
        let mut mask = Self::InterruptLevelMask(level_);
        if ((*this).thread_local_.interrupt_flags_ & Self::TERMINATE_EXECUTION) != 0 {
            // The TERMINATE_EXECUTION interrupt is special, since it terminates
            // execution but should leave V8 in a resumable state. If it exists, we only
            // fetch and clear that bit. On resume, V8 can continue processing other
            // interrupts.
            mask = Self::TERMINATE_EXECUTION;
        }
        let result = ((*this).thread_local_.interrupt_flags_ & mask) as i32;
        (*this).thread_local_.interrupt_flags_ &= !mask;
        Self::update_interrupt_requests_and_stack_limits(this, &raw const access);
        result
    }

    /// Threading support.
    pub unsafe fn ArchiveStackGuard(this: *mut Self, to: *mut i8) -> *mut i8 {
        let _access = rt::scoped(ExecutionAccess::new((*this).isolate_));
        MemCopy(
            to as *mut rt::c_void,
            &raw mut (*this).thread_local_ as *const rt::c_void,
            size_of::<StackGuard_ThreadLocal>(),
        );
        (*this).thread_local_ = StackGuard_ThreadLocal::new();
        to.add(size_of::<StackGuard_ThreadLocal>())
    }

    pub unsafe fn RestoreStackGuard(this: *mut Self, from: *mut i8) -> *mut i8 {
        let _access = rt::scoped(ExecutionAccess::new((*this).isolate_));
        MemCopy(
            &raw mut (*this).thread_local_ as *mut rt::c_void,
            from as *const rt::c_void,
            size_of::<StackGuard_ThreadLocal>(),
        );
        from.add(size_of::<StackGuard_ThreadLocal>())
    }

    pub unsafe fn FreeThreadResources(this: *mut Self) {
        let per_thread = Isolate::FindOrAllocatePerThreadDataForThisThread((*this).isolate_);
        Isolate_PerIsolateThreadData::set_stack_limit(per_thread, Self::real_climit(this));
    }
}

impl StackGuard_ThreadLocal {
    pub unsafe fn Initialize(this: *mut Self, isolate: *mut Isolate, lock: *const ExecutionAccess) {
        let kLimitSize = (*v8_flags.p()).stack_size.to_i32().wrapping_mul(KB) as usize;
        let limit = Stack::GetStackStart().to_usize().wrapping_sub(kLimitSize);
        (*this).real_jslimit_ = SimulatorStack::JsLimitFromCLimit(isolate, limit);
        Self::set_jslimit(this, SimulatorStack::JsLimitFromCLimit(isolate, limit));
        (*this).interrupt_scopes_ = std::ptr::null_mut::<InterruptsScope>();
        (*this).interrupt_flags_ = 0;
    }
}

impl StackGuard {
    /// Sets up the default stack guard for this thread.
    pub unsafe fn InitThread(this: *mut Self, lock: *const ExecutionAccess) {
        StackGuard_ThreadLocal::Initialize(&raw mut (*this).thread_local_, (*this).isolate_, lock);
        let per_thread = Isolate::FindOrAllocatePerThreadDataForThisThread((*this).isolate_);
        let stored_limit = Isolate_PerIsolateThreadData::stack_limit(per_thread);
        // You should hold the ExecutionAccess lock when you call this.
        if stored_limit != 0 {
            Self::SetStackLimit(this, stored_limit);
        }
    }
}

// --- C a l l s   t o   n a t i v e s ---

pub unsafe fn TestAndClear(bitfield: *mut i32, mask: i32) -> bool {
    let result = (*bitfield & mask) != 0;
    *bitfield &= !mask;
    result
}

impl StackGuard {
    /// If the stack guard is triggered, but it is not an actual
    /// stack overflow, then handle the interruption accordingly.
    /// Only interrupts that match the given `InterruptLevel` will be handled,
    /// leaving other interrupts pending as if this method had not been called.
    pub unsafe fn HandleInterrupts(this: *mut Self, level_: StackGuard_InterruptLevel) -> Tagged_Object {
        if FlagValues::verify_predictable.to_bool() {
            // Advance synthetic time by making a time request.
            Heap::MonotonicallyIncreasingTimeInMs(Isolate::heap((*this).isolate_));
        }
        // Fetch and clear interrupt bits in one go. See comments inside the method
        // for special handling of TERMINATE_EXECUTION.
        let mut interrupt_flags = Self::FetchAndClearInterrupts(this, level_);
        // All interrupts should be fully processed when returning from this method.
        // Temporary backmergeable fix until debugger/inspector reentrancy through
        // restricted interrupts is addressed properly (at which point full
        // DisallowJSObjectModification can be enforced here).
        let mut no_side_effects =
            __Cr_optional_695cf::<DisallowSideEffectsInInterruptHandler, __optional_move_base_6013>::__Cr_new_5e35f();
        let _no_side_effects = rt::guard(&raw mut no_side_effects);
        if level_ != stack_guard_interrupt_level::kAnyEffect {
            __Cr_optional_695cf::<DisallowSideEffectsInInterruptHandler, __optional_move_base_6013>::__Cr_emplace_Isolate_ptr_ref_0_Isolate_ptr_ref_467_ec6c9(&raw mut no_side_effects, &raw mut (*this).isolate_);
        }
        if TestAndClear(&raw mut interrupt_flags, Self::TERMINATE_EXECUTION as i32) {
            return Isolate::TerminateExecution((*this).isolate_);
        }
        if TestAndClear(&raw mut interrupt_flags, Self::GC_REQUEST as i32) {
            Heap::HandleGCRequest(Isolate::heap((*this).isolate_));
        }
        if TestAndClear(&raw mut interrupt_flags, Self::START_INCREMENTAL_MARKING as i32) {
            Heap::StartIncrementalMarkingOnInterrupt(Isolate::heap((*this).isolate_));
        }
        if TestAndClear(&raw mut interrupt_flags, Self::GLOBAL_SAFEPOINT as i32) {
            LocalHeap::Safepoint(Isolate::main_thread_local_heap((*this).isolate_));
        }
        if TestAndClear(&raw mut interrupt_flags, Self::GROW_SHARED_MEMORY as i32) {
            BackingStore::UpdateSharedWasmMemoryObjects((*this).isolate_);
        }
        if TestAndClear(&raw mut interrupt_flags, Self::LOG_WASM_CODE as i32) {
            WasmEngine::LogOutstandingCodesForIsolate(GetWasmEngine(), (*this).isolate_);
        }
        if TestAndClear(&raw mut interrupt_flags, Self::WASM_CODE_GC as i32) {
            WasmEngine::ReportLiveCodeFromStackForGC(GetWasmEngine(), (*this).isolate_);
        }
        if TestAndClear(&raw mut interrupt_flags, Self::INSTALL_CODE as i32) {
            OptimizingCompileDispatcher::InstallOptimizedFunctions(Isolate::optimizing_compile_dispatcher(
                (*this).isolate_,
            ));
        }
        if TestAndClear(&raw mut interrupt_flags, Self::INSTALL_BASELINE_CODE as i32) {
            BaselineBatchCompiler::InstallBatch(Isolate::baseline_batch_compiler((*this).isolate_));
        }
        if TestAndClear(&raw mut interrupt_flags, Self::INSTALL_MAGLEV_CODE as i32) {
            MaglevConcurrentDispatcher::FinalizeFinishedJobs(Isolate::maglev_concurrent_dispatcher((*this).isolate_));
        }
        if TestAndClear(&raw mut interrupt_flags, Self::API_INTERRUPT as i32) {
            // Callbacks must be invoked outside of ExecutionAccess lock.
            Isolate::InvokeApiInterruptCallbacks((*this).isolate_);
            if Debug::IsRestartFrameScheduled(Isolate::debug((*this).isolate_)) {
                return Isolate::TerminateExecution((*this).isolate_);
            }
        }
        StatsCounter::Increment(Counters::stack_interrupts(Isolate::counters((*this).isolate_)), 1);
        Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).undefined_value().base.base.base,
        )
    }
}

/// StackGuard contains the handling of the limits that are used to limit the
/// number of nested invocations of JavaScript and the stack size used in each
/// invocation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackGuard {
    /// TODO(isolates): Technically this could be calculated directly from a
    ///                 pointer to StackGuard.
    pub isolate_: *mut Isolate,
    pub thread_local_: StackGuard_ThreadLocal,
}
const _: () = assert!(StackGuard::ALL_INTERRUPTS < u32::MAX);

impl StackGuard {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        Self { isolate_: isolate, thread_local_: StackGuard_ThreadLocal::new() }
    }

    #[inline]
    pub unsafe fn ArchiveSpacePerThread() -> i32 { size_of::<StackGuard_ThreadLocal>() as i32 }
}

/// Code locations that check for interrupts might only handle a subset of the
/// available interrupts, expressed as an `InterruptLevel`. These levels are
/// also associated with side effects that are allowed for the respective
/// level. The levels are inclusive, which is specified using the order in the
/// enum. For example, a site that handles `kAnyEffect` will also handle the
/// preceding levels.
pub type StackGuard_InterruptLevel = i32;
pub mod stack_guard_interrupt_level {
    pub const kNoGC: i32 = 0;
    pub const kNoHeapWrites: i32 = 1;
    pub const kAnyEffect: i32 = 2;
}

impl StackGuard {
    pub const kNumberOfInterruptLevels: i32 = 3;

    #[inline]
    pub unsafe fn CheckGC(this: *mut Self) -> bool { Self::CheckInterrupt(this, Self::GC_REQUEST) }

    #[inline]
    pub unsafe fn CheckInstallCode(this: *mut Self) -> bool { Self::CheckInterrupt(this, Self::INSTALL_CODE) }

    #[inline]
    pub unsafe fn CheckInstallMaglevCode(this: *mut Self) -> bool {
        Self::CheckInterrupt(this, Self::INSTALL_MAGLEV_CODE)
    }

    #[inline]
    pub unsafe fn CheckTerminateExecution(this: *mut Self) -> bool {
        Self::CheckInterrupt(this, Self::TERMINATE_EXECUTION)
    }

    #[inline]
    pub unsafe fn ClearGC(this: *mut Self) { Self::ClearInterrupt(this, Self::GC_REQUEST); }

    #[inline]
    pub unsafe fn ClearInstallCode(this: *mut Self) { Self::ClearInterrupt(this, Self::INSTALL_CODE); }

    #[inline]
    pub unsafe fn ClearInstallMaglevCode(this: *mut Self) { Self::ClearInterrupt(this, Self::INSTALL_MAGLEV_CODE); }

    #[inline]
    pub unsafe fn ClearStartIncrementalMarking(this: *mut Self) {
        Self::ClearInterrupt(this, Self::START_INCREMENTAL_MARKING);
    }

    #[inline]
    pub unsafe fn ClearTerminateExecution(this: *mut Self) { Self::ClearInterrupt(this, Self::TERMINATE_EXECUTION); }

    #[inline]
    pub unsafe fn RequestApiInterrupt(this: *mut Self) { Self::RequestInterrupt(this, Self::API_INTERRUPT); }

    #[inline]
    pub unsafe fn RequestGC(this: *mut Self) { Self::RequestInterrupt(this, Self::GC_REQUEST); }

    #[inline]
    pub unsafe fn RequestGlobalSafepoint(this: *mut Self) { Self::RequestInterrupt(this, Self::GLOBAL_SAFEPOINT); }

    #[inline]
    pub unsafe fn RequestGrowSharedMemory(this: *mut Self) { Self::RequestInterrupt(this, Self::GROW_SHARED_MEMORY); }

    #[inline]
    pub unsafe fn RequestInstallBaselineCode(this: *mut Self) {
        Self::RequestInterrupt(this, Self::INSTALL_BASELINE_CODE);
    }

    #[inline]
    pub unsafe fn RequestInstallCode(this: *mut Self) { Self::RequestInterrupt(this, Self::INSTALL_CODE); }

    #[inline]
    pub unsafe fn RequestInstallMaglevCode(this: *mut Self) { Self::RequestInterrupt(this, Self::INSTALL_MAGLEV_CODE); }

    #[inline]
    pub unsafe fn RequestLogWasmCode(this: *mut Self) { Self::RequestInterrupt(this, Self::LOG_WASM_CODE); }

    #[inline]
    pub unsafe fn RequestStartIncrementalMarking(this: *mut Self) {
        Self::RequestInterrupt(this, Self::START_INCREMENTAL_MARKING);
    }

    #[inline]
    pub unsafe fn RequestTerminateExecution(this: *mut Self) {
        Self::RequestInterrupt(this, Self::TERMINATE_EXECUTION);
    }

    #[inline]
    pub unsafe fn RequestWasmCodeGC(this: *mut Self) { Self::RequestInterrupt(this, Self::WASM_CODE_GC); }
}

/// Flag used to set the interrupt causes.
pub type StackGuard_InterruptFlag = u32;
impl StackGuard {
    pub const TERMINATE_EXECUTION: StackGuard_InterruptFlag = 1 << 0;
    pub const GC_REQUEST: StackGuard_InterruptFlag = 1 << 1;
    pub const INSTALL_CODE: StackGuard_InterruptFlag = 1 << 2;
    pub const INSTALL_BASELINE_CODE: StackGuard_InterruptFlag = 1 << 3;
    pub const API_INTERRUPT: StackGuard_InterruptFlag = 1 << 4;
    pub const GROW_SHARED_MEMORY: StackGuard_InterruptFlag = 1 << 5;
    pub const LOG_WASM_CODE: StackGuard_InterruptFlag = 1 << 6;
    pub const WASM_CODE_GC: StackGuard_InterruptFlag = 1 << 7;
    pub const INSTALL_MAGLEV_CODE: StackGuard_InterruptFlag = 1 << 8;
    pub const GLOBAL_SAFEPOINT: StackGuard_InterruptFlag = 1 << 9;
    pub const START_INCREMENTAL_MARKING: StackGuard_InterruptFlag = 1 << 10;
    pub const ALL_INTERRUPTS: StackGuard_InterruptFlag = Self::TERMINATE_EXECUTION
        | Self::GC_REQUEST
        | Self::INSTALL_CODE
        | Self::INSTALL_BASELINE_CODE
        | Self::API_INTERRUPT
        | Self::GROW_SHARED_MEMORY
        | Self::LOG_WASM_CODE
        | Self::WASM_CODE_GC
        | Self::INSTALL_MAGLEV_CODE
        | Self::GLOBAL_SAFEPOINT
        | Self::START_INCREMENTAL_MARKING
        | 0;

    #[inline]
    pub unsafe fn InterruptLevelMask(level_: StackGuard_InterruptLevel) -> StackGuard_InterruptFlag {
        (if stack_guard_interrupt_level::kNoGC <= level_ { Self::TERMINATE_EXECUTION } else { 0 })
            | if stack_guard_interrupt_level::kNoHeapWrites <= level_ { Self::GC_REQUEST } else { 0 }
            | if stack_guard_interrupt_level::kAnyEffect <= level_ { Self::INSTALL_CODE } else { 0 }
            | if stack_guard_interrupt_level::kAnyEffect <= level_ { Self::INSTALL_BASELINE_CODE } else { 0 }
            | if stack_guard_interrupt_level::kNoHeapWrites <= level_ { Self::API_INTERRUPT } else { 0 }
            | if stack_guard_interrupt_level::kNoGC <= level_ { Self::GROW_SHARED_MEMORY } else { 0 }
            | if stack_guard_interrupt_level::kAnyEffect <= level_ { Self::LOG_WASM_CODE } else { 0 }
            | if stack_guard_interrupt_level::kNoHeapWrites <= level_ { Self::WASM_CODE_GC } else { 0 }
            | if stack_guard_interrupt_level::kAnyEffect <= level_ { Self::INSTALL_MAGLEV_CODE } else { 0 }
            | if stack_guard_interrupt_level::kNoHeapWrites <= level_ { Self::GLOBAL_SAFEPOINT } else { 0 }
            | if stack_guard_interrupt_level::kNoHeapWrites <= level_ { Self::START_INCREMENTAL_MARKING } else { 0 }
    }

    #[inline]
    pub unsafe fn climit(this: *mut Self) -> usize { StackGuard_ThreadLocal::jslimit(&raw mut (*this).thread_local_) }

    /// This provides an asynchronous read of the stack limits for the current
    /// thread.  There are no locks protecting this, but it is assumed that you
    /// have the global V8 lock if you are using multiple V8 threads.
    #[inline]
    pub unsafe fn real_climit(this: *mut Self) -> usize { (*this).thread_local_.real_jslimit_ }

    #[inline]
    pub unsafe fn real_jslimit(this: *mut Self) -> usize { (*this).thread_local_.real_jslimit_ }

    #[inline]
    pub unsafe fn address_of_jslimit(this: *mut Self) -> usize { &raw mut (*this).thread_local_.jslimit_ as usize }

    #[inline]
    pub unsafe fn address_of_real_jslimit(this: *mut Self) -> usize {
        &raw mut (*this).thread_local_.real_jslimit_ as usize
    }

    #[inline]
    pub unsafe fn address_of_interrupt_request(this: *mut Self, level_: StackGuard_InterruptLevel) -> usize {
        (&raw mut (*this).thread_local_.interrupt_requested_ as *mut i8).offset(level_ as isize) as usize
    }

    #[inline]
    pub unsafe fn jslimit_offset() -> i32 {
        (offset_of!(Self, thread_local_) + offset_of!(StackGuard_ThreadLocal, jslimit_)) as i32
    }

    #[inline]
    pub unsafe fn real_jslimit_offset() -> i32 {
        (offset_of!(Self, thread_local_) + offset_of!(StackGuard_ThreadLocal, real_jslimit_)) as i32
    }

    #[inline]
    pub unsafe fn no_heap_write_interrupt_request_offset() -> i32 {
        (offset_of!(Self, thread_local_)
            + offset_of!(StackGuard_ThreadLocal, interrupt_requested_)
            + stack_guard_interrupt_level::kNoHeapWrites as usize) as i32
    }

    pub const kSizeInBytes: i32 = 8 * kSystemPointerSize;

    #[inline]
    pub unsafe fn Iterate(v: *mut RootVisitor, thread_storage: *mut i8) -> *mut i8 {
        thread_storage.offset(Self::ArchiveSpacePerThread() as isize)
    }

    /// You should hold the ExecutionAccess lock when calling this method.
    #[inline]
    pub unsafe fn has_pending_interrupts(this: *mut Self, lock: *const ExecutionAccess) -> bool {
        (*this).thread_local_.interrupt_flags_ != 0
    }

    pub const kInterruptLimit: usize = 0xfffffffffffffffe;

    pub const kIllegalLimit: usize = 0xfffffffffffffff8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackGuard_ThreadLocal {
    // The stack limit has two values: the one with the real_ prefix is the
    // actual stack limit set for the VM.  The one without the real_ prefix has
    // the same value as the actual stack limit except when there is an
    // interruption (e.g. debug break or preemption) in which case it is lowered
    // to make stack checks fail. Both the generated code and the runtime system
    // check against the one without the real_ prefix.
    // For simulator builds, we also use a separate C++ stack limit.
    /// Actual JavaScript stack limit set for the VM.
    pub real_jslimit_: usize,
    /// Padding to match the missing {real_climit_} field, renamed to make it
    /// explicit that this field is unused in this configuration. But the padding
    /// field is needed:
    /// - To keep the isolate's LinearAllocationArea fields from crossing cache
    /// lines (see Isolate::CheckIsolateLayout).
    /// - To ensure that jslimit_offset() is the same in mksnapshot and in V8:
    /// When cross-compiling V8, mksnapshot's host and target may be different
    /// even if they are the same for V8, which results in a different value for
    /// USE_SIMULATOR. Without this padding, this causes the builtins to use the
    /// wrong jslimit_offset() for stack checks.
    pub padding1_: usize,
    /// jslimit_ and climit_ can be read without any lock.
    /// Writing requires the ExecutionAccess lock, or may be updated with a
    /// strong compare-and-swap (e.g. for stack-switching).
    pub jslimit_: isize,
    /// See {padding1_}.
    pub padding2_: usize,
    /// Interrupt request bytes can be read without any lock.
    /// Writing requires the ExecutionAccess lock.
    pub interrupt_requested_: [i8; StackGuard::kNumberOfInterruptLevels as usize],
    pub interrupt_scopes_: *mut InterruptsScope,
    pub interrupt_flags_: u32,
}

impl StackGuard_ThreadLocal {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            real_jslimit_: StackGuard::kIllegalLimit,
            padding1_: 0,
            jslimit_: StackGuard::kIllegalLimit as isize,
            padding2_: 0,
            interrupt_requested_: [false as i8, false as i8, false as i8],
            interrupt_scopes_: std::ptr::null_mut::<InterruptsScope>(),
            interrupt_flags_: 0,
        }
    }

    #[inline]
    pub unsafe fn jslimit(this: *mut Self) -> usize {
        base_bit_cast_T_144_2b5b3::<isize, usize>(&Relaxed_Load_isize(&raw const (*this).jslimit_))
    }

    #[inline]
    pub unsafe fn set_jslimit(this: *mut Self, limit: usize) {
        Relaxed_Store_isize(&raw mut (*this).jslimit_, limit as isize);
    }

    #[inline]
    pub unsafe fn set_interrupt_requested(this: *mut Self, level_: StackGuard_InterruptLevel, requested: bool) {
        Relaxed_Store_i8((&raw mut (*this).interrupt_requested_ as *mut i8).offset(level_ as isize), requested as i8);
    }

    #[inline]
    pub unsafe fn has_interrupt_requested(this: *mut Self, level_: StackGuard_InterruptLevel) -> bool {
        Relaxed_Load_i8((&raw mut (*this).interrupt_requested_ as *mut i8).offset(level_ as isize)) != 0
    }
}

const _: () = assert!(StackGuard::kSizeInBytes as usize == size_of::<StackGuard>());
