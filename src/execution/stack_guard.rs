// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/stack-guard.cc, src/execution/stack-guard.h

use crate::include::v8_internal::KB;
use crate::lib::array::array;
use crate::lib::optional::OptionalDisallowSideEffectsInInterruptHandler;
use crate::src::base::atomicops::{
    relaxed_compare_and_swap_isize, relaxed_load_i8, relaxed_load_isize, relaxed_store_i8, relaxed_store_isize,
};
use crate::src::base::macros::bit_cast;
use crate::src::base::platform::platform::Stack;
use crate::src::common::globals::SYSTEM_POINTER_SIZE;
use crate::src::execution::interrupts_scope::{InterruptsScope, InterruptsScopeMode};
use crate::src::execution::isolate::{ExecutionAccess, Isolate};
use crate::src::execution::simulator::SimulatorStack;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::visitors::RootVisitor;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::memcopy::mem_copy;
use crate::src::wasm::wasm_engine::get_wasm_engine;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

/// StackGuard contains the handling of the limits that are used to limit the
/// number of nested invocations of JavaScript and the stack size used in each
/// invocation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackGuard {
    /// TODO(isolates): Technically this could be calculated directly from a
    ///                 pointer to StackGuard.
    pub isolate: Ptr<Isolate>,
    pub thread_local: StackGuardThreadLocal,
}
const _: () = assert!(StackGuard::ALL_INTERRUPTS < u32::MAX);

/// Code locations that check for interrupts might only handle a subset of the
/// available interrupts, expressed as an `InterruptLevel`. These levels are
/// also associated with side effects that are allowed for the respective
/// level. The levels are inclusive, which is specified using the order in the
/// enum. For example, a site that handles `kAnyEffect` will also handle the
/// preceding levels.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InterruptLevel {
    NoGC,
    NoHeapWrites,
    AnyEffect,
}

/// Flag used to set the interrupt causes.
pub type InterruptFlag = u32;
impl StackGuard {
    pub const TERMINATE_EXECUTION: InterruptFlag = 1 << 0;
    pub const GC_REQUEST: InterruptFlag = 1 << 1;
    pub const INSTALL_CODE: InterruptFlag = 1 << 2;
    pub const INSTALL_BASELINE_CODE: InterruptFlag = 1 << 3;
    pub const API_INTERRUPT: InterruptFlag = 1 << 4;
    pub const GROW_SHARED_MEMORY: InterruptFlag = 1 << 5;
    pub const LOG_WASM_CODE: InterruptFlag = 1 << 6;
    pub const WASM_CODE_GC: InterruptFlag = 1 << 7;
    pub const INSTALL_MAGLEV_CODE: InterruptFlag = 1 << 8;
    pub const GLOBAL_SAFEPOINT: InterruptFlag = 1 << 9;
    pub const START_INCREMENTAL_MARKING: InterruptFlag = 1 << 10;
    pub const ALL_INTERRUPTS: InterruptFlag = Self::TERMINATE_EXECUTION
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackGuardThreadLocal {
    // The stack limit has two values: the one with the real prefix is the
    // actual stack limit set for the VM.  The one without the real prefix has
    // the same value as the actual stack limit except when there is an
    // interruption (e.g. debug break or preemption) in which case it is lowered
    // to make stack checks fail. Both the generated code and the runtime system
    // check against the one without the real prefix.
    // For simulator builds, we also use a separate C++ stack limit.
    /// Actual JavaScript stack limit set for the VM.
    pub real_jslimit: usize,
    /// Padding to match the missing {real_climit} field, renamed to make it
    /// explicit that this field is unused in this configuration. But the padding
    /// field is needed:
    /// - To keep the isolate's LinearAllocationArea fields from crossing cache
    /// lines (see Isolate::check_isolate_layout).
    /// - To ensure that jslimit_offset() is the same in mksnapshot and in V8:
    /// When cross-compiling V8, mksnapshot's host and target may be different
    /// even if they are the same for V8, which results in a different value for
    /// USE_SIMULATOR. Without this padding, this causes the builtins to use the
    /// wrong jslimit_offset() for stack checks.
    pub padding1: usize,
    /// jslimit and climit can be read without any lock.
    /// Writing requires the ExecutionAccess lock, or may be updated with a
    /// strong compare-and-swap (e.g. for stack-switching).
    pub jslimit: isize,
    /// See {padding1}.
    pub padding2: usize,
    /// Interrupt request bytes can be read without any lock.
    /// Writing requires the ExecutionAccess lock.
    pub interrupt_requested: [i8; StackGuard::NUMBER_OF_INTERRUPT_LEVELS as usize],
    pub interrupt_scopes: Ptr<InterruptsScope>,
    pub interrupt_flags: u32,
}

impl StackGuardThreadLocal {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            real_jslimit: StackGuard::ILLEGAL_LIMIT,
            padding1: 0,
            jslimit: StackGuard::ILLEGAL_LIMIT as isize,
            padding2: 0,
            interrupt_requested: [false as i8, false as i8, false as i8],
            interrupt_scopes: Ptr::null(),
            interrupt_flags: 0,
        }
    }

    #[inline]
    pub unsafe fn jslimit(&self) -> usize { bit_cast(Ptr::to(&mut relaxed_load_isize(self.jslimit.p().raw()))) }

    #[inline]
    pub unsafe fn set_jslimit(&self, limit: usize) { relaxed_store_isize(self.jslimit.p().raw(), limit as isize); }

    #[inline]
    pub unsafe fn set_interrupt_requested(&self, level_: InterruptLevel, requested: bool) {
        relaxed_store_i8(self.interrupt_requested.p().cast::<i8>().offset(level_ as isize).raw(), requested as i8);
    }

    #[inline]
    pub unsafe fn has_interrupt_requested(&self, level_: InterruptLevel) -> bool {
        relaxed_load_i8(self.interrupt_requested.p().cast::<i8>().offset(level_ as isize).raw()) != 0
    }
}

