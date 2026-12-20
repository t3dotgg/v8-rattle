// Copyright 2013 the V8 project authors. All rights reserved.
// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/assert-scope.cc, src/common/assert-scope.h

use crate::lib::__optional::optional::{__Cr___optional_destruct_base_48189, __Cr_optional_15d95};
use crate::lib::__utility::in_place::in_place;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::execution::isolate::Isolate;

/// All asserts are allowed by default except for one, and the cleared bit is not
/// set.
pub const kInitialValue: EnumSet<u32, u32> = EnumSet::<u32, u32> { bits_: 0xffffffdf, _of: std::marker::PhantomData };

/// The cleared value is the only one where ASSERT_TYPE_IS_VALID_MARKER is not
/// set.
pub const kClearedValue: EnumSet<u32, u32> = EnumSet::<u32, u32> { bits_: 0, _of: std::marker::PhantomData };

/// Thread-local storage for assert data. It has only what differs from
/// kInitialValue, since a thread local of Rattle begins as zeros.
rt::thread_local! { pub static current_per_thread_assert_difference: u32; }

pub unsafe fn CurrentPerThreadAsserts() -> EnumSet<u32, u32> {
    EnumSet::<u32, u32>::FromIntegral(*current_per_thread_assert_difference.p() ^ kInitialValue.ToIntegral())
}

pub unsafe fn SetCurrentPerThreadAsserts(asserts: EnumSet<u32, u32>) {
    *current_per_thread_assert_difference.p() = asserts.ToIntegral() ^ kInitialValue.ToIntegral();
}

impl<const kTypes0: u32> internal_PerThreadAssertScope_989cf<false, kTypes0> {
    pub unsafe fn internal_ctor_edcef<const N: u32>(this: *mut Self) {
        _ = internal_PerThreadAssertScopeEmpty_b2a27::<false, kTypes0>::new();
        (*this).old_data_ = CurrentPerThreadAsserts();
        SetCurrentPerThreadAsserts(
            (*this).old_data_.op_sub_PerThreadAsserts(EnumSet::<u32, u32> { bits_: N, _of: std::marker::PhantomData }),
        );
    }
}

impl internal_PerThreadAssertScope_bb2a3<false> {
    pub unsafe fn internal_ctor_bbb99(this: *mut Self) {
        _ = internal_PerThreadAssertScopeEmpty_4cc17::<false>::new();
        (*this).old_data_ = CurrentPerThreadAsserts();
        SetCurrentPerThreadAsserts(
            (*this).old_data_.op_sub_PerThreadAsserts(EnumSet::<u32, u32> { bits_: 92, _of: std::marker::PhantomData }),
        );
    }
}

impl internal_PerThreadAssertScope_83117<false> {
    pub unsafe fn internal_ctor_f30bc(this: *mut Self) {
        _ = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        (*this).old_data_ = CurrentPerThreadAsserts();
        SetCurrentPerThreadAsserts(
            (*this).old_data_.op_sub_PerThreadAsserts(EnumSet::<u32, u32> { bits_: 6, _of: std::marker::PhantomData }),
        );
    }
}

impl<const kTypes0: u32> internal_PerThreadAssertScope_989cf<true, kTypes0> {
    pub unsafe fn internal_ctor_33eed<const N: u32>(this: *mut Self) {
        _ = internal_PerThreadAssertScopeEmpty_b2a27::<true, kTypes0>::new();
        (*this).old_data_ = CurrentPerThreadAsserts();
        SetCurrentPerThreadAsserts(
            (*this).old_data_.base_op_or_T_const_f84f7(EnumSet::<u32, u32> { bits_: N, _of: std::marker::PhantomData }),
        );
    }
}

impl internal_PerThreadAssertScope_bb2a3<true> {
    pub unsafe fn internal_ctor_edbd7(this: *mut Self) {
        _ = internal_PerThreadAssertScopeEmpty_4cc17::<true>::new();
        (*this).old_data_ = CurrentPerThreadAsserts();
        SetCurrentPerThreadAsserts(
            (*this)
                .old_data_
                .base_op_or_T_const_f84f7(EnumSet::<u32, u32> { bits_: 92, _of: std::marker::PhantomData }),
        );
    }
}

