// Copyright 2013 the V8 project authors. All rights reserved.
// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/assert-scope.cc, src/common/assert-scope.h

use std::marker::PhantomData;
use crate::include::v8_internal::Internals;
use crate::include::v8_maybe::New;
use crate::lib::optional::optional_3;
use crate::lib::utility::IN_PLACE;
use crate::src::base::enum_set::PerThreadAsserts;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::execution::isolate::Isolate;
use rt::{Place as _, Ptr, Text as _};

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PerThreadAssertType {
    /// Dummy type for indicating a valid PerThreadAsserts data. This is
    /// represented by an always-on bit, and is cleared when a scope's saved data
    /// is zeroed -- it should never be set or cleared on the actual per-thread
    /// data by a scope.
    ASSERT_TYPE_IS_VALID_MARKER,
    SAFEPOINTS_ASSERT,
    HEAP_ALLOCATION_ASSERT,
    HANDLE_ALLOCATION_ASSERT,
    HANDLE_DEREFERENCE_ASSERT,
    HANDLE_USAGE_ON_ALL_THREADS_ASSERT,
    CODE_DEPENDENCY_CHANGE_ASSERT,
    CODE_ALLOCATION_ASSERT,
    /// Dummy type for disabling GC mole.
    GC_MOLE,
    POSITION_INFO_SLOW_ASSERT,
}

/// Empty assert scope, used for debug-only scopes in release mode so that
/// the release-enabled PerThreadAssertScope is always an alias for, or a
/// subclass of PerThreadAssertScopeDebugOnly, and can be used in place of it.
/// This class is also templated so that it still has distinct instances for each
/// debug scope -- this is necessary for GCMole to be able to recognise
/// DisableGCMole scopes as distinct from other assert scopes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerThreadAssertScopeEmpty_2<const ALLOW: bool, const TYPES0: u32> {
    pub _empty: u8,
}

pub type DisallowCodeAllocation =
    PerThreadAssertScopeEmpty_2<false, { PerThreadAssertType::CODE_ALLOCATION_ASSERT as u32 }>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerThreadAssertScopeEmptyCODEDEPENDENCYCHANGEASSERT<const ALLOW: bool> {
    pub _empty: u8,
}

pub type DisallowHeapAccess = PerThreadAssertScopeEmptyCODEDEPENDENCYCHANGEASSERT<false>;

pub type DisallowCodeDependencyChange =
    PerThreadAssertScopeEmpty_2<false, { PerThreadAssertType::CODE_DEPENDENCY_CHANGE_ASSERT as u32 }>;

pub type DisableGCMole = PerThreadAssertScopeEmpty_2<false, { PerThreadAssertType::GC_MOLE as u32 }>;

pub type DisallowHandleAllocation =
    PerThreadAssertScopeEmpty_2<false, { PerThreadAssertType::HANDLE_ALLOCATION_ASSERT as u32 }>;

pub type DisallowHandleDereference =
    PerThreadAssertScopeEmpty_2<false, { PerThreadAssertType::HANDLE_DEREFERENCE_ASSERT as u32 }>;

pub type DisallowHeapAllocation =
    PerThreadAssertScopeEmpty_2<false, { PerThreadAssertType::HEAP_ALLOCATION_ASSERT as u32 }>;

pub type DisallowPositionInfoSlow =
    PerThreadAssertScopeEmpty_2<false, { PerThreadAssertType::POSITION_INFO_SLOW_ASSERT as u32 }>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerThreadAssertScopeEmpty<const ALLOW: bool> {
    pub _empty: u8,
}

pub type DisallowGarbageCollection = PerThreadAssertScopeEmpty<false>;

pub type DisallowSafepoints = PerThreadAssertScopeEmpty_2<false, { PerThreadAssertType::SAFEPOINTS_ASSERT as u32 }>;

pub type AllowCodeAllocation =
    PerThreadAssertScopeEmpty_2<true, { PerThreadAssertType::CODE_ALLOCATION_ASSERT as u32 }>;

pub type AllowHeapAccess = PerThreadAssertScopeEmptyCODEDEPENDENCYCHANGEASSERT<true>;

pub type AllowCodeDependencyChange =
    PerThreadAssertScopeEmpty_2<true, { PerThreadAssertType::CODE_DEPENDENCY_CHANGE_ASSERT as u32 }>;

pub type AllowHandleAllocation =
    PerThreadAssertScopeEmpty_2<true, { PerThreadAssertType::HANDLE_ALLOCATION_ASSERT as u32 }>;

pub type AllowHandleDereference =
    PerThreadAssertScopeEmpty_2<true, { PerThreadAssertType::HANDLE_DEREFERENCE_ASSERT as u32 }>;