impl StackGuard {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self { Self { isolate, thread_local: StackGuardThreadLocal::new() } }

    #[inline]
    pub unsafe fn archive_space_per_thread() -> i32 { size_of::<StackGuardThreadLocal>() as i32 }

    pub const NUMBER_OF_INTERRUPT_LEVELS: i32 = 3;

    #[inline]
    pub unsafe fn check_gc(&self) -> bool { self.check_interrupt(Self::GC_REQUEST) }

    #[inline]
    pub unsafe fn check_install_code(&self) -> bool { self.check_interrupt(Self::INSTALL_CODE) }

    #[inline]
    pub unsafe fn check_install_maglev_code(&self) -> bool { self.check_interrupt(Self::INSTALL_MAGLEV_CODE) }

    #[inline]
    pub unsafe fn check_terminate_execution(&self) -> bool { self.check_interrupt(Self::TERMINATE_EXECUTION) }

    #[inline]
    pub unsafe fn clear_gc(&self) { self.clear_interrupt(Self::GC_REQUEST); }

    #[inline]
    pub unsafe fn clear_install_code(&self) { self.clear_interrupt(Self::INSTALL_CODE); }

    #[inline]
    pub unsafe fn clear_install_maglev_code(&self) { self.clear_interrupt(Self::INSTALL_MAGLEV_CODE); }

    #[inline]
    pub unsafe fn clear_start_incremental_marking(&self) { self.clear_interrupt(Self::START_INCREMENTAL_MARKING); }

    #[inline]
    pub unsafe fn clear_terminate_execution(&self) { self.clear_interrupt(Self::TERMINATE_EXECUTION); }

    #[inline]
    pub unsafe fn request_api_interrupt(&self) { self.request_interrupt(Self::API_INTERRUPT); }

    #[inline]
    pub unsafe fn request_gc(&self) { self.request_interrupt(Self::GC_REQUEST); }

    #[inline]
    pub unsafe fn request_global_safepoint(&self) { self.request_interrupt(Self::GLOBAL_SAFEPOINT); }