impl internal_PerThreadAssertScope_83117<true> {
    pub unsafe fn internal_ctor_0820c(this: *mut Self) {
        _ = internal_PerThreadAssertScopeEmpty_a2f5d::<true>::new();
        (*this).old_data_ = CurrentPerThreadAsserts();
        SetCurrentPerThreadAsserts(
            (*this).old_data_.base_op_or_T_const_f84f7(EnumSet::<u32, u32> { bits_: 6, _of: std::marker::PhantomData }),
        );
    }
}

impl<const kAllow: bool, const kTypes0: u32> internal_PerThreadAssertScope_989cf<kAllow, kTypes0> {
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this); }

    pub unsafe fn Release(this: *mut Self) {
        if (*this).old_data_.op_eq(kClearedValue) {
            return;
        }
        SetCurrentPerThreadAsserts((*this).old_data_);
        (*this).old_data_ = kClearedValue;
    }

    pub unsafe fn IsAllowed<const N: u32, const M: u32>() -> bool {
        // For what is allowed at first this asks whether the difference has none.
        let kBits: u32 = N;
        let kDifferent: u32 = M;
        (*current_per_thread_assert_difference.p() & kBits) == kDifferent
    }
}

impl<const kAllow: bool> internal_PerThreadAssertScope_bb2a3<kAllow> {
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this); }

    pub unsafe fn Release(this: *mut Self) {
        if (*this).old_data_.op_eq(kClearedValue) {
            return;
        }
        SetCurrentPerThreadAsserts((*this).old_data_);
        (*this).old_data_ = kClearedValue;
    }

    pub unsafe fn IsAllowed() -> bool {
        // For what is allowed at first this asks whether the difference has none.
        let kBits: u32 = 92;
        let kDifferent: u32 = 0;
        (*current_per_thread_assert_difference.p() & kBits) == kDifferent
    }
}

impl<const kAllow: bool> internal_PerThreadAssertScope_83117<kAllow> {
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this); }

    pub unsafe fn Release(this: *mut Self) {
        if (*this).old_data_.op_eq(kClearedValue) {
            return;
        }
        SetCurrentPerThreadAsserts((*this).old_data_);
        (*this).old_data_ = kClearedValue;
    }

    pub unsafe fn IsAllowed() -> bool {
        // For what is allowed at first this asks whether the difference has none.
        let kBits: u32 = 6;
        let kDifferent: u32 = 0;
        (*current_per_thread_assert_difference.p() & kBits) == kDifferent
    }
}

impl AllowCompilation {
    pub unsafe fn ctor(this: *mut Self) { Self::ctor_Isolate_ptr(this, Isolate::Current()); }

    pub unsafe fn ctor_Isolate_ptr(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).old_data_ = Isolate::compilation_assert(isolate);
        Isolate::set_compilation_assert((*this).isolate_, true);
    }

    pub unsafe fn Close(isolate: *mut Isolate, was_execution_allowed: bool) {
        Isolate::set_compilation_assert(isolate, was_execution_allowed);
    }

    pub unsafe fn IsAllowed(isolate: *mut Isolate) -> bool { Isolate::compilation_assert(isolate) }

    pub unsafe fn Open(isolate: *mut Isolate, was_execution_allowed: *mut bool) {
        *was_execution_allowed = Isolate::compilation_assert(isolate);
        Isolate::set_compilation_assert(isolate, true);
    }

    pub unsafe fn dtor(this: *mut Self) { Isolate::set_compilation_assert((*this).isolate_, (*this).old_data_); }
}

impl AllowDeoptimization {
    pub unsafe fn ctor(this: *mut Self) { Self::ctor_Isolate_ptr(this, Isolate::Current()); }

