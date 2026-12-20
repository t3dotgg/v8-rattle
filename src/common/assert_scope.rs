// Copyright 2013 the V8 project authors. All rights reserved.
// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/assert-scope.cc, src/common/assert-scope.h

use std::marker::PhantomData;
use crate::include::v8_internal::Internals;
use crate::include::v8_maybe::{Dtor, New};
use crate::lib::memory::ConstructWithIsolate_2;
use crate::lib::optional::{OptionalDestructBaseTrue, optional};
use crate::lib::utility::IN_PLACE;
use crate::src::base::enum_set::PerThreadAsserts;
use crate::src::base::lazy_instance::Construct;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::execution::isolate::Isolate;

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
    pub isolate: *mut Isolate,
    pub old_data: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowDeoptimization {
    pub isolate: *mut Isolate,
    pub old_data: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowExceptions {
    pub isolate: *mut Isolate,
    pub old_data: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowJSObjectModification {
    pub isolate: *mut Isolate,
    pub old_data: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowJavascriptExecution {
    pub isolate: *mut Isolate,
    pub old_data: bool,
}

impl rt::Destroy for AllowDeoptimization {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllowDeoptimization) { AllowDeoptimization::destroy(this) }
}

impl rt::Destroy for AllowJavascriptExecution {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllowJavascriptExecution) { AllowJavascriptExecution::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowSideEffectsInInterruptHandler {
    pub isolate: *mut Isolate,
    pub old_data: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoDumpOnJavascriptExecution {
    pub isolate: *mut Isolate,
    pub old_data: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoThrowOnJavascriptExecution {
    pub isolate: *mut Isolate,
    pub old_data: bool,
}

impl rt::Destroy for AllowSideEffectsInInterruptHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllowSideEffectsInInterruptHandler) {
        AllowSideEffectsInInterruptHandler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowCompilation {
    pub isolate: *mut Isolate,
    pub old_data: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowDeoptimization {
    pub isolate: *mut Isolate,
    pub old_data: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowExceptions {
    pub isolate: *mut Isolate,
    pub old_data: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowJSObjectModification {
    pub isolate: *mut Isolate,
    pub old_data: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowJavascriptExecution {
    pub isolate: *mut Isolate,
    pub old_data: bool,
}

impl rt::Destroy for DisallowCompilation {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisallowCompilation) { DisallowCompilation::destroy(this) }
}

impl rt::Destroy for DisallowDeoptimization {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisallowDeoptimization) { DisallowDeoptimization::destroy(this) }
}

impl rt::Destroy for DisallowJSObjectModification {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisallowJSObjectModification) { DisallowJSObjectModification::destroy(this) }
}

impl rt::Destroy for DisallowJavascriptExecution {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisallowJavascriptExecution) { DisallowJavascriptExecution::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowSideEffectsInInterruptHandler {
    pub isolate: *mut Isolate,
    pub old_data: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DumpOnJavascriptExecution {
    pub isolate: *mut Isolate,
    pub old_data: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowOnJavascriptExecution {
    pub isolate: *mut Isolate,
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
    pub unsafe fn new(isolate: *mut Isolate) -> Self { Self { _empty: 0 } }
}

impl DisallowJavascriptExecutionDebugOnly {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self { Self { _empty: 0 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowHeapAccessIf {
    pub maybe_disallow: optional<DisallowHeapAccess>,
}

impl DisallowHeapAccessIf {
    #[inline]
    pub unsafe fn new(condition: bool) -> Self {
        let mut this = Self { maybe_disallow: optional::new() };
        if condition {
            optional::emplace_0_3(&raw mut this.maybe_disallow);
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
    pub mutex: *mut Mutex,
    pub no_gc: optional<DisallowGarbageCollection>,
}

impl NoGarbageCollectionMutexGuard {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MutexGuard::destroy(&raw mut (*this).guard); }

    #[inline]
    pub unsafe fn new(mutex: *mut Mutex) -> Self {
        Self {
            guard: MutexGuard::new(mutex),
            mutex,
            no_gc: optional::<DisallowGarbageCollection>::with_in_place_t(IN_PLACE),
        }
    }

    #[inline]
    pub unsafe fn unlock(this: *mut Self) {
        Mutex::unlock((*this).mutex);
        OptionalDestructBaseTrue::reset(&raw mut (*this).no_gc.base.base.base.base.base.base);
    }

    #[inline]
    pub unsafe fn lock(this: *mut Self) {
        Mutex::lock((*this).mutex);
        optional::emplace_0_3(&raw mut (*this).no_gc);
    }
}

impl rt::Destroy for NoGarbageCollectionMutexGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut NoGarbageCollectionMutexGuard) { NoGarbageCollectionMutexGuard::destroy(this) }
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
    *CURRENT_PER_THREAD_ASSERT_DIFFERENCE.p() = asserts.to_integral() ^ INITIAL_VALUE.to_integral();
}

impl<const TYPES0: u32> PerThreadAssertScope_2<false, TYPES0> {
    pub unsafe fn construct<const N: u32>(this: *mut Self) {
        _ = PerThreadAssertScopeEmpty_2::<false, TYPES0>::new();
        (*this).old_data = current_per_thread_asserts();
        // DCHECK(old_data.contains(ASSERT_TYPE_IS_VALID_MARKER));
        set_current_per_thread_asserts((*this).old_data.sub(PerThreadAsserts { bits: N, _of: PhantomData }));
    }
}

impl PerThreadAssertScopeCODEDEPENDENCYCHANGEASSERT<false> {
    pub unsafe fn construct(this: *mut Self) {
        _ = DisallowHeapAccess::new();
        (*this).old_data = current_per_thread_asserts();
        // DCHECK(old_data.contains(ASSERT_TYPE_IS_VALID_MARKER));
        set_current_per_thread_asserts((*this).old_data.sub(PerThreadAsserts { bits: 92, _of: PhantomData }));
    }
}

impl DisallowGarbageCollectionInRelease {
    pub unsafe fn construct(this: *mut Self) {
        _ = DisallowGarbageCollection::new();
        (*this).old_data = current_per_thread_asserts();
        // DCHECK(old_data.contains(ASSERT_TYPE_IS_VALID_MARKER));
        set_current_per_thread_asserts((*this).old_data.sub(PerThreadAsserts { bits: 6, _of: PhantomData }));
    }
}

impl<const TYPES0: u32> PerThreadAssertScope_2<true, TYPES0> {
    pub unsafe fn construct<const N: u32>(this: *mut Self) {
        _ = PerThreadAssertScopeEmpty_2::<true, TYPES0>::new();
        (*this).old_data = current_per_thread_asserts();
        // DCHECK(old_data.contains(ASSERT_TYPE_IS_VALID_MARKER));
        set_current_per_thread_asserts((*this).old_data.bitor(PerThreadAsserts { bits: N, _of: PhantomData }));
    }
}

impl PerThreadAssertScopeCODEDEPENDENCYCHANGEASSERT<true> {
    pub unsafe fn construct(this: *mut Self) {
        _ = AllowHeapAccess::new();
        (*this).old_data = current_per_thread_asserts();
        // DCHECK(old_data.contains(ASSERT_TYPE_IS_VALID_MARKER));
        set_current_per_thread_asserts((*this).old_data.bitor(PerThreadAsserts { bits: 92, _of: PhantomData }));
    }
}

impl AllowGarbageCollectionInRelease {
    pub unsafe fn construct(this: *mut Self) {
        _ = AllowGarbageCollection::new();
        (*this).old_data = current_per_thread_asserts();
        // DCHECK(old_data.contains(ASSERT_TYPE_IS_VALID_MARKER));
        set_current_per_thread_asserts((*this).old_data.bitor(PerThreadAsserts { bits: 6, _of: PhantomData }));
    }
}

impl<const ALLOW: bool, const TYPES0: u32> PerThreadAssertScope_2<ALLOW, TYPES0> {
    pub unsafe fn destroy(this: *mut Self) { Self::release(this); }

    pub unsafe fn release(this: *mut Self) {
        if (*this).old_data.eq(CLEARED_VALUE) {
            return;
        }
        set_current_per_thread_asserts((*this).old_data);
        (*this).old_data = CLEARED_VALUE;
    }

    pub unsafe fn is_allowed<const N: u32, const M: u32>() -> bool {
        // For what is allowed at first this asks whether the difference has none.
        let bits: u32 = N;
        let different: u32 = M;
        (*CURRENT_PER_THREAD_ASSERT_DIFFERENCE.p() & bits) == different
    }
}

impl<const ALLOW: bool> PerThreadAssertScopeCODEDEPENDENCYCHANGEASSERT<ALLOW> {
    pub unsafe fn destroy(this: *mut Self) { Self::release(this); }

    pub unsafe fn release(this: *mut Self) {
        if (*this).old_data.eq(CLEARED_VALUE) {
            return;
        }
        set_current_per_thread_asserts((*this).old_data);
        (*this).old_data = CLEARED_VALUE;
    }

    pub unsafe fn is_allowed() -> bool {
        // For what is allowed at first this asks whether the difference has none.
        let bits: u32 = 92;
        let different: u32 = 0;
        (*CURRENT_PER_THREAD_ASSERT_DIFFERENCE.p() & bits) == different
    }
}

impl<const ALLOW: bool> PerThreadAssertScope<ALLOW> {
    pub unsafe fn destroy(this: *mut Self) { Self::release(this); }

    pub unsafe fn release(this: *mut Self) {
        if (*this).old_data.eq(CLEARED_VALUE) {
            return;
        }
        set_current_per_thread_asserts((*this).old_data);
        (*this).old_data = CLEARED_VALUE;
    }

    pub unsafe fn is_allowed() -> bool {
        // For what is allowed at first this asks whether the difference has none.
        let bits: u32 = 6;
        let different: u32 = 0;
        (*CURRENT_PER_THREAD_ASSERT_DIFFERENCE.p() & bits) == different
    }
}

impl AllowCompilation {
    pub unsafe fn construct(this: *mut Self) { Self::construct_with_isolate(this, Isolate::Current()); }

    pub unsafe fn construct_with_isolate(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        (*this).old_data = Isolate::compilation_assert(isolate);
        rt::dcheck!(!isolate.is_null());
        Isolate::set_compilation_assert((*this).isolate, true);
    }

    pub unsafe fn close(isolate: *mut Isolate, was_execution_allowed: bool) {
        rt::dcheck!(!isolate.is_null());
        Isolate::set_compilation_assert(isolate, was_execution_allowed);
    }

    pub unsafe fn is_allowed(isolate: *mut Isolate) -> bool { Isolate::compilation_assert(isolate) }

    pub unsafe fn open(isolate: *mut Isolate, was_execution_allowed: *mut bool) {
        rt::dcheck!(!isolate.is_null());
        rt::dcheck!(!was_execution_allowed.is_null());
        *was_execution_allowed = Isolate::compilation_assert(isolate);
        Isolate::set_compilation_assert(isolate, true);
    }

    pub unsafe fn destroy(this: *mut Self) { Isolate::set_compilation_assert((*this).isolate, (*this).old_data); }
}

impl AllowDeoptimization {
    pub unsafe fn construct(this: *mut Self) { Self::construct_with_isolate(this, Isolate::Current()); }

    pub unsafe fn construct_with_isolate(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        (*this).old_data = Isolate::deoptimization_assert(isolate);
        rt::dcheck!(!isolate.is_null());
        Isolate::set_deoptimization_assert((*this).isolate, true);
    }

    pub unsafe fn close(isolate: *mut Isolate, was_execution_allowed: bool) {
        rt::dcheck!(!isolate.is_null());
        Isolate::set_deoptimization_assert(isolate, was_execution_allowed);
    }

    pub unsafe fn is_allowed(isolate: *mut Isolate) -> bool { Isolate::deoptimization_assert(isolate) }

    pub unsafe fn open(isolate: *mut Isolate, was_execution_allowed: *mut bool) {
        rt::dcheck!(!isolate.is_null());
        rt::dcheck!(!was_execution_allowed.is_null());
        *was_execution_allowed = Isolate::deoptimization_assert(isolate);
        Isolate::set_deoptimization_assert(isolate, true);
    }

    pub unsafe fn destroy(this: *mut Self) { Isolate::set_deoptimization_assert((*this).isolate, (*this).old_data); }
}

impl AllowExceptions {
    pub unsafe fn construct(this: *mut Self) { Self::construct_with_isolate(this, Isolate::Current()); }

    pub unsafe fn construct_with_isolate(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        (*this).old_data = Isolate::no_exception_assert(isolate);
        rt::dcheck!(!isolate.is_null());
        Isolate::set_no_exception_assert((*this).isolate, true);
    }

    pub unsafe fn close(isolate: *mut Isolate, was_execution_allowed: bool) {
        rt::dcheck!(!isolate.is_null());
        Isolate::set_no_exception_assert(isolate, was_execution_allowed);
    }

    pub unsafe fn is_allowed(isolate: *mut Isolate) -> bool { Isolate::no_exception_assert(isolate) }

    pub unsafe fn open(isolate: *mut Isolate, was_execution_allowed: *mut bool) {
        rt::dcheck!(!isolate.is_null());
        rt::dcheck!(!was_execution_allowed.is_null());
        *was_execution_allowed = Isolate::no_exception_assert(isolate);
        Isolate::set_no_exception_assert(isolate, true);
    }

    pub unsafe fn destroy(this: *mut Self) { Isolate::set_no_exception_assert((*this).isolate, (*this).old_data); }
}

impl AllowJSObjectModification {
    pub unsafe fn construct(this: *mut Self) { Self::construct_with_isolate(this, Isolate::Current()); }

    pub unsafe fn construct_with_isolate(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        (*this).old_data = Isolate::js_object_modification_assert(isolate);
        rt::dcheck!(!isolate.is_null());
        Isolate::set_js_object_modification_assert((*this).isolate, true);
    }

    pub unsafe fn close(isolate: *mut Isolate, was_execution_allowed: bool) {
        rt::dcheck!(!isolate.is_null());
        Isolate::set_js_object_modification_assert(isolate, was_execution_allowed);
    }

    pub unsafe fn is_allowed(isolate: *mut Isolate) -> bool { Isolate::js_object_modification_assert(isolate) }

    pub unsafe fn open(isolate: *mut Isolate, was_execution_allowed: *mut bool) {
        rt::dcheck!(!isolate.is_null());
        rt::dcheck!(!was_execution_allowed.is_null());
        *was_execution_allowed = Isolate::js_object_modification_assert(isolate);
        Isolate::set_js_object_modification_assert(isolate, true);
    }

    pub unsafe fn destroy(this: *mut Self) {
        Isolate::set_js_object_modification_assert((*this).isolate, (*this).old_data);
    }
}

impl AllowJavascriptExecution {
    pub unsafe fn construct(this: *mut Self) { Self::construct_with_isolate(this, Isolate::Current()); }

    pub unsafe fn construct_with_isolate(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        (*this).old_data = Isolate::javascript_execution_assert(isolate);
        rt::dcheck!(!isolate.is_null());
        Isolate::set_javascript_execution_assert((*this).isolate, true);
    }

    pub unsafe fn close(isolate: *mut Isolate, was_execution_allowed: bool) {
        rt::dcheck!(!isolate.is_null());
        Isolate::set_javascript_execution_assert(isolate, was_execution_allowed);
    }

    pub unsafe fn is_allowed(isolate: *mut Isolate) -> bool { Isolate::javascript_execution_assert(isolate) }

    pub unsafe fn open(isolate: *mut Isolate, was_execution_allowed: *mut bool) {
        rt::dcheck!(!isolate.is_null());
        rt::dcheck!(!was_execution_allowed.is_null());
        *was_execution_allowed = Isolate::javascript_execution_assert(isolate);
        Isolate::set_javascript_execution_assert(isolate, true);
    }

    pub unsafe fn destroy(this: *mut Self) {
        Isolate::set_javascript_execution_assert((*this).isolate, (*this).old_data);
    }
}

impl AllowSideEffectsInInterruptHandler {
    pub unsafe fn construct(this: *mut Self) { Self::construct_with_isolate(this, Isolate::Current()); }

    pub unsafe fn construct_with_isolate(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        (*this).old_data = Isolate::allow_side_effects_in_interrupt_handler(isolate);
        rt::dcheck!(!isolate.is_null());
        Isolate::set_allow_side_effects_in_interrupt_handler((*this).isolate, true);
    }

    pub unsafe fn close(isolate: *mut Isolate, was_execution_allowed: bool) {
        rt::dcheck!(!isolate.is_null());
        Isolate::set_allow_side_effects_in_interrupt_handler(isolate, was_execution_allowed);
    }

    pub unsafe fn is_allowed(isolate: *mut Isolate) -> bool {
        Isolate::allow_side_effects_in_interrupt_handler(isolate)
    }

    pub unsafe fn open(isolate: *mut Isolate, was_execution_allowed: *mut bool) {
        rt::dcheck!(!isolate.is_null());
        rt::dcheck!(!was_execution_allowed.is_null());
        *was_execution_allowed = Isolate::allow_side_effects_in_interrupt_handler(isolate);
        Isolate::set_allow_side_effects_in_interrupt_handler(isolate, true);
    }

    pub unsafe fn destroy(this: *mut Self) {
        Isolate::set_allow_side_effects_in_interrupt_handler((*this).isolate, (*this).old_data);
    }
}

impl NoDumpOnJavascriptExecution {
    pub unsafe fn close(isolate: *mut Isolate, was_execution_allowed: bool) {
        rt::dcheck!(!isolate.is_null());
        Isolate::set_javascript_execution_dump(isolate, was_execution_allowed);
    }

    pub unsafe fn is_allowed(isolate: *mut Isolate) -> bool { Isolate::javascript_execution_dump(isolate) }

    pub unsafe fn construct(this: *mut Self) { Self::construct_with_isolate(this, Isolate::Current()); }

    pub unsafe fn construct_with_isolate(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        (*this).old_data = Isolate::javascript_execution_dump(isolate);
        rt::dcheck!(!isolate.is_null());
        Isolate::set_javascript_execution_dump((*this).isolate, true);
    }

    pub unsafe fn open(isolate: *mut Isolate, was_execution_allowed: *mut bool) {
        rt::dcheck!(!isolate.is_null());
        rt::dcheck!(!was_execution_allowed.is_null());
        *was_execution_allowed = Isolate::javascript_execution_dump(isolate);
        Isolate::set_javascript_execution_dump(isolate, true);
    }

    pub unsafe fn destroy(this: *mut Self) {
        Isolate::set_javascript_execution_dump((*this).isolate, (*this).old_data);
    }
}

impl NoThrowOnJavascriptExecution {
    pub unsafe fn close(isolate: *mut Isolate, was_execution_allowed: bool) {
        rt::dcheck!(!isolate.is_null());
        Isolate::set_javascript_execution_throws(isolate, was_execution_allowed);
    }

    pub unsafe fn is_allowed(isolate: *mut Isolate) -> bool { Isolate::javascript_execution_throws(isolate) }

    pub unsafe fn construct(this: *mut Self) { Self::construct_with_isolate(this, Isolate::Current()); }

    pub unsafe fn construct_with_isolate(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        (*this).old_data = Isolate::javascript_execution_throws(isolate);
        rt::dcheck!(!isolate.is_null());
        Isolate::set_javascript_execution_throws((*this).isolate, true);
    }

    pub unsafe fn open(isolate: *mut Isolate, was_execution_allowed: *mut bool) {
        rt::dcheck!(!isolate.is_null());
        rt::dcheck!(!was_execution_allowed.is_null());
        *was_execution_allowed = Isolate::javascript_execution_throws(isolate);
        Isolate::set_javascript_execution_throws(isolate, true);
    }

    pub unsafe fn destroy(this: *mut Self) {
        Isolate::set_javascript_execution_throws((*this).isolate, (*this).old_data);
    }
}

impl DisallowCompilation {
    pub unsafe fn close(isolate: *mut Isolate, was_execution_allowed: bool) {
        rt::dcheck!(!isolate.is_null());
        Isolate::set_compilation_assert(isolate, was_execution_allowed);
    }

    pub unsafe fn construct(this: *mut Self) { Self::construct_with_isolate(this, Isolate::Current()); }

    pub unsafe fn construct_with_isolate(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        (*this).old_data = Isolate::compilation_assert(isolate);
        rt::dcheck!(!isolate.is_null());
        Isolate::set_compilation_assert((*this).isolate, false);
    }

    pub unsafe fn is_allowed(isolate: *mut Isolate) -> bool { Isolate::compilation_assert(isolate) }

    pub unsafe fn open(isolate: *mut Isolate, was_execution_allowed: *mut bool) {
        rt::dcheck!(!isolate.is_null());
        rt::dcheck!(!was_execution_allowed.is_null());
        *was_execution_allowed = Isolate::compilation_assert(isolate);
        Isolate::set_compilation_assert(isolate, false);
    }

    pub unsafe fn destroy(this: *mut Self) { Isolate::set_compilation_assert((*this).isolate, (*this).old_data); }
}

impl DisallowDeoptimization {
    pub unsafe fn close(isolate: *mut Isolate, was_execution_allowed: bool) {
        rt::dcheck!(!isolate.is_null());
        Isolate::set_deoptimization_assert(isolate, was_execution_allowed);
    }

    pub unsafe fn construct(this: *mut Self) { Self::construct_with_isolate(this, Isolate::Current()); }

    pub unsafe fn construct_with_isolate(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        (*this).old_data = Isolate::deoptimization_assert(isolate);
        rt::dcheck!(!isolate.is_null());
        Isolate::set_deoptimization_assert((*this).isolate, false);
    }

    pub unsafe fn is_allowed(isolate: *mut Isolate) -> bool { Isolate::deoptimization_assert(isolate) }

    pub unsafe fn open(isolate: *mut Isolate, was_execution_allowed: *mut bool) {
        rt::dcheck!(!isolate.is_null());
        rt::dcheck!(!was_execution_allowed.is_null());
        *was_execution_allowed = Isolate::deoptimization_assert(isolate);
        Isolate::set_deoptimization_assert(isolate, false);
    }

    pub unsafe fn destroy(this: *mut Self) { Isolate::set_deoptimization_assert((*this).isolate, (*this).old_data); }
}

impl DisallowExceptions {
    pub unsafe fn close(isolate: *mut Isolate, was_execution_allowed: bool) {
        rt::dcheck!(!isolate.is_null());
        Isolate::set_no_exception_assert(isolate, was_execution_allowed);
    }

    pub unsafe fn construct(this: *mut Self) { Self::construct_with_isolate(this, Isolate::Current()); }

    pub unsafe fn construct_with_isolate(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        (*this).old_data = Isolate::no_exception_assert(isolate);
        rt::dcheck!(!isolate.is_null());
        Isolate::set_no_exception_assert((*this).isolate, false);
    }

    pub unsafe fn is_allowed(isolate: *mut Isolate) -> bool { Isolate::no_exception_assert(isolate) }

    pub unsafe fn open(isolate: *mut Isolate, was_execution_allowed: *mut bool) {
        rt::dcheck!(!isolate.is_null());
        rt::dcheck!(!was_execution_allowed.is_null());
        *was_execution_allowed = Isolate::no_exception_assert(isolate);
        Isolate::set_no_exception_assert(isolate, false);
    }

    pub unsafe fn destroy(this: *mut Self) { Isolate::set_no_exception_assert((*this).isolate, (*this).old_data); }
}

impl DisallowJSObjectModification {
    pub unsafe fn close(isolate: *mut Isolate, was_execution_allowed: bool) {
        rt::dcheck!(!isolate.is_null());
        Isolate::set_js_object_modification_assert(isolate, was_execution_allowed);
    }

    pub unsafe fn construct(this: *mut Self) { Self::construct_with_isolate(this, Isolate::Current()); }

    pub unsafe fn construct_with_isolate(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        (*this).old_data = Isolate::js_object_modification_assert(isolate);
        rt::dcheck!(!isolate.is_null());
        Isolate::set_js_object_modification_assert((*this).isolate, false);
    }

    pub unsafe fn is_allowed(isolate: *mut Isolate) -> bool { Isolate::js_object_modification_assert(isolate) }

    pub unsafe fn open(isolate: *mut Isolate, was_execution_allowed: *mut bool) {
        rt::dcheck!(!isolate.is_null());
        rt::dcheck!(!was_execution_allowed.is_null());
        *was_execution_allowed = Isolate::js_object_modification_assert(isolate);
        Isolate::set_js_object_modification_assert(isolate, false);
    }

    pub unsafe fn destroy(this: *mut Self) {
        Isolate::set_js_object_modification_assert((*this).isolate, (*this).old_data);
    }
}

impl DisallowJavascriptExecution {
    pub unsafe fn close(isolate: *mut Isolate, was_execution_allowed: bool) {
        rt::dcheck!(!isolate.is_null());
        Isolate::set_javascript_execution_assert(isolate, was_execution_allowed);
    }

    pub unsafe fn construct(this: *mut Self) { Self::construct_with_isolate(this, Isolate::Current()); }

    pub unsafe fn construct_with_isolate(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        (*this).old_data = Isolate::javascript_execution_assert(isolate);
        rt::dcheck!(!isolate.is_null());
        Isolate::set_javascript_execution_assert((*this).isolate, false);
    }

    pub unsafe fn is_allowed(isolate: *mut Isolate) -> bool { Isolate::javascript_execution_assert(isolate) }

    pub unsafe fn open(isolate: *mut Isolate, was_execution_allowed: *mut bool) {
        rt::dcheck!(!isolate.is_null());
        rt::dcheck!(!was_execution_allowed.is_null());
        *was_execution_allowed = Isolate::javascript_execution_assert(isolate);
        Isolate::set_javascript_execution_assert(isolate, false);
    }

    pub unsafe fn destroy(this: *mut Self) {
        Isolate::set_javascript_execution_assert((*this).isolate, (*this).old_data);
    }
}

rt::forward!(DisallowJavascriptExecution as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(DisallowJavascriptExecution as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

impl DisallowSideEffectsInInterruptHandler {
    pub unsafe fn close(isolate: *mut Isolate, was_execution_allowed: bool) {
        rt::dcheck!(!isolate.is_null());
        Isolate::set_allow_side_effects_in_interrupt_handler(isolate, was_execution_allowed);
    }

    pub unsafe fn construct(this: *mut Self) { Self::construct_with_isolate(this, Isolate::Current()); }

    pub unsafe fn construct_with_isolate(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        (*this).old_data = Isolate::allow_side_effects_in_interrupt_handler(isolate);
        rt::dcheck!(!isolate.is_null());
        Isolate::set_allow_side_effects_in_interrupt_handler((*this).isolate, false);
    }

    pub unsafe fn is_allowed(isolate: *mut Isolate) -> bool {
        Isolate::allow_side_effects_in_interrupt_handler(isolate)
    }

    pub unsafe fn open(isolate: *mut Isolate, was_execution_allowed: *mut bool) {
        rt::dcheck!(!isolate.is_null());
        rt::dcheck!(!was_execution_allowed.is_null());
        *was_execution_allowed = Isolate::allow_side_effects_in_interrupt_handler(isolate);
        Isolate::set_allow_side_effects_in_interrupt_handler(isolate, false);
    }

    pub unsafe fn destroy(this: *mut Self) {
        Isolate::set_allow_side_effects_in_interrupt_handler((*this).isolate, (*this).old_data);
    }
}

impl DumpOnJavascriptExecution {
    pub unsafe fn close(isolate: *mut Isolate, was_execution_allowed: bool) {
        rt::dcheck!(!isolate.is_null());
        Isolate::set_javascript_execution_dump(isolate, was_execution_allowed);
    }

    pub unsafe fn construct(this: *mut Self) { Self::construct_with_isolate(this, Isolate::Current()); }

    pub unsafe fn construct_with_isolate(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        (*this).old_data = Isolate::javascript_execution_dump(isolate);
        rt::dcheck!(!isolate.is_null());
        Isolate::set_javascript_execution_dump((*this).isolate, false);
    }

    pub unsafe fn is_allowed(isolate: *mut Isolate) -> bool { Isolate::javascript_execution_dump(isolate) }

    pub unsafe fn open(isolate: *mut Isolate, was_execution_allowed: *mut bool) {
        rt::dcheck!(!isolate.is_null());
        rt::dcheck!(!was_execution_allowed.is_null());
        *was_execution_allowed = Isolate::javascript_execution_dump(isolate);
        Isolate::set_javascript_execution_dump(isolate, false);
    }

    pub unsafe fn destroy(this: *mut Self) {
        Isolate::set_javascript_execution_dump((*this).isolate, (*this).old_data);
    }
}

impl ThrowOnJavascriptExecution {
    pub unsafe fn close(isolate: *mut Isolate, was_execution_allowed: bool) {
        rt::dcheck!(!isolate.is_null());
        Isolate::set_javascript_execution_throws(isolate, was_execution_allowed);
    }

    pub unsafe fn is_allowed(isolate: *mut Isolate) -> bool { Isolate::javascript_execution_throws(isolate) }

    pub unsafe fn open(isolate: *mut Isolate, was_execution_allowed: *mut bool) {
        rt::dcheck!(!isolate.is_null());
        rt::dcheck!(!was_execution_allowed.is_null());
        *was_execution_allowed = Isolate::javascript_execution_throws(isolate);
        Isolate::set_javascript_execution_throws(isolate, false);
    }

    pub unsafe fn construct(this: *mut Self) { Self::construct_with_isolate(this, Isolate::Current()); }

    pub unsafe fn construct_with_isolate(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        (*this).old_data = Isolate::javascript_execution_throws(isolate);
        rt::dcheck!(!isolate.is_null());
        Isolate::set_javascript_execution_throws((*this).isolate, false);
    }

    pub unsafe fn destroy(this: *mut Self) {
        Isolate::set_javascript_execution_throws((*this).isolate, (*this).old_data);
    }
}

rt::forward!(DisallowSideEffectsInInterruptHandler as ConstructWithIsolate_2<Isolate>: construct(this: *mut Self, isolate: *mut Isolate) = Self::construct_with_isolate);
rt::forward!(DisallowSideEffectsInInterruptHandler as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

const _: () =
    assert!(Internals::DISALLOW_GARBAGE_COLLECTION_SIZE as usize == size_of::<DisallowGarbageCollectionInRelease>());