    #[inline]
    pub unsafe fn request_grow_shared_memory(&self) { self.request_interrupt(Self::GROW_SHARED_MEMORY); }

    #[inline]
    pub unsafe fn request_install_baseline_code(&self) { self.request_interrupt(Self::INSTALL_BASELINE_CODE); }

    #[inline]
    pub unsafe fn request_install_code(&self) { self.request_interrupt(Self::INSTALL_CODE); }

    #[inline]
    pub unsafe fn request_install_maglev_code(&self) { self.request_interrupt(Self::INSTALL_MAGLEV_CODE); }

    #[inline]
    pub unsafe fn request_log_wasm_code(&self) { self.request_interrupt(Self::LOG_WASM_CODE); }

    #[inline]
    pub unsafe fn request_start_incremental_marking(&self) { self.request_interrupt(Self::START_INCREMENTAL_MARKING); }

    #[inline]
    pub unsafe fn request_terminate_execution(&self) { self.request_interrupt(Self::TERMINATE_EXECUTION); }

    #[inline]
    pub unsafe fn request_wasm_code_gc(&self) { self.request_interrupt(Self::WASM_CODE_GC); }

    #[inline]
    pub unsafe fn interrupt_level_mask(level_: InterruptLevel) -> InterruptFlag {
        (if InterruptLevel::NoGC as i32 <= level_ as i32 { Self::TERMINATE_EXECUTION } else { 0 })
            | if InterruptLevel::NoHeapWrites as i32 <= level_ as i32 { Self::GC_REQUEST } else { 0 }
            | if InterruptLevel::AnyEffect as i32 <= level_ as i32 { Self::INSTALL_CODE } else { 0 }
            | if InterruptLevel::AnyEffect as i32 <= level_ as i32 { Self::INSTALL_BASELINE_CODE } else { 0 }
            | if InterruptLevel::NoHeapWrites as i32 <= level_ as i32 { Self::API_INTERRUPT } else { 0 }
            | if InterruptLevel::NoGC as i32 <= level_ as i32 { Self::GROW_SHARED_MEMORY } else { 0 }
            | if InterruptLevel::AnyEffect as i32 <= level_ as i32 { Self::LOG_WASM_CODE } else { 0 }
            | if InterruptLevel::NoHeapWrites as i32 <= level_ as i32 { Self::WASM_CODE_GC } else { 0 }
            | if InterruptLevel::AnyEffect as i32 <= level_ as i32 { Self::INSTALL_MAGLEV_CODE } else { 0 }
            | if InterruptLevel::NoHeapWrites as i32 <= level_ as i32 { Self::GLOBAL_SAFEPOINT } else { 0 }
            | if InterruptLevel::NoHeapWrites as i32 <= level_ as i32 { Self::START_INCREMENTAL_MARKING } else { 0 }
    }

    #[inline]
    pub unsafe fn climit(&self) -> usize { self.thread_local.jslimit() }

    /// This provides an asynchronous read of the stack limits for the current
    /// thread.  There are no locks protecting this, but it is assumed that you
    /// have the global V8 lock if you are using multiple V8 threads.
    #[inline]
    pub unsafe fn real_climit(&self) -> usize { self.thread_local.real_jslimit }

    #[inline]
    pub unsafe fn real_jslimit(&self) -> usize { self.thread_local.real_jslimit }

    #[inline]
    pub unsafe fn address_of_jslimit(&self) -> usize { self.thread_local.jslimit.p().raw() as usize }

    #[inline]
    pub unsafe fn address_of_real_jslimit(&self) -> usize { self.thread_local.real_jslimit.p().raw() as usize }

    #[inline]
    pub unsafe fn address_of_interrupt_request(&self, level_: InterruptLevel) -> usize {
        self.thread_local.interrupt_requested.p().cast::<i8>().offset(level_ as isize).raw() as usize
    }

    #[inline]
    pub unsafe fn jslimit_offset() -> i32 {
        (offset_of!(Self, thread_local) + offset_of!(StackGuardThreadLocal, jslimit)) as i32
    }