    pub unsafe fn ctor_Isolate_ptr(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).old_data_ = Isolate::deoptimization_assert(isolate);
        Isolate::set_deoptimization_assert((*this).isolate_, true);
    }

    pub unsafe fn Close(isolate: *mut Isolate, was_execution_allowed: bool) {
        Isolate::set_deoptimization_assert(isolate, was_execution_allowed);
    }

    pub unsafe fn IsAllowed(isolate: *mut Isolate) -> bool { Isolate::deoptimization_assert(isolate) }

    pub unsafe fn Open(isolate: *mut Isolate, was_execution_allowed: *mut bool) {
        *was_execution_allowed = Isolate::deoptimization_assert(isolate);
        Isolate::set_deoptimization_assert(isolate, true);
    }

    pub unsafe fn dtor(this: *mut Self) { Isolate::set_deoptimization_assert((*this).isolate_, (*this).old_data_); }
}

impl AllowExceptions {
    pub unsafe fn ctor(this: *mut Self) { Self::ctor_Isolate_ptr(this, Isolate::Current()); }

    pub unsafe fn ctor_Isolate_ptr(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).old_data_ = Isolate::no_exception_assert(isolate);
        Isolate::set_no_exception_assert((*this).isolate_, true);
    }

    pub unsafe fn Close(isolate: *mut Isolate, was_execution_allowed: bool) {
        Isolate::set_no_exception_assert(isolate, was_execution_allowed);
    }

    pub unsafe fn IsAllowed(isolate: *mut Isolate) -> bool { Isolate::no_exception_assert(isolate) }

    pub unsafe fn Open(isolate: *mut Isolate, was_execution_allowed: *mut bool) {
        *was_execution_allowed = Isolate::no_exception_assert(isolate);
        Isolate::set_no_exception_assert(isolate, true);
    }

    pub unsafe fn dtor(this: *mut Self) { Isolate::set_no_exception_assert((*this).isolate_, (*this).old_data_); }
}

impl AllowJSObjectModification {
    pub unsafe fn ctor(this: *mut Self) { Self::ctor_Isolate_ptr(this, Isolate::Current()); }

    pub unsafe fn ctor_Isolate_ptr(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).old_data_ = Isolate::js_object_modification_assert(isolate);
        Isolate::set_js_object_modification_assert((*this).isolate_, true);
    }

    pub unsafe fn Close(isolate: *mut Isolate, was_execution_allowed: bool) {
        Isolate::set_js_object_modification_assert(isolate, was_execution_allowed);
    }

    pub unsafe fn IsAllowed(isolate: *mut Isolate) -> bool { Isolate::js_object_modification_assert(isolate) }

    pub unsafe fn Open(isolate: *mut Isolate, was_execution_allowed: *mut bool) {
        *was_execution_allowed = Isolate::js_object_modification_assert(isolate);
        Isolate::set_js_object_modification_assert(isolate, true);
    }

    pub unsafe fn dtor(this: *mut Self) {
        Isolate::set_js_object_modification_assert((*this).isolate_, (*this).old_data_);
    }
}

impl AllowJavascriptExecution {
    pub unsafe fn ctor(this: *mut Self) { Self::ctor_Isolate_ptr(this, Isolate::Current()); }

    pub unsafe fn ctor_Isolate_ptr(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).old_data_ = Isolate::javascript_execution_assert(isolate);
        Isolate::set_javascript_execution_assert((*this).isolate_, true);
    }

    pub unsafe fn Close(isolate: *mut Isolate, was_execution_allowed: bool) {
        Isolate::set_javascript_execution_assert(isolate, was_execution_allowed);
    }

    pub unsafe fn IsAllowed(isolate: *mut Isolate) -> bool { Isolate::javascript_execution_assert(isolate) }

    pub unsafe fn Open(isolate: *mut Isolate, was_execution_allowed: *mut bool) {
        *was_execution_allowed = Isolate::javascript_execution_assert(isolate);
        Isolate::set_javascript_execution_assert(isolate, true);
    }

    pub unsafe fn dtor(this: *mut Self) {
        Isolate::set_javascript_execution_assert((*this).isolate_, (*this).old_data_);
    }
}