pub type AllowHandleUsageOnAllThreads =
    PerThreadAssertScopeEmpty_2<true, { PerThreadAssertType::HANDLE_USAGE_ON_ALL_THREADS_ASSERT as u32 }>;

pub type AllowHeapAllocation =
    PerThreadAssertScopeEmpty_2<true, { PerThreadAssertType::HEAP_ALLOCATION_ASSERT as u32 }>;

pub type AllowPositionInfoSlow =
    PerThreadAssertScopeEmpty_2<true, { PerThreadAssertType::POSITION_INFO_SLOW_ASSERT as u32 }>;

pub type AllowGarbageCollection = PerThreadAssertScopeEmpty<true>;

pub type AllowSafepoints = PerThreadAssertScopeEmpty_2<true, { PerThreadAssertType::SAFEPOINTS_ASSERT as u32 }>;

impl<const ALLOW: bool, const TYPES0: u32> PerThreadAssertScopeEmpty_2<ALLOW, TYPES0> {
    /// Define a constructor to avoid unused variable warnings.
    /// NOLINTNEXTLINE
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl<const ALLOW: bool> PerThreadAssertScopeEmptyCODEDEPENDENCYCHANGEASSERT<ALLOW> {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl<const ALLOW: bool> PerThreadAssertScopeEmpty<ALLOW> {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl<const ALLOW: bool, const TYPES0: u32> New for PerThreadAssertScopeEmpty_2<ALLOW, TYPES0> {
    #[inline(always)]
    unsafe fn new() -> Self { PerThreadAssertScopeEmpty_2::<ALLOW, TYPES0>::new() }
}

impl<const ALLOW: bool> New for PerThreadAssertScopeEmptyCODEDEPENDENCYCHANGEASSERT<ALLOW> {
    #[inline(always)]
    unsafe fn new() -> Self { PerThreadAssertScopeEmptyCODEDEPENDENCYCHANGEASSERT::<ALLOW>::new() }
}

impl<const ALLOW: bool> New for PerThreadAssertScopeEmpty<ALLOW> {
    #[inline(always)]
    unsafe fn new() -> Self { PerThreadAssertScopeEmpty::<ALLOW>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerThreadAssertScope_2<const ALLOW: bool, const TYPES0: u32> {
    pub old_data: PerThreadAsserts,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerThreadAssertScopeCODEDEPENDENCYCHANGEASSERT<const ALLOW: bool> {
    pub old_data: PerThreadAsserts,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerThreadAssertScope<const ALLOW: bool> {
    pub old_data: PerThreadAsserts,
}

pub type DisallowGarbageCollectionInRelease = PerThreadAssertScope<false>;

pub type AllowHeapAllocationInRelease =
    PerThreadAssertScope_2<true, { PerThreadAssertType::HEAP_ALLOCATION_ASSERT as u32 }>;

pub type AllowGarbageCollectionInRelease = PerThreadAssertScope<true>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowCompilation {
    pub isolate: Ptr<Isolate>,
    pub old_data: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowDeoptimization {
    pub isolate: Ptr<Isolate>,
    pub old_data: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowExceptions {
    pub isolate: Ptr<Isolate>,
    pub old_data: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowJSObjectModification {
    pub isolate: Ptr<Isolate>,
    pub old_data: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowJavascriptExecution {
    pub isolate: Ptr<Isolate>,
    pub old_data: bool,
}

impl rt::Destroy for AllowDeoptimization {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllowDeoptimization) { AllowDeoptimization::destroy(&*this) }
}

impl rt::Destroy for AllowJavascriptExecution {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllowJavascriptExecution) { AllowJavascriptExecution::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowSideEffectsInInterruptHandler {
    pub isolate: Ptr<Isolate>,
    pub old_data: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoDumpOnJavascriptExecution {
    pub isolate: Ptr<Isolate>,
    pub old_data: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoThrowOnJavascriptExecution {
    pub isolate: Ptr<Isolate>,
    pub old_data: bool,
}

impl rt::Destroy for AllowSideEffectsInInterruptHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllowSideEffectsInInterruptHandler) {
        AllowSideEffectsInInterruptHandler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowCompilation {
    pub isolate: Ptr<Isolate>,
    pub old_data: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowDeoptimization {
    pub isolate: Ptr<Isolate>,
    pub old_data: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowExceptions {
    pub isolate: Ptr<Isolate>,
    pub old_data: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowJSObjectModification {
    pub isolate: Ptr<Isolate>,
    pub old_data: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowJavascriptExecution {
    pub isolate: Ptr<Isolate>,
    pub old_data: bool,
}

impl rt::Destroy for DisallowCompilation {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisallowCompilation) { DisallowCompilation::destroy(&*this) }
}

impl rt::Destroy for DisallowDeoptimization {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisallowDeoptimization) { DisallowDeoptimization::destroy(&*this) }
}

impl rt::Destroy for DisallowJSObjectModification {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisallowJSObjectModification) { DisallowJSObjectModification::destroy(&*this) }
}

impl rt::Destroy for DisallowJavascriptExecution {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisallowJavascriptExecution) { DisallowJavascriptExecution::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowSideEffectsInInterruptHandler {
    pub isolate: Ptr<Isolate>,
    pub old_data: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DumpOnJavascriptExecution {
    pub isolate: Ptr<Isolate>,
    pub old_data: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowOnJavascriptExecution {
    pub isolate: Ptr<Isolate>,
    pub old_data: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowExceptionsDebugOnly {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowJavascriptExecutionDebugOnly {
    pub _empty: u8,
}

impl DisallowExceptionsDebugOnly {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self { Self { _empty: 0 } }
}

impl DisallowJavascriptExecutionDebugOnly {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self { Self { _empty: 0 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowHeapAccessIf {
    pub maybe_disallow: optional_3<DisallowHeapAccess>,
}

impl DisallowHeapAccessIf {
    #[inline]
    pub unsafe fn new(condition: bool) -> Self {
        let this = Self { maybe_disallow: optional_3::new() };
        if condition {
            this.maybe_disallow.emplace_2();
        }
        this
    }
}

/// Like MutexGuard but also asserts that no garbage collection happens while
/// we're holding the mutex.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoGarbageCollectionMutexGuard {
    pub guard: MutexGuard,
    pub mutex: Ptr<Mutex>,
    pub no_gc: optional_3<DisallowGarbageCollection>,
}

impl NoGarbageCollectionMutexGuard {
    #[inline]
    pub unsafe fn destroy(&self) { self.guard.destroy(); }

    #[inline]
    pub unsafe fn new(mutex: Ptr<Mutex>) -> Self {
        Self {
            guard: MutexGuard::new(mutex),
            mutex,
            no_gc: optional_3::<DisallowGarbageCollection>::with_in_place_t(IN_PLACE),
        }
    }

    #[inline]
    pub unsafe fn unlock(&self) {
        Mutex::unlock(self.mutex.raw());
        self.no_gc.base.reset();
    }

    #[inline]
    pub unsafe fn lock(&self) {
        Mutex::lock(self.mutex.raw());
        self.no_gc.emplace_2();
    }
}

impl rt::Destroy for NoGarbageCollectionMutexGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut NoGarbageCollectionMutexGuard) { NoGarbageCollectionMutexGuard::destroy(&*this) }
}

/// All asserts are allowed by default except for one, and the cleared bit is not
/// set.
pub const INITIAL_VALUE: PerThreadAsserts = PerThreadAsserts { bits: 0xffffffdf, _of: PhantomData };

/// The cleared value is the only one where ASSERT_TYPE_IS_VALID_MARKER is not
/// set.
pub const CLEARED_VALUE: PerThreadAsserts = PerThreadAsserts { bits: 0, _of: PhantomData };

/// Thread-local storage for assert data. It has only what differs from
/// kInitialValue, since a thread local of Rattle begins as zeros.
rt::thread_local! { pub static CURRENT_PER_THREAD_ASSERT_DIFFERENCE: u32; }

pub unsafe fn current_per_thread_asserts() -> PerThreadAsserts {
    PerThreadAsserts::from_integral(*CURRENT_PER_THREAD_ASSERT_DIFFERENCE.p() ^ INITIAL_VALUE.to_integral())
}

pub unsafe fn set_current_per_thread_asserts(asserts: PerThreadAsserts) {
    *CURRENT_PER_THREAD_ASSERT_DIFFERENCE.p().m() = asserts.to_integral() ^ INITIAL_VALUE.to_integral();
}

impl<const TYPES0: u32> PerThreadAssertScope_2<false, TYPES0> {
    pub unsafe fn construct<const N: u32>(&self) {
        _ = PerThreadAssertScopeEmpty_2::<false, TYPES0>::new();
        self.m().old_data = current_per_thread_asserts();
        // DCHECK(old_data.contains(ASSERT_TYPE_IS_VALID_MARKER));
        set_current_per_thread_asserts(self.old_data.sub(PerThreadAsserts { bits: N, _of: PhantomData }));
    }
}

impl PerThreadAssertScopeCODEDEPENDENCYCHANGEASSERT<false> {
    pub unsafe fn construct(&self) {
        _ = DisallowHeapAccess::new();
        self.m().old_data = current_per_thread_asserts();
        // DCHECK(old_data.contains(ASSERT_TYPE_IS_VALID_MARKER));
        set_current_per_thread_asserts(self.old_data.sub(PerThreadAsserts { bits: 92, _of: PhantomData }));
    }
}

impl DisallowGarbageCollectionInRelease {
    pub unsafe fn construct(&self) {
        _ = DisallowGarbageCollection::new();
        self.m().old_data = current_per_thread_asserts();
        // DCHECK(old_data.contains(ASSERT_TYPE_IS_VALID_MARKER));
        set_current_per_thread_asserts(self.old_data.sub(PerThreadAsserts { bits: 6, _of: PhantomData }));
    }
}

impl<const TYPES0: u32> PerThreadAssertScope_2<true, TYPES0> {
    pub unsafe fn construct<const N: u32>(&self) {
        _ = PerThreadAssertScopeEmpty_2::<true, TYPES0>::new();
        self.m().old_data = current_per_thread_asserts();
        // DCHECK(old_data.contains(ASSERT_TYPE_IS_VALID_MARKER));
        set_current_per_thread_asserts(self.old_data.bitor(PerThreadAsserts { bits: N, _of: PhantomData }));
    }
}

impl PerThreadAssertScopeCODEDEPENDENCYCHANGEASSERT<true> {
    pub unsafe fn construct(&self) {
        _ = AllowHeapAccess::new();
        self.m().old_data = current_per_thread_asserts();
        // DCHECK(old_data.contains(ASSERT_TYPE_IS_VALID_MARKER));
        set_current_per_thread_asserts(self.old_data.bitor(PerThreadAsserts { bits: 92, _of: PhantomData }));
    }
}

impl AllowGarbageCollectionInRelease {
    pub unsafe fn construct(&self) {
        _ = AllowGarbageCollection::new();
        self.m().old_data = current_per_thread_asserts();
        // DCHECK(old_data.contains(ASSERT_TYPE_IS_VALID_MARKER));
        set_current_per_thread_asserts(self.old_data.bitor(PerThreadAsserts { bits: 6, _of: PhantomData }));
    }
}

impl<const ALLOW: bool, const TYPES0: u32> PerThreadAssertScope_2<ALLOW, TYPES0> {
    pub unsafe fn destroy(&self) { self.release(); }

    pub unsafe fn release(&self) {
        if self.old_data.eq(CLEARED_VALUE) {
            return;
        }
        set_current_per_thread_asserts(self.old_data);
        self.m().old_data = CLEARED_VALUE;
    }

    pub unsafe fn is_allowed<const N: u32, const M: u32>() -> bool {
        // For what is allowed at first this asks whether the difference has none.
        let bits: u32 = N;
        let different: u32 = M;
        (*CURRENT_PER_THREAD_ASSERT_DIFFERENCE.p() & bits) == different
    }
}

impl<const ALLOW: bool> PerThreadAssertScopeCODEDEPENDENCYCHANGEASSERT<ALLOW> {
    pub unsafe fn destroy(&self) { self.release(); }

    pub unsafe fn release(&self) {
        if self.old_data.eq(CLEARED_VALUE) {
            return;
        }
        set_current_per_thread_asserts(self.old_data);
        self.m().old_data = CLEARED_VALUE;
    }

    pub unsafe fn is_allowed() -> bool {
        // For what is allowed at first this asks whether the difference has none.
        let bits: u32 = 92;
        let different: u32 = 0;
        (*CURRENT_PER_THREAD_ASSERT_DIFFERENCE.p() & bits) == different
    }
}

impl<const ALLOW: bool> PerThreadAssertScope<ALLOW> {
    pub unsafe fn destroy(&self) { self.release(); }

    pub unsafe fn release(&self) {
        if self.old_data.eq(CLEARED_VALUE) {
            return;
        }
        set_current_per_thread_asserts(self.old_data);
        self.m().old_data = CLEARED_VALUE;
    }

    pub unsafe fn is_allowed() -> bool {
        // For what is allowed at first this asks whether the difference has none.
        let bits: u32 = 6;
        let different: u32 = 0;
        (*CURRENT_PER_THREAD_ASSERT_DIFFERENCE.p() & bits) == different
    }
}

impl AllowCompilation {
    pub unsafe fn construct(&self) { self.construct_with_isolate(Isolate::Current()); }

    pub unsafe fn construct_with_isolate(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().old_data = isolate.compilation_assert();
        rt::dcheck!(!isolate.is_null());
        self.isolate.set_compilation_assert(true);
    }

    pub unsafe fn close(isolate: Ptr<Isolate>, was_execution_allowed: bool) {
        rt::dcheck!(!isolate.is_null());
        isolate.set_compilation_assert(was_execution_allowed);
    }

    pub unsafe fn is_allowed(isolate: Ptr<Isolate>) -> bool { isolate.compilation_assert() }

    pub unsafe fn open(isolate: Ptr<Isolate>, was_execution_allowed: Ptr<bool>) {
        rt::dcheck!(!isolate.is_null());
        rt::dcheck!(!was_execution_allowed.is_null());
        *was_execution_allowed.m() = isolate.compilation_assert();
        isolate.set_compilation_assert(true);
    }

    pub unsafe fn destroy(&self) { self.isolate.set_compilation_assert(self.old_data); }
}

impl AllowDeoptimization {
    pub unsafe fn construct(&self) { self.construct_with_isolate(Isolate::Current()); }

    pub unsafe fn construct_with_isolate(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().old_data = isolate.deoptimization_assert();
        rt::dcheck!(!isolate.is_null());
        self.isolate.set_deoptimization_assert(true);
    }

    pub unsafe fn close(isolate: Ptr<Isolate>, was_execution_allowed: bool) {
        rt::dcheck!(!isolate.is_null());
        isolate.set_deoptimization_assert(was_execution_allowed);
    }

    pub unsafe fn is_allowed(isolate: Ptr<Isolate>) -> bool { isolate.deoptimization_assert() }

    pub unsafe fn open(isolate: Ptr<Isolate>, was_execution_allowed: Ptr<bool>) {
        rt::dcheck!(!isolate.is_null());
        rt::dcheck!(!was_execution_allowed.is_null());
        *was_execution_allowed.m() = isolate.deoptimization_assert();
        isolate.set_deoptimization_assert(true);
    }

    pub unsafe fn destroy(&self) { self.isolate.set_deoptimization_assert(self.old_data); }
}

impl AllowExceptions {
    pub unsafe fn construct(&self) { self.construct_with_isolate(Isolate::Current()); }

    pub unsafe fn construct_with_isolate(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().old_data = isolate.no_exception_assert();
        rt::dcheck!(!isolate.is_null());
        self.isolate.set_no_exception_assert(true);
    }

    pub unsafe fn close(isolate: Ptr<Isolate>, was_execution_allowed: bool) {
        rt::dcheck!(!isolate.is_null());
        isolate.set_no_exception_assert(was_execution_allowed);
    }

    pub unsafe fn is_allowed(isolate: Ptr<Isolate>) -> bool { isolate.no_exception_assert() }

    pub unsafe fn open(isolate: Ptr<Isolate>, was_execution_allowed: Ptr<bool>) {
        rt::dcheck!(!isolate.is_null());
        rt::dcheck!(!was_execution_allowed.is_null());
        *was_execution_allowed.m() = isolate.no_exception_assert();
        isolate.set_no_exception_assert(true);
    }

    pub unsafe fn destroy(&self) { self.isolate.set_no_exception_assert(self.old_data); }
}

impl AllowJSObjectModification {
    pub unsafe fn construct(&self) { self.construct_with_isolate(Isolate::Current()); }

    pub unsafe fn construct_with_isolate(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().old_data = isolate.js_object_modification_assert();
        rt::dcheck!(!isolate.is_null());
        self.isolate.set_js_object_modification_assert(true);
    }

    pub unsafe fn close(isolate: Ptr<Isolate>, was_execution_allowed: bool) {
        rt::dcheck!(!isolate.is_null());
        isolate.set_js_object_modification_assert(was_execution_allowed);
    }

    pub unsafe fn is_allowed(isolate: Ptr<Isolate>) -> bool { isolate.js_object_modification_assert() }

    pub unsafe fn open(isolate: Ptr<Isolate>, was_execution_allowed: Ptr<bool>) {
        rt::dcheck!(!isolate.is_null());
        rt::dcheck!(!was_execution_allowed.is_null());
        *was_execution_allowed.m() = isolate.js_object_modification_assert();
        isolate.set_js_object_modification_assert(true);
    }

    pub unsafe fn destroy(&self) { self.isolate.set_js_object_modification_assert(self.old_data); }
}

impl AllowJavascriptExecution {
    pub unsafe fn construct(&self) { self.construct_with_isolate(Isolate::Current()); }

    pub unsafe fn construct_with_isolate(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().old_data = isolate.javascript_execution_assert();
        rt::dcheck!(!isolate.is_null());
        self.isolate.set_javascript_execution_assert(true);
    }

    pub unsafe fn close(isolate: Ptr<Isolate>, was_execution_allowed: bool) {
        rt::dcheck!(!isolate.is_null());
        isolate.set_javascript_execution_assert(was_execution_allowed);
    }

    pub unsafe fn is_allowed(isolate: Ptr<Isolate>) -> bool { isolate.javascript_execution_assert() }

    pub unsafe fn open(isolate: Ptr<Isolate>, was_execution_allowed: Ptr<bool>) {
        rt::dcheck!(!isolate.is_null());
        rt::dcheck!(!was_execution_allowed.is_null());
        *was_execution_allowed.m() = isolate.javascript_execution_assert();
        isolate.set_javascript_execution_assert(true);
    }

    pub unsafe fn destroy(&self) { self.isolate.set_javascript_execution_assert(self.old_data); }
}

impl AllowSideEffectsInInterruptHandler {
    pub unsafe fn construct(&self) { self.construct_with_isolate(Isolate::Current()); }

    pub unsafe fn construct_with_isolate(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().old_data = isolate.allow_side_effects_in_interrupt_handler();
        rt::dcheck!(!isolate.is_null());
        self.isolate.set_allow_side_effects_in_interrupt_handler(true);
    }

    pub unsafe fn close(isolate: Ptr<Isolate>, was_execution_allowed: bool) {
        rt::dcheck!(!isolate.is_null());
        isolate.set_allow_side_effects_in_interrupt_handler(was_execution_allowed);
    }

    pub unsafe fn is_allowed(isolate: Ptr<Isolate>) -> bool { isolate.allow_side_effects_in_interrupt_handler() }

    pub unsafe fn open(isolate: Ptr<Isolate>, was_execution_allowed: Ptr<bool>) {
        rt::dcheck!(!isolate.is_null());
        rt::dcheck!(!was_execution_allowed.is_null());
        *was_execution_allowed.m() = isolate.allow_side_effects_in_interrupt_handler();
        isolate.set_allow_side_effects_in_interrupt_handler(true);
    }

    pub unsafe fn destroy(&self) { self.isolate.set_allow_side_effects_in_interrupt_handler(self.old_data); }
}

impl NoDumpOnJavascriptExecution {
    pub unsafe fn close(isolate: Ptr<Isolate>, was_execution_allowed: bool) {
        rt::dcheck!(!isolate.is_null());
        isolate.set_javascript_execution_dump(was_execution_allowed);
    }

    pub unsafe fn is_allowed(isolate: Ptr<Isolate>) -> bool { isolate.javascript_execution_dump() }

    pub unsafe fn construct(&self) { self.construct_with_isolate(Isolate::Current()); }

    pub unsafe fn construct_with_isolate(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().old_data = isolate.javascript_execution_dump();
        rt::dcheck!(!isolate.is_null());
        self.isolate.set_javascript_execution_dump(true);
    }

    pub unsafe fn open(isolate: Ptr<Isolate>, was_execution_allowed: Ptr<bool>) {
        rt::dcheck!(!isolate.is_null());
        rt::dcheck!(!was_execution_allowed.is_null());
        *was_execution_allowed.m() = isolate.javascript_execution_dump();
        isolate.set_javascript_execution_dump(true);
    }

    pub unsafe fn destroy(&self) { self.isolate.set_javascript_execution_dump(self.old_data); }
}

impl NoThrowOnJavascriptExecution {
    pub unsafe fn close(isolate: Ptr<Isolate>, was_execution_allowed: bool) {
        rt::dcheck!(!isolate.is_null());
        isolate.set_javascript_execution_throws(was_execution_allowed);
    }

    pub unsafe fn is_allowed(isolate: Ptr<Isolate>) -> bool { isolate.javascript_execution_throws() }

    pub unsafe fn construct(&self) { self.construct_with_isolate(Isolate::Current()); }

    pub unsafe fn construct_with_isolate(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().old_data = isolate.javascript_execution_throws();
        rt::dcheck!(!isolate.is_null());
        self.isolate.set_javascript_execution_throws(true);
    }

    pub unsafe fn open(isolate: Ptr<Isolate>, was_execution_allowed: Ptr<bool>) {
        rt::dcheck!(!isolate.is_null());
        rt::dcheck!(!was_execution_allowed.is_null());
        *was_execution_allowed.m() = isolate.javascript_execution_throws();
        isolate.set_javascript_execution_throws(true);
    }

    pub unsafe fn destroy(&self) { self.isolate.set_javascript_execution_throws(self.old_data); }
}

impl DisallowCompilation {
    pub unsafe fn close(isolate: Ptr<Isolate>, was_execution_allowed: bool) {
        rt::dcheck!(!isolate.is_null());
        isolate.set_compilation_assert(was_execution_allowed);
    }

    pub unsafe fn construct(&self) { self.construct_with_isolate(Isolate::Current()); }

    pub unsafe fn construct_with_isolate(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().old_data = isolate.compilation_assert();
        rt::dcheck!(!isolate.is_null());
        self.isolate.set_compilation_assert(false);
    }

    pub unsafe fn is_allowed(isolate: Ptr<Isolate>) -> bool { isolate.compilation_assert() }

    pub unsafe fn open(isolate: Ptr<Isolate>, was_execution_allowed: Ptr<bool>) {
        rt::dcheck!(!isolate.is_null());
        rt::dcheck!(!was_execution_allowed.is_null());
        *was_execution_allowed.m() = isolate.compilation_assert();
        isolate.set_compilation_assert(false);
    }

    pub unsafe fn destroy(&self) { self.isolate.set_compilation_assert(self.old_data); }
}

impl DisallowDeoptimization {
    pub unsafe fn close(isolate: Ptr<Isolate>, was_execution_allowed: bool) {
        rt::dcheck!(!isolate.is_null());
        isolate.set_deoptimization_assert(was_execution_allowed);
    }

    pub unsafe fn construct(&self) { self.construct_with_isolate(Isolate::Current()); }

    pub unsafe fn construct_with_isolate(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().old_data = isolate.deoptimization_assert();
        rt::dcheck!(!isolate.is_null());
        self.isolate.set_deoptimization_assert(false);
    }

    pub unsafe fn is_allowed(isolate: Ptr<Isolate>) -> bool { isolate.deoptimization_assert() }

    pub unsafe fn open(isolate: Ptr<Isolate>, was_execution_allowed: Ptr<bool>) {
        rt::dcheck!(!isolate.is_null());
        rt::dcheck!(!was_execution_allowed.is_null());
        *was_execution_allowed.m() = isolate.deoptimization_assert();
        isolate.set_deoptimization_assert(false);
    }

    pub unsafe fn destroy(&self) { self.isolate.set_deoptimization_assert(self.old_data); }
}

impl DisallowExceptions {
    pub unsafe fn close(isolate: Ptr<Isolate>, was_execution_allowed: bool) {
        rt::dcheck!(!isolate.is_null());
        isolate.set_no_exception_assert(was_execution_allowed);
    }

    pub unsafe fn construct(&self) { self.construct_with_isolate(Isolate::Current()); }

    pub unsafe fn construct_with_isolate(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().old_data = isolate.no_exception_assert();
        rt::dcheck!(!isolate.is_null());
        self.isolate.set_no_exception_assert(false);
    }

    pub unsafe fn is_allowed(isolate: Ptr<Isolate>) -> bool { isolate.no_exception_assert() }

    pub unsafe fn open(isolate: Ptr<Isolate>, was_execution_allowed: Ptr<bool>) {
        rt::dcheck!(!isolate.is_null());
        rt::dcheck!(!was_execution_allowed.is_null());
        *was_execution_allowed.m() = isolate.no_exception_assert();
        isolate.set_no_exception_assert(false);
    }

    pub unsafe fn destroy(&self) { self.isolate.set_no_exception_assert(self.old_data); }
}

impl DisallowJSObjectModification {
    pub unsafe fn close(isolate: Ptr<Isolate>, was_execution_allowed: bool) {
        rt::dcheck!(!isolate.is_null());
        isolate.set_js_object_modification_assert(was_execution_allowed);
    }

    pub unsafe fn construct(&self) { self.construct_with_isolate(Isolate::Current()); }

    pub unsafe fn construct_with_isolate(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().old_data = isolate.js_object_modification_assert();
        rt::dcheck!(!isolate.is_null());
        self.isolate.set_js_object_modification_assert(false);
    }

    pub unsafe fn is_allowed(isolate: Ptr<Isolate>) -> bool { isolate.js_object_modification_assert() }

    pub unsafe fn open(isolate: Ptr<Isolate>, was_execution_allowed: Ptr<bool>) {
        rt::dcheck!(!isolate.is_null());
        rt::dcheck!(!was_execution_allowed.is_null());
        *was_execution_allowed.m() = isolate.js_object_modification_assert();
        isolate.set_js_object_modification_assert(false);
    }

    pub unsafe fn destroy(&self) { self.isolate.set_js_object_modification_assert(self.old_data); }
}

impl DisallowJavascriptExecution {
    pub unsafe fn close(isolate: Ptr<Isolate>, was_execution_allowed: bool) {
        rt::dcheck!(!isolate.is_null());
        isolate.set_javascript_execution_assert(was_execution_allowed);
    }

    pub unsafe fn construct(&self) { self.construct_with_isolate(Isolate::Current()); }

    pub unsafe fn construct_with_isolate(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().old_data = isolate.javascript_execution_assert();
        rt::dcheck!(!isolate.is_null());
        self.isolate.set_javascript_execution_assert(false);
    }

    pub unsafe fn is_allowed(isolate: Ptr<Isolate>) -> bool { isolate.javascript_execution_assert() }

    pub unsafe fn open(isolate: Ptr<Isolate>, was_execution_allowed: Ptr<bool>) {
        rt::dcheck!(!isolate.is_null());
        rt::dcheck!(!was_execution_allowed.is_null());
        *was_execution_allowed.m() = isolate.javascript_execution_assert();
        isolate.set_javascript_execution_assert(false);
    }

    pub unsafe fn destroy(&self) { self.isolate.set_javascript_execution_assert(self.old_data); }
}

impl DisallowSideEffectsInInterruptHandler {
    pub unsafe fn close(isolate: Ptr<Isolate>, was_execution_allowed: bool) {
        rt::dcheck!(!isolate.is_null());
        isolate.set_allow_side_effects_in_interrupt_handler(was_execution_allowed);
    }

    pub unsafe fn construct(&self) { self.construct_with_isolate(Isolate::Current()); }

    pub unsafe fn construct_with_isolate(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().old_data = isolate.allow_side_effects_in_interrupt_handler();
        rt::dcheck!(!isolate.is_null());
        self.isolate.set_allow_side_effects_in_interrupt_handler(false);
    }

    pub unsafe fn is_allowed(isolate: Ptr<Isolate>) -> bool { isolate.allow_side_effects_in_interrupt_handler() }

    pub unsafe fn open(isolate: Ptr<Isolate>, was_execution_allowed: Ptr<bool>) {
        rt::dcheck!(!isolate.is_null());
        rt::dcheck!(!was_execution_allowed.is_null());
        *was_execution_allowed.m() = isolate.allow_side_effects_in_interrupt_handler();
        isolate.set_allow_side_effects_in_interrupt_handler(false);
    }

    pub unsafe fn destroy(&self) { self.isolate.set_allow_side_effects_in_interrupt_handler(self.old_data); }
}

impl DumpOnJavascriptExecution {
    pub unsafe fn close(isolate: Ptr<Isolate>, was_execution_allowed: bool) {
        rt::dcheck!(!isolate.is_null());
        isolate.set_javascript_execution_dump(was_execution_allowed);
    }

    pub unsafe fn construct(&self) { self.construct_with_isolate(Isolate::Current()); }

    pub unsafe fn construct_with_isolate(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().old_data = isolate.javascript_execution_dump();
        rt::dcheck!(!isolate.is_null());
        self.isolate.set_javascript_execution_dump(false);
    }

    pub unsafe fn is_allowed(isolate: Ptr<Isolate>) -> bool { isolate.javascript_execution_dump() }

    pub unsafe fn open(isolate: Ptr<Isolate>, was_execution_allowed: Ptr<bool>) {
        rt::dcheck!(!isolate.is_null());
        rt::dcheck!(!was_execution_allowed.is_null());
        *was_execution_allowed.m() = isolate.javascript_execution_dump();
        isolate.set_javascript_execution_dump(false);
    }

    pub unsafe fn destroy(&self) { self.isolate.set_javascript_execution_dump(self.old_data); }
}

impl ThrowOnJavascriptExecution {
    pub unsafe fn close(isolate: Ptr<Isolate>, was_execution_allowed: bool) {
        rt::dcheck!(!isolate.is_null());
        isolate.set_javascript_execution_throws(was_execution_allowed);
    }

    pub unsafe fn is_allowed(isolate: Ptr<Isolate>) -> bool { isolate.javascript_execution_throws() }

    pub unsafe fn open(isolate: Ptr<Isolate>, was_execution_allowed: Ptr<bool>) {
        rt::dcheck!(!isolate.is_null());
        rt::dcheck!(!was_execution_allowed.is_null());
        *was_execution_allowed.m() = isolate.javascript_execution_throws();
        isolate.set_javascript_execution_throws(false);
    }

    pub unsafe fn construct(&self) { self.construct_with_isolate(Isolate::Current()); }

    pub unsafe fn construct_with_isolate(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().old_data = isolate.javascript_execution_throws();
        rt::dcheck!(!isolate.is_null());
        self.isolate.set_javascript_execution_throws(false);
    }

    pub unsafe fn destroy(&self) { self.isolate.set_javascript_execution_throws(self.old_data); }
}

const _: () =
    assert!(Internals::DISALLOW_GARBAGE_COLLECTION_SIZE as usize == size_of::<DisallowGarbageCollectionInRelease>());