    #[inline]
    pub unsafe fn real_jslimit_offset() -> i32 {
        (offset_of!(Self, thread_local) + offset_of!(StackGuardThreadLocal, real_jslimit)) as i32
    }

    #[inline]
    pub unsafe fn no_heap_write_interrupt_request_offset() -> i32 {
        (offset_of!(Self, thread_local)
            + offset_of!(StackGuardThreadLocal, interrupt_requested)
            + InterruptLevel::NoHeapWrites as usize) as i32
    }

    pub const SIZE_IN_BYTES: i32 = 8 * SYSTEM_POINTER_SIZE;

    #[inline]
    pub unsafe fn iterate(v: Ptr<RootVisitor>, thread_storage: Ptr<i8>) -> Ptr<i8> {
        thread_storage.offset(Self::archive_space_per_thread() as isize)
    }

    /// You should hold the ExecutionAccess lock when calling this method.
    #[inline]
    pub unsafe fn has_pending_interrupts(&self, lock: Ptr<ExecutionAccess>) -> bool {
        self.thread_local.interrupt_flags != 0
    }

    pub const INTERRUPT_LIMIT: usize = 0xfffffffffffffffe;

    pub const ILLEGAL_LIMIT: usize = 0xfffffffffffffff8;
}

const _: () = assert!(StackGuard::SIZE_IN_BYTES as usize == size_of::<StackGuard>());

impl StackGuard {
    /// You should hold the ExecutionAccess lock when calling this method.
    #[inline]
    pub unsafe fn update_interrupt_requests_and_stack_limits(&self, lock: Ptr<ExecutionAccess>) {
        rt::dcheck!(!self.isolate.is_null());
        if self.has_pending_interrupts(lock) {
            self.thread_local.set_jslimit(Self::INTERRUPT_LIMIT);
        } else {
            self.thread_local.set_jslimit(self.thread_local.real_jslimit);
        }
        let range = array::<InterruptLevel, 3> {
            __elems: [InterruptLevel::NoGC, InterruptLevel::NoHeapWrites, InterruptLevel::AnyEffect],
        };
        for level_ in rt::values(range.begin_mut().__i, range.end_mut().__i) {
            self.thread_local.set_interrupt_requested(
                level_,
                (Self::interrupt_level_mask(level_) & self.thread_local.interrupt_flags) != 0,
            );
        }
    }

    /// Pass the address beyond which the stack should not grow. The stack
    /// is assumed to grow downwards.
    /// When executing on the simulator, we set the stack limits to the limits of
    /// the simulator's stack instead of using {limit}.
    pub unsafe fn set_stack_limit(&self, limit: usize) {
        rt::scoped!(ExecutionAccess, access = ExecutionAccess::new(self.isolate));
        self.set_stack_limit_internal(access.p(), limit, SimulatorStack::js_limit_from_c_limit(self.isolate, limit));
    }

    pub unsafe fn set_stack_limit_internal(&self, lock: Ptr<ExecutionAccess>, limit: usize, jslimit: usize) {
        // If the current limits are special (e.g. due to a pending interrupt) then
        // leave them alone.
        if self.thread_local.jslimit() == self.thread_local.real_jslimit {
            self.thread_local.set_jslimit(jslimit);
        }
        self.m().thread_local.real_jslimit = jslimit;
    }

    /// Try to compare and swap the given jslimit without the ExecutionAccess lock.
    /// Expects potential concurrent writes of the interrupt limit, and of the
    /// interrupt limit only.
    pub unsafe fn set_stack_limit_for_stack_switching(&self, limit: usize) {
        // Try to compare and swap the new jslimit without the ExecutionAccess lock.
        relaxed_compare_and_swap_isize(
            self.thread_local.jslimit.p().raw(),
            self.thread_local.real_jslimit as isize,
            limit as isize,
        );
        // DCHECK_IMPLIES(old_jslimit != thread_local.real_jslimit, old_jslimit == INTERRUPT_LIMIT);
        // Either way, set the real limit. This does not require synchronization.
        self.m().thread_local.real_jslimit = limit;
    }