impl AllowSideEffectsInInterruptHandler {
    pub unsafe fn ctor(this: *mut Self) { Self::ctor_Isolate_ptr(this, Isolate::Current()); }

    pub unsafe fn ctor_Isolate_ptr(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).old_data_ = Isolate::allow_side_effects_in_interrupt_handler(isolate);
        Isolate::set_allow_side_effects_in_interrupt_handler((*this).isolate_, true);
    }

    pub unsafe fn Close(isolate: *mut Isolate, was_execution_allowed: bool) {
        Isolate::set_allow_side_effects_in_interrupt_handler(isolate, was_execution_allowed);
    }

    pub unsafe fn IsAllowed(isolate: *mut Isolate) -> bool { Isolate::allow_side_effects_in_interrupt_handler(isolate) }

    pub unsafe fn Open(isolate: *mut Isolate, was_execution_allowed: *mut bool) {
        *was_execution_allowed = Isolate::allow_side_effects_in_interrupt_handler(isolate);
        Isolate::set_allow_side_effects_in_interrupt_handler(isolate, true);
    }

    pub unsafe fn dtor(this: *mut Self) {
        Isolate::set_allow_side_effects_in_interrupt_handler((*this).isolate_, (*this).old_data_);
    }
}

impl NoDumpOnJavascriptExecution {
    pub unsafe fn Close(isolate: *mut Isolate, was_execution_allowed: bool) {
        Isolate::set_javascript_execution_dump(isolate, was_execution_allowed);
    }

    pub unsafe fn IsAllowed(isolate: *mut Isolate) -> bool { Isolate::javascript_execution_dump(isolate) }

    pub unsafe fn ctor(this: *mut Self) { Self::ctor_Isolate_ptr(this, Isolate::Current()); }

    pub unsafe fn ctor_Isolate_ptr(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).old_data_ = Isolate::javascript_execution_dump(isolate);
        Isolate::set_javascript_execution_dump((*this).isolate_, true);
    }

    pub unsafe fn Open(isolate: *mut Isolate, was_execution_allowed: *mut bool) {
        *was_execution_allowed = Isolate::javascript_execution_dump(isolate);
        Isolate::set_javascript_execution_dump(isolate, true);
    }

    pub unsafe fn dtor(this: *mut Self) { Isolate::set_javascript_execution_dump((*this).isolate_, (*this).old_data_); }
}

impl NoThrowOnJavascriptExecution {
    pub unsafe fn Close(isolate: *mut Isolate, was_execution_allowed: bool) {
        Isolate::set_javascript_execution_throws(isolate, was_execution_allowed);
    }

    pub unsafe fn IsAllowed(isolate: *mut Isolate) -> bool { Isolate::javascript_execution_throws(isolate) }

    pub unsafe fn ctor(this: *mut Self) { Self::ctor_Isolate_ptr(this, Isolate::Current()); }

    pub unsafe fn ctor_Isolate_ptr(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).old_data_ = Isolate::javascript_execution_throws(isolate);
        Isolate::set_javascript_execution_throws((*this).isolate_, true);
    }

    pub unsafe fn Open(isolate: *mut Isolate, was_execution_allowed: *mut bool) {
        *was_execution_allowed = Isolate::javascript_execution_throws(isolate);
        Isolate::set_javascript_execution_throws(isolate, true);
    }

    pub unsafe fn dtor(this: *mut Self) {
        Isolate::set_javascript_execution_throws((*this).isolate_, (*this).old_data_);
    }
}

impl DisallowCompilation {
    pub unsafe fn Close(isolate: *mut Isolate, was_execution_allowed: bool) {
        Isolate::set_compilation_assert(isolate, was_execution_allowed);
    }

    pub unsafe fn ctor(this: *mut Self) { Self::ctor_Isolate_ptr(this, Isolate::Current()); }

    pub unsafe fn ctor_Isolate_ptr(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).old_data_ = Isolate::compilation_assert(isolate);
        Isolate::set_compilation_assert((*this).isolate_, false);
    }

    pub unsafe fn IsAllowed(isolate: *mut Isolate) -> bool { Isolate::compilation_assert(isolate) }

    pub unsafe fn Open(isolate: *mut Isolate, was_execution_allowed: *mut bool) {
        *was_execution_allowed = Isolate::compilation_assert(isolate);
        Isolate::set_compilation_assert(isolate, false);
    }

    pub unsafe fn dtor(this: *mut Self) { Isolate::set_compilation_assert((*this).isolate_, (*this).old_data_); }
}

impl DisallowDeoptimization {
    pub unsafe fn Close(isolate: *mut Isolate, was_execution_allowed: bool) {
        Isolate::set_deoptimization_assert(isolate, was_execution_allowed);
    }

    pub unsafe fn ctor(this: *mut Self) { Self::ctor_Isolate_ptr(this, Isolate::Current()); }

    pub unsafe fn ctor_Isolate_ptr(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).old_data_ = Isolate::deoptimization_assert(isolate);
        Isolate::set_deoptimization_assert((*this).isolate_, false);
    }

    pub unsafe fn IsAllowed(isolate: *mut Isolate) -> bool { Isolate::deoptimization_assert(isolate) }

    pub unsafe fn Open(isolate: *mut Isolate, was_execution_allowed: *mut bool) {
        *was_execution_allowed = Isolate::deoptimization_assert(isolate);
        Isolate::set_deoptimization_assert(isolate, false);
    }

    pub unsafe fn dtor(this: *mut Self) { Isolate::set_deoptimization_assert((*this).isolate_, (*this).old_data_); }
}

impl DisallowExceptions {
    pub unsafe fn Close(isolate: *mut Isolate, was_execution_allowed: bool) {
        Isolate::set_no_exception_assert(isolate, was_execution_allowed);
    }

    pub unsafe fn ctor(this: *mut Self) { Self::ctor_Isolate_ptr(this, Isolate::Current()); }

    pub unsafe fn ctor_Isolate_ptr(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).old_data_ = Isolate::no_exception_assert(isolate);
        Isolate::set_no_exception_assert((*this).isolate_, false);
    }

    pub unsafe fn IsAllowed(isolate: *mut Isolate) -> bool { Isolate::no_exception_assert(isolate) }

    pub unsafe fn Open(isolate: *mut Isolate, was_execution_allowed: *mut bool) {
        *was_execution_allowed = Isolate::no_exception_assert(isolate);
        Isolate::set_no_exception_assert(isolate, false);
    }

    pub unsafe fn dtor(this: *mut Self) { Isolate::set_no_exception_assert((*this).isolate_, (*this).old_data_); }
}

impl DisallowJSObjectModification {
    pub unsafe fn Close(isolate: *mut Isolate, was_execution_allowed: bool) {
        Isolate::set_js_object_modification_assert(isolate, was_execution_allowed);
    }

    pub unsafe fn ctor(this: *mut Self) { Self::ctor_Isolate_ptr(this, Isolate::Current()); }

    pub unsafe fn ctor_Isolate_ptr(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).old_data_ = Isolate::js_object_modification_assert(isolate);
        Isolate::set_js_object_modification_assert((*this).isolate_, false);
    }

    pub unsafe fn IsAllowed(isolate: *mut Isolate) -> bool { Isolate::js_object_modification_assert(isolate) }

    pub unsafe fn Open(isolate: *mut Isolate, was_execution_allowed: *mut bool) {
        *was_execution_allowed = Isolate::js_object_modification_assert(isolate);
        Isolate::set_js_object_modification_assert(isolate, false);
    }

    pub unsafe fn dtor(this: *mut Self) {
        Isolate::set_js_object_modification_assert((*this).isolate_, (*this).old_data_);
    }
}

impl DisallowJavascriptExecution {
    pub unsafe fn Close(isolate: *mut Isolate, was_execution_allowed: bool) {
        Isolate::set_javascript_execution_assert(isolate, was_execution_allowed);
    }