    pub unsafe fn push_interrupts_scope(&self, scope: Ptr<InterruptsScope>) {
        rt::scoped!(ExecutionAccess, access = ExecutionAccess::new(self.isolate));
        rt::dcheck!(!matches!(scope.mode, InterruptsScopeMode::Noop));
        if matches!(scope.mode, InterruptsScopeMode::PostponeInterrupts) {
            // Intercept already requested interrupts.
            let intercepted = self.thread_local.interrupt_flags & scope.intercept_mask;
            scope.m().intercepted_flags = intercepted;
            self.m().thread_local.interrupt_flags &= !intercepted;
        } else {
            rt::dcheck!(matches!(scope.mode, InterruptsScopeMode::RunInterrupts));
            // Restore postponed interrupts.
            let mut restored_flags: u32 = 0;
            let mut current = self.thread_local.interrupt_scopes;
            while !current.is_null() {
                restored_flags |= current.intercepted_flags & scope.intercept_mask;
                current.m().intercepted_flags &= !scope.intercept_mask;
                current = current.prev;
            }
            self.m().thread_local.interrupt_flags |= restored_flags;
        }
        self.update_interrupt_requests_and_stack_limits(access.p());
        // Add scope to the chain.
        scope.m().prev = self.thread_local.interrupt_scopes;
        self.m().thread_local.interrupt_scopes = scope;
    }

    pub unsafe fn pop_interrupts_scope(&self) {
        rt::scoped!(ExecutionAccess, access = ExecutionAccess::new(self.isolate));
        let top = self.thread_local.interrupt_scopes;
        rt::dcheck!(!matches!(top.mode, InterruptsScopeMode::Noop));
        if matches!(top.mode, InterruptsScopeMode::PostponeInterrupts) {
            // Make intercepted interrupts active.
            rt::dcheck!((self.thread_local.interrupt_flags & top.intercept_mask) == 0);
            self.m().thread_local.interrupt_flags |= top.intercepted_flags;
        } else {
            rt::dcheck!(matches!(top.mode, InterruptsScopeMode::RunInterrupts));
            // Postpone existing interupts if needed.
            if !top.prev.is_null() {
                let mut interrupt: u32 = 1;
                while interrupt < Self::ALL_INTERRUPTS {
                    let flag = interrupt;
                    if (self.thread_local.interrupt_flags & flag) != 0 && top.prev.intercept(flag) {
                        self.m().thread_local.interrupt_flags &= !flag;
                    }
                    interrupt = interrupt << 1;
                }
            }
        }
        self.update_interrupt_requests_and_stack_limits(access.p());
        // Remove scope from chain.
        self.m().thread_local.interrupt_scopes = top.prev;
    }

    pub unsafe fn check_interrupt(&self, flag: InterruptFlag) -> bool {
        let _access = rt::scoped(ExecutionAccess::new(self.isolate));
        (self.thread_local.interrupt_flags & flag) != 0
    }

    pub unsafe fn request_interrupt(&self, flag: InterruptFlag) {
        rt::scoped!(ExecutionAccess, access = ExecutionAccess::new(self.isolate));
        // Check the chain of InterruptsScope for interception.
        if !self.thread_local.interrupt_scopes.is_null() && self.thread_local.interrupt_scopes.intercept(flag) {
            return;
        }
        // Not intercepted.  Set as active interrupt flag.
        self.m().thread_local.interrupt_flags |= flag;
        self.update_interrupt_requests_and_stack_limits(access.p());
        // If this isolate is waiting in a futex, notify it to wake up.
        self.isolate.futex_wait_list_node().notify_wake();
    }

    pub unsafe fn clear_interrupt(&self, flag: InterruptFlag) {
        rt::scoped!(ExecutionAccess, access = ExecutionAccess::new(self.isolate));
        // Clear the interrupt flag from the chain of InterruptsScope.
        let mut current = self.thread_local.interrupt_scopes;
        while !current.is_null() {
            current.m().intercepted_flags &= !flag;
            current = current.prev;
        }
        // Clear the interrupt flag from the active interrupt flags.
        self.m().thread_local.interrupt_flags &= !flag;
        self.update_interrupt_requests_and_stack_limits(access.p());
    }