    pub unsafe fn ctor(this: *mut Self) { Self::ctor_Isolate_ptr(this, Isolate::Current()); }

    pub unsafe fn ctor_Isolate_ptr(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).old_data_ = Isolate::javascript_execution_assert(isolate);
        Isolate::set_javascript_execution_assert((*this).isolate_, false);
    }

    pub unsafe fn IsAllowed(isolate: *mut Isolate) -> bool { Isolate::javascript_execution_assert(isolate) }

    pub unsafe fn Open(isolate: *mut Isolate, was_execution_allowed: *mut bool) {
        *was_execution_allowed = Isolate::javascript_execution_assert(isolate);
        Isolate::set_javascript_execution_assert(isolate, false);
    }

    pub unsafe fn dtor(this: *mut Self) {
        Isolate::set_javascript_execution_assert((*this).isolate_, (*this).old_data_);
    }
}

impl DisallowSideEffectsInInterruptHandler {
    pub unsafe fn Close(isolate: *mut Isolate, was_execution_allowed: bool) {
        Isolate::set_allow_side_effects_in_interrupt_handler(isolate, was_execution_allowed);
    }

    pub unsafe fn ctor(this: *mut Self) { Self::ctor_Isolate_ptr(this, Isolate::Current()); }

    pub unsafe fn ctor_Isolate_ptr(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).old_data_ = Isolate::allow_side_effects_in_interrupt_handler(isolate);
        Isolate::set_allow_side_effects_in_interrupt_handler((*this).isolate_, false);
    }

    pub unsafe fn IsAllowed(isolate: *mut Isolate) -> bool { Isolate::allow_side_effects_in_interrupt_handler(isolate) }

    pub unsafe fn Open(isolate: *mut Isolate, was_execution_allowed: *mut bool) {
        *was_execution_allowed = Isolate::allow_side_effects_in_interrupt_handler(isolate);
        Isolate::set_allow_side_effects_in_interrupt_handler(isolate, false);
    }

    pub unsafe fn dtor(this: *mut Self) {
        Isolate::set_allow_side_effects_in_interrupt_handler((*this).isolate_, (*this).old_data_);
    }
}

impl DumpOnJavascriptExecution {
    pub unsafe fn Close(isolate: *mut Isolate, was_execution_allowed: bool) {
        Isolate::set_javascript_execution_dump(isolate, was_execution_allowed);
    }

    pub unsafe fn ctor(this: *mut Self) { Self::ctor_Isolate_ptr(this, Isolate::Current()); }

    pub unsafe fn ctor_Isolate_ptr(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).old_data_ = Isolate::javascript_execution_dump(isolate);
        Isolate::set_javascript_execution_dump((*this).isolate_, false);
    }

    pub unsafe fn IsAllowed(isolate: *mut Isolate) -> bool { Isolate::javascript_execution_dump(isolate) }

    pub unsafe fn Open(isolate: *mut Isolate, was_execution_allowed: *mut bool) {
        *was_execution_allowed = Isolate::javascript_execution_dump(isolate);
        Isolate::set_javascript_execution_dump(isolate, false);
    }

    pub unsafe fn dtor(this: *mut Self) { Isolate::set_javascript_execution_dump((*this).isolate_, (*this).old_data_); }
}

impl ThrowOnJavascriptExecution {
    pub unsafe fn Close(isolate: *mut Isolate, was_execution_allowed: bool) {
        Isolate::set_javascript_execution_throws(isolate, was_execution_allowed);
    }

    pub unsafe fn IsAllowed(isolate: *mut Isolate) -> bool { Isolate::javascript_execution_throws(isolate) }

    pub unsafe fn Open(isolate: *mut Isolate, was_execution_allowed: *mut bool) {
        *was_execution_allowed = Isolate::javascript_execution_throws(isolate);
        Isolate::set_javascript_execution_throws(isolate, false);
    }

    pub unsafe fn ctor(this: *mut Self) { Self::ctor_Isolate_ptr(this, Isolate::Current()); }

    pub unsafe fn ctor_Isolate_ptr(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).old_data_ = Isolate::javascript_execution_throws(isolate);
        Isolate::set_javascript_execution_throws((*this).isolate_, false);
    }

    pub unsafe fn dtor(this: *mut Self) {
        Isolate::set_javascript_execution_throws((*this).isolate_, (*this).old_data_);
    }
}

pub type PerThreadAssertType = u32;
/// Dummy type for indicating a valid PerThreadAsserts data. This is
/// represented by an always-on bit, and is cleared when a scope's saved data
/// is zeroed -- it should never be set or cleared on the actual per-thread
/// data by a scope.
pub const ASSERT_TYPE_IS_VALID_MARKER: PerThreadAssertType = 0;
pub const SAFEPOINTS_ASSERT: PerThreadAssertType = 1;
pub const HEAP_ALLOCATION_ASSERT: PerThreadAssertType = 2;
pub const HANDLE_ALLOCATION_ASSERT: PerThreadAssertType = 3;
pub const HANDLE_DEREFERENCE_ASSERT: PerThreadAssertType = 4;
pub const HANDLE_USAGE_ON_ALL_THREADS_ASSERT: PerThreadAssertType = 5;
pub const CODE_DEPENDENCY_CHANGE_ASSERT: PerThreadAssertType = 6;
pub const CODE_ALLOCATION_ASSERT: PerThreadAssertType = 7;
/// Dummy type for disabling GC mole.
pub const GC_MOLE: PerThreadAssertType = 8;
pub const POSITION_INFO_SLOW_ASSERT: PerThreadAssertType = 9;

/// Empty assert scope, used for debug-only scopes in release mode so that
/// the release-enabled PerThreadAssertScope is always an alias for, or a
/// subclass of PerThreadAssertScopeDebugOnly, and can be used in place of it.
/// This class is also templated so that it still has distinct instances for each
/// debug scope -- this is necessary for GCMole to be able to recognise
/// DisableGCMole scopes as distinct from other assert scopes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_PerThreadAssertScopeEmpty_b2a27<const kAllow: bool, const kTypes0: u32> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_PerThreadAssertScopeEmpty_4cc17<const kAllow: bool> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_PerThreadAssertScopeEmpty_a2f5d<const kAllow: bool> {
    pub _empty: u8,
}