    /// Special case of {handle_interrupts}: checks for termination requests only.
    /// This is guaranteed to never cause GC, so can be used to interrupt
    /// long-running computations that are not GC-safe.
    pub unsafe fn has_termination_request(&self) -> bool {
        if !self.thread_local.has_interrupt_requested(InterruptLevel::NoGC) {
            return false;
        }
        rt::scoped!(ExecutionAccess, access = ExecutionAccess::new(self.isolate));
        if (self.thread_local.interrupt_flags & Self::TERMINATE_EXECUTION) != 0 {
            self.m().thread_local.interrupt_flags &= !Self::TERMINATE_EXECUTION;
            self.update_interrupt_requests_and_stack_limits(access.p());
            return true;
        }
        false
    }

    pub unsafe fn fetch_and_clear_interrupts(&self, level_: InterruptLevel) -> i32 {
        rt::scoped!(ExecutionAccess, access = ExecutionAccess::new(self.isolate));
        let mut mask = Self::interrupt_level_mask(level_);
        if (self.thread_local.interrupt_flags & Self::TERMINATE_EXECUTION) != 0 {
            // The TERMINATE_EXECUTION interrupt is special, since it terminates
            // execution but should leave V8 in a resumable state. If it exists, we only
            // fetch and clear that bit. On resume, V8 can continue processing other
            // interrupts.
            mask = Self::TERMINATE_EXECUTION;
        }
        let result = (self.thread_local.interrupt_flags & mask) as i32;
        self.m().thread_local.interrupt_flags &= !mask;
        self.update_interrupt_requests_and_stack_limits(access.p());
        result
    }

    /// Threading support.
    pub unsafe fn archive_stack_guard(&self, to: Ptr<i8>) -> Ptr<i8> {
        let _access = rt::scoped(ExecutionAccess::new(self.isolate));
        mem_copy(to.cast(), self.thread_local.p().cast(), size_of::<StackGuardThreadLocal>());
        self.m().thread_local = StackGuardThreadLocal::new();
        to.add(size_of::<StackGuardThreadLocal>())
    }

    pub unsafe fn restore_stack_guard(&self, from: Ptr<i8>) -> Ptr<i8> {
        let _access = rt::scoped(ExecutionAccess::new(self.isolate));
        mem_copy(self.thread_local.p().cast(), from.cast(), size_of::<StackGuardThreadLocal>());
        from.add(size_of::<StackGuardThreadLocal>())
    }

    pub unsafe fn free_thread_resources(&self) {
        let per_thread = self.isolate.find_or_allocate_per_thread_data_for_this_thread();
        per_thread.set_stack_limit(self.real_climit());
    }
}

impl StackGuardThreadLocal {
    pub unsafe fn initialize(&self, isolate: Ptr<Isolate>, lock: Ptr<ExecutionAccess>) {
        let limit_size = V8_FLAGS.stack_size.to_value().wrapping_mul(KB) as usize;
        // DCHECK_GT(base::Stack::get_stack_start(), kLimitSize);
        let limit = Stack::get_stack_start().to_usize().wrapping_sub(limit_size);
        self.m().real_jslimit = SimulatorStack::js_limit_from_c_limit(isolate, limit);
        self.set_jslimit(SimulatorStack::js_limit_from_c_limit(isolate, limit));
        self.m().interrupt_scopes = Ptr::null();
        self.m().interrupt_flags = 0;
    }
}

impl StackGuard {
    /// Sets up the default stack guard for this thread.
    pub unsafe fn init_thread(&self, lock: Ptr<ExecutionAccess>) {
        self.thread_local.initialize(self.isolate, lock);
        let per_thread = self.isolate.find_or_allocate_per_thread_data_for_this_thread();
        let stored_limit = per_thread.stack_limit();
        // You should hold the ExecutionAccess lock when you call this.
        if stored_limit != 0 {
            self.set_stack_limit(stored_limit);
        }
    }
}