impl<const kAllow: bool, const kTypes0: u32> internal_PerThreadAssertScopeEmpty_b2a27<kAllow, kTypes0> {
    /// Define a constructor to avoid unused variable warnings.
    /// NOLINTNEXTLINE
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl<const kAllow: bool> internal_PerThreadAssertScopeEmpty_4cc17<kAllow> {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl<const kAllow: bool> internal_PerThreadAssertScopeEmpty_a2f5d<kAllow> {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_PerThreadAssertScope_989cf<const kAllow: bool, const kTypes0: u32> {
    pub old_data_: EnumSet<u32, u32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_PerThreadAssertScope_bb2a3<const kAllow: bool> {
    pub old_data_: EnumSet<u32, u32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_PerThreadAssertScope_83117<const kAllow: bool> {
    pub old_data_: EnumSet<u32, u32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowCompilation {
    pub isolate_: *mut Isolate,
    pub old_data_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowDeoptimization {
    pub isolate_: *mut Isolate,
    pub old_data_: bool,
}

impl rt::Destroy for AllowDeoptimization {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllowDeoptimization) { AllowDeoptimization::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowExceptions {
    pub isolate_: *mut Isolate,
    pub old_data_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowJSObjectModification {
    pub isolate_: *mut Isolate,
    pub old_data_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowJavascriptExecution {
    pub isolate_: *mut Isolate,
    pub old_data_: bool,
}

impl rt::Destroy for AllowJavascriptExecution {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllowJavascriptExecution) { AllowJavascriptExecution::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowSideEffectsInInterruptHandler {
    pub isolate_: *mut Isolate,
    pub old_data_: bool,
}

impl rt::Destroy for AllowSideEffectsInInterruptHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllowSideEffectsInInterruptHandler) { AllowSideEffectsInInterruptHandler::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoDumpOnJavascriptExecution {
    pub isolate_: *mut Isolate,
    pub old_data_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoThrowOnJavascriptExecution {
    pub isolate_: *mut Isolate,
    pub old_data_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowCompilation {
    pub isolate_: *mut Isolate,
    pub old_data_: bool,
}

impl rt::Destroy for DisallowCompilation {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisallowCompilation) { DisallowCompilation::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowDeoptimization {
    pub isolate_: *mut Isolate,
    pub old_data_: bool,
}

impl rt::Destroy for DisallowDeoptimization {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisallowDeoptimization) { DisallowDeoptimization::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowExceptions {
    pub isolate_: *mut Isolate,
    pub old_data_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowJSObjectModification {
    pub isolate_: *mut Isolate,
    pub old_data_: bool,
}

impl rt::Destroy for DisallowJSObjectModification {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisallowJSObjectModification) { DisallowJSObjectModification::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowJavascriptExecution {
    pub isolate_: *mut Isolate,
    pub old_data_: bool,
}

impl rt::Destroy for DisallowJavascriptExecution {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisallowJavascriptExecution) { DisallowJavascriptExecution::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowSideEffectsInInterruptHandler {
    pub isolate_: *mut Isolate,
    pub old_data_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DumpOnJavascriptExecution {
    pub isolate_: *mut Isolate,
    pub old_data_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowOnJavascriptExecution {
    pub isolate_: *mut Isolate,
    pub old_data_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowExceptionsDebugOnly {
    pub _empty: u8,
}

impl DisallowExceptionsDebugOnly {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self { Self { _empty: 0 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowJavascriptExecutionDebugOnly {
    pub _empty: u8,
}

impl DisallowJavascriptExecutionDebugOnly {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self { Self { _empty: 0 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowHeapAccessIf {
    pub maybe_disallow_: __Cr_optional_15d95<internal_PerThreadAssertScopeEmpty_4cc17<false>>,
}

impl DisallowHeapAccessIf {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, condition: bool) {
        (*this).maybe_disallow_ =
            __Cr_optional_15d95::<internal_PerThreadAssertScopeEmpty_4cc17<false>>::__Cr_new_0c043();
        if condition {
            __Cr_optional_15d95::<internal_PerThreadAssertScopeEmpty_4cc17<false>>::__Cr_emplace_0_467_c3ee2(
                &raw mut (*this).maybe_disallow_,
            );
        }
    }
}

/// Like MutexGuard but also asserts that no garbage collection happens while
/// we're holding the mutex.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoGarbageCollectionMutexGuard {
    pub guard_: LockGuard<Mutex>,
    pub mutex_: *mut Mutex,
    pub no_gc_: __Cr_optional_15d95<internal_PerThreadAssertScopeEmpty_a2f5d<false>>,
}

impl rt::Destroy for NoGarbageCollectionMutexGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut NoGarbageCollectionMutexGuard) { NoGarbageCollectionMutexGuard::dtor(this) }
}

impl NoGarbageCollectionMutexGuard {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LockGuard::<Mutex>::base_dtor_4ba6f(&raw mut (*this).guard_); }

    #[inline]
    pub unsafe fn new(mutex: *mut Mutex) -> Self {
        Self {
            guard_: LockGuard::<Mutex>::new(mutex),
            mutex_: mutex,
            no_gc_: __Cr_optional_15d95::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::new_in_place_t_0(in_place),
        }
    }

    #[inline]
    pub unsafe fn Unlock(this: *mut Self) {
        Mutex::Unlock((*this).mutex_);
        __Cr___optional_destruct_base_48189::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::reset(
            &raw mut (*this).no_gc_.base.base.base.base.base.base,
        );
    }

    #[inline]
    pub unsafe fn Lock(this: *mut Self) {
        Mutex::Lock((*this).mutex_);
        __Cr_optional_15d95::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::__Cr_emplace_0_467_6147a(
            &raw mut (*this).no_gc_,
        );
    }
}