// --- C a l l s   t o   n a t i v e s ---

pub unsafe fn test_and_clear(bitfield: Ptr<i32>, mask: i32) -> bool {
    let result = (*bitfield & mask) != 0;
    *bitfield.m() &= !mask;
    result
}

impl StackGuard {
    /// If the stack guard is triggered, but it is not an actual
    /// stack overflow, then handle the interruption accordingly.
    /// Only interrupts that match the given `InterruptLevel` will be handled,
    /// leaving other interrupts pending as if this method had not been called.
    pub unsafe fn handle_interrupts(&self, level_: InterruptLevel) -> TaggedObject {
        if FlagValues::VERIFY_PREDICTABLE.to_value() {
            // Advance synthetic time by making a time request.
            self.isolate.heap_mut().monotonically_increasing_time_in_ms();
        }
        // Fetch and clear interrupt bits in one go. See comments inside the method
        // for special handling of TERMINATE_EXECUTION.
        let mut interrupt_flags = self.fetch_and_clear_interrupts(level_);
        // All interrupts should be fully processed when returning from this method.
        // Temporary backmergeable fix until debugger/inspector reentrancy through
        // restricted interrupts is addressed properly (at which point full
        // DisallowJSObjectModification can be enforced here).
        rt::scoped!(
            OptionalDisallowSideEffectsInInterruptHandler,
            no_side_effects = OptionalDisallowSideEffectsInInterruptHandler::new()
        );
        if !matches!(level_, InterruptLevel::AnyEffect) {
            no_side_effects.emplace_with_arg_2::<Ptr<Ptr<Isolate>>, Ptr<Isolate>>(self.isolate.p());
        }
        if test_and_clear(interrupt_flags.p(), Self::TERMINATE_EXECUTION as i32) {
            return self.isolate.terminate_execution();
        }
        if test_and_clear(interrupt_flags.p(), Self::GC_REQUEST as i32) {
            self.isolate.heap_mut().handle_gc_request();
        }
        if test_and_clear(interrupt_flags.p(), Self::START_INCREMENTAL_MARKING as i32) {
            self.isolate.heap_mut().start_incremental_marking_on_interrupt();
        }
        if test_and_clear(interrupt_flags.p(), Self::GLOBAL_SAFEPOINT as i32) {
            self.isolate.main_thread_local_heap().safepoint();
        }
        if test_and_clear(interrupt_flags.p(), Self::GROW_SHARED_MEMORY as i32) {
            BackingStore::update_shared_wasm_memory_objects(self.isolate);
        }
        if test_and_clear(interrupt_flags.p(), Self::LOG_WASM_CODE as i32) {
            get_wasm_engine().log_outstanding_codes_for_isolate(self.isolate);
        }
        if test_and_clear(interrupt_flags.p(), Self::WASM_CODE_GC as i32) {
            get_wasm_engine().report_live_code_from_stack_for_gc(self.isolate);
        }
        if test_and_clear(interrupt_flags.p(), Self::INSTALL_CODE as i32) {
            rt::dcheck!(self.isolate.concurrent_recompilation_enabled());
            self.isolate.optimizing_compile_dispatcher().install_optimized_functions();
        }
        if test_and_clear(interrupt_flags.p(), Self::INSTALL_BASELINE_CODE as i32) {
            self.isolate.baseline_batch_compiler().install_batch();
        }
        if test_and_clear(interrupt_flags.p(), Self::INSTALL_MAGLEV_CODE as i32) {
            self.isolate.maglev_concurrent_dispatcher().finalize_finished_jobs();
        }
        if test_and_clear(interrupt_flags.p(), Self::API_INTERRUPT as i32) {
            // Callbacks must be invoked outside of ExecutionAccess lock.
            self.isolate.invoke_api_interrupt_callbacks();
            if self.isolate.debug().is_restart_frame_scheduled() {
                return self.isolate.terminate_execution();
            }
        }
        self.isolate.counters().stack_interrupts().increment(1);
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(self.isolate).undefined_value().base.base.base)
    }
}
