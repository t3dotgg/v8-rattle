// Copyright 2013 the V8 project authors. All rights reserved.
// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/assert-scope.cc, src/common/assert-scope.h

use crate::lib::__utility::in_place::in_place;
use crate::src::base::enum_set::PerThreadAsserts;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::copies::lib::__optional::optional::{
    __optional_destruct_base_DisallowGarbageCollection_1, optional_DisallowGarbageCollection,
    optional_DisallowHeapAccess,
};
use crate::src::execution::isolate::Isolate;

// All asserts are allowed by default except for one, and the cleared bit is not
// set.
pub const kInitialValue: PerThreadAsserts = PerThreadAsserts { bits_: 0xffffffdf };

// The cleared value is the only one where ASSERT_TYPE_IS_VALID_MARKER is not
// set.
pub const kClearedValue: PerThreadAsserts = PerThreadAsserts { bits_: 0 };

// Thread-local storage for assert data. It has only what differs from
// kInitialValue, since a thread local of Rattle begins as zeros.
rt::thread_local! { pub static current_per_thread_assert_difference: u32; }

pub unsafe fn CurrentPerThreadAsserts() -> PerThreadAsserts {
    PerThreadAsserts::FromIntegral(*current_per_thread_assert_difference.p() ^ kInitialValue.ToIntegral())
}

pub unsafe fn SetCurrentPerThreadAsserts(asserts: PerThreadAsserts) {
    *current_per_thread_assert_difference.p() = asserts.ToIntegral() ^ kInitialValue.ToIntegral();
}

impl PerThreadAssertScope_0_7 {
    pub unsafe fn ctor(this: *mut Self) {
        _ = DisallowCodeAllocation::new();
        (*this).old_data_ = CurrentPerThreadAsserts();
        SetCurrentPerThreadAsserts((*this).old_data_.op_sub(PerThreadAsserts { bits_: 128 }));
    }
}

impl PerThreadAssertScope_0_6_4_3_2 {
    pub unsafe fn ctor(this: *mut Self) {
        _ = DisallowHeapAccess::new();
        (*this).old_data_ = CurrentPerThreadAsserts();
        SetCurrentPerThreadAsserts((*this).old_data_.op_sub(PerThreadAsserts { bits_: 92 }));
    }
}

impl PerThreadAssertScope_0_6 {
    pub unsafe fn ctor(this: *mut Self) {
        _ = DisallowCodeDependencyChange::new();
        (*this).old_data_ = CurrentPerThreadAsserts();
        SetCurrentPerThreadAsserts((*this).old_data_.op_sub(PerThreadAsserts { bits_: 64 }));
    }
}

impl PerThreadAssertScope_0_8 {
    pub unsafe fn ctor(this: *mut Self) {
        _ = DisableGCMole::new();
        (*this).old_data_ = CurrentPerThreadAsserts();
        SetCurrentPerThreadAsserts((*this).old_data_.op_sub(PerThreadAsserts { bits_: 256 }));
    }
}

impl PerThreadAssertScope_0_3 {
    pub unsafe fn ctor(this: *mut Self) {
        _ = DisallowHandleAllocation::new();
        (*this).old_data_ = CurrentPerThreadAsserts();
        SetCurrentPerThreadAsserts((*this).old_data_.op_sub(PerThreadAsserts { bits_: 8 }));
    }
}

impl PerThreadAssertScope_0_4 {
    pub unsafe fn ctor(this: *mut Self) {
        _ = DisallowHandleDereference::new();
        (*this).old_data_ = CurrentPerThreadAsserts();
        SetCurrentPerThreadAsserts((*this).old_data_.op_sub(PerThreadAsserts { bits_: 16 }));
    }
}

impl PerThreadAssertScope_0_2 {
    pub unsafe fn ctor(this: *mut Self) {
        _ = DisallowHeapAllocation::new();
        (*this).old_data_ = CurrentPerThreadAsserts();
        SetCurrentPerThreadAsserts((*this).old_data_.op_sub(PerThreadAsserts { bits_: 4 }));
    }
}

impl PerThreadAssertScope_0_9 {
    pub unsafe fn ctor(this: *mut Self) {
        _ = DisallowPositionInfoSlow::new();
        (*this).old_data_ = CurrentPerThreadAsserts();
        SetCurrentPerThreadAsserts((*this).old_data_.op_sub(PerThreadAsserts { bits_: 512 }));
    }
}

impl DisallowGarbageCollectionInRelease {
    pub unsafe fn ctor(this: *mut Self) {
        _ = DisallowGarbageCollection::new();
        (*this).old_data_ = CurrentPerThreadAsserts();
        SetCurrentPerThreadAsserts((*this).old_data_.op_sub(PerThreadAsserts { bits_: 6 }));
    }
}

impl PerThreadAssertScope_0_1 {
    pub unsafe fn ctor(this: *mut Self) {
        _ = DisallowSafepoints::new();
        (*this).old_data_ = CurrentPerThreadAsserts();
        SetCurrentPerThreadAsserts((*this).old_data_.op_sub(PerThreadAsserts { bits_: 2 }));
    }
}

impl PerThreadAssertScope_1_7 {
    pub unsafe fn ctor(this: *mut Self) {
        _ = AllowCodeAllocation::new();
        (*this).old_data_ = CurrentPerThreadAsserts();
        SetCurrentPerThreadAsserts((*this).old_data_.op_or(PerThreadAsserts { bits_: 128 }));
    }
}

impl PerThreadAssertScope_1_6_4_3_2 {
    pub unsafe fn ctor(this: *mut Self) {
        _ = AllowHeapAccess::new();
        (*this).old_data_ = CurrentPerThreadAsserts();
        SetCurrentPerThreadAsserts((*this).old_data_.op_or(PerThreadAsserts { bits_: 92 }));
    }
}

impl PerThreadAssertScope_1_6 {
    pub unsafe fn ctor(this: *mut Self) {
        _ = AllowCodeDependencyChange::new();
        (*this).old_data_ = CurrentPerThreadAsserts();
        SetCurrentPerThreadAsserts((*this).old_data_.op_or(PerThreadAsserts { bits_: 64 }));
    }
}

impl PerThreadAssertScope_1_3 {
    pub unsafe fn ctor(this: *mut Self) {
        _ = AllowHandleAllocation::new();
        (*this).old_data_ = CurrentPerThreadAsserts();
        SetCurrentPerThreadAsserts((*this).old_data_.op_or(PerThreadAsserts { bits_: 8 }));
    }
}

impl PerThreadAssertScope_1_4 {
    pub unsafe fn ctor(this: *mut Self) {
        _ = AllowHandleDereference::new();
        (*this).old_data_ = CurrentPerThreadAsserts();
        SetCurrentPerThreadAsserts((*this).old_data_.op_or(PerThreadAsserts { bits_: 16 }));
    }
}

impl PerThreadAssertScope_1_5 {
    pub unsafe fn ctor(this: *mut Self) {
        _ = AllowHandleUsageOnAllThreads::new();
        (*this).old_data_ = CurrentPerThreadAsserts();
        SetCurrentPerThreadAsserts((*this).old_data_.op_or(PerThreadAsserts { bits_: 32 }));
    }
}

impl AllowHeapAllocationInRelease {
    pub unsafe fn ctor(this: *mut Self) {
        _ = AllowHeapAllocation::new();
        (*this).old_data_ = CurrentPerThreadAsserts();
        SetCurrentPerThreadAsserts((*this).old_data_.op_or(PerThreadAsserts { bits_: 4 }));
    }
}

impl PerThreadAssertScope_1_9 {
    pub unsafe fn ctor(this: *mut Self) {
        _ = AllowPositionInfoSlow::new();
        (*this).old_data_ = CurrentPerThreadAsserts();
        SetCurrentPerThreadAsserts((*this).old_data_.op_or(PerThreadAsserts { bits_: 512 }));
    }
}

impl AllowGarbageCollectionInRelease {
    pub unsafe fn ctor(this: *mut Self) {
        _ = AllowGarbageCollection::new();
        (*this).old_data_ = CurrentPerThreadAsserts();
        SetCurrentPerThreadAsserts((*this).old_data_.op_or(PerThreadAsserts { bits_: 6 }));
    }
}

impl PerThreadAssertScope_1_1 {
    pub unsafe fn ctor(this: *mut Self) {
        _ = AllowSafepoints::new();
        (*this).old_data_ = CurrentPerThreadAsserts();
        SetCurrentPerThreadAsserts((*this).old_data_.op_or(PerThreadAsserts { bits_: 2 }));
    }
}

impl PerThreadAssertScope_0_7 {
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this); }
}

impl PerThreadAssertScope_0_6_4_3_2 {
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this); }
}

impl PerThreadAssertScope_0_6 {
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this); }
}

impl PerThreadAssertScope_0_8 {
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this); }
}

impl PerThreadAssertScope_0_3 {
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this); }
}

impl PerThreadAssertScope_0_4 {
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this); }
}

impl PerThreadAssertScope_0_2 {
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this); }
}

impl PerThreadAssertScope_0_9 {
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this); }
}

impl DisallowGarbageCollectionInRelease {
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this); }
}

impl PerThreadAssertScope_0_1 {
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this); }
}

impl PerThreadAssertScope_1_7 {
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this); }
}

impl PerThreadAssertScope_1_6_4_3_2 {
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this); }
}

impl PerThreadAssertScope_1_6 {
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this); }
}

impl PerThreadAssertScope_1_3 {
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this); }
}

impl PerThreadAssertScope_1_4 {
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this); }
}

impl PerThreadAssertScope_1_5 {
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this); }
}

impl AllowHeapAllocationInRelease {
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this); }
}

impl PerThreadAssertScope_1_9 {
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this); }
}

impl AllowGarbageCollectionInRelease {
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this); }
}

impl PerThreadAssertScope_1_1 {
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this); }
}

impl PerThreadAssertScope_0_7 {
    pub unsafe fn Release(this: *mut Self) {
        if (*this).old_data_.op_eq(kClearedValue) {
            return;
        }
        SetCurrentPerThreadAsserts((*this).old_data_);
        (*this).old_data_ = kClearedValue;
    }
}

impl PerThreadAssertScope_0_6_4_3_2 {
    pub unsafe fn Release(this: *mut Self) {
        if (*this).old_data_.op_eq(kClearedValue) {
            return;
        }
        SetCurrentPerThreadAsserts((*this).old_data_);
        (*this).old_data_ = kClearedValue;
    }
}

impl PerThreadAssertScope_0_6 {
    pub unsafe fn Release(this: *mut Self) {
        if (*this).old_data_.op_eq(kClearedValue) {
            return;
        }
        SetCurrentPerThreadAsserts((*this).old_data_);
        (*this).old_data_ = kClearedValue;
    }
}

impl PerThreadAssertScope_0_8 {
    pub unsafe fn Release(this: *mut Self) {
        if (*this).old_data_.op_eq(kClearedValue) {
            return;
        }
        SetCurrentPerThreadAsserts((*this).old_data_);
        (*this).old_data_ = kClearedValue;
    }
}

impl PerThreadAssertScope_0_3 {
    pub unsafe fn Release(this: *mut Self) {
        if (*this).old_data_.op_eq(kClearedValue) {
            return;
        }
        SetCurrentPerThreadAsserts((*this).old_data_);
        (*this).old_data_ = kClearedValue;
    }
}

impl PerThreadAssertScope_0_4 {
    pub unsafe fn Release(this: *mut Self) {
        if (*this).old_data_.op_eq(kClearedValue) {
            return;
        }
        SetCurrentPerThreadAsserts((*this).old_data_);
        (*this).old_data_ = kClearedValue;
    }
}

impl PerThreadAssertScope_0_2 {
    pub unsafe fn Release(this: *mut Self) {
        if (*this).old_data_.op_eq(kClearedValue) {
            return;
        }
        SetCurrentPerThreadAsserts((*this).old_data_);
        (*this).old_data_ = kClearedValue;
    }
}

impl PerThreadAssertScope_0_9 {
    pub unsafe fn Release(this: *mut Self) {
        if (*this).old_data_.op_eq(kClearedValue) {
            return;
        }
        SetCurrentPerThreadAsserts((*this).old_data_);
        (*this).old_data_ = kClearedValue;
    }
}

impl DisallowGarbageCollectionInRelease {
    pub unsafe fn Release(this: *mut Self) {
        if (*this).old_data_.op_eq(kClearedValue) {
            return;
        }
        SetCurrentPerThreadAsserts((*this).old_data_);
        (*this).old_data_ = kClearedValue;
    }
}

impl PerThreadAssertScope_0_1 {
    pub unsafe fn Release(this: *mut Self) {
        if (*this).old_data_.op_eq(kClearedValue) {
            return;
        }
        SetCurrentPerThreadAsserts((*this).old_data_);
        (*this).old_data_ = kClearedValue;
    }
}

impl PerThreadAssertScope_1_7 {
    pub unsafe fn Release(this: *mut Self) {
        if (*this).old_data_.op_eq(kClearedValue) {
            return;
        }
        SetCurrentPerThreadAsserts((*this).old_data_);
        (*this).old_data_ = kClearedValue;
    }
}

impl PerThreadAssertScope_1_6_4_3_2 {
    pub unsafe fn Release(this: *mut Self) {
        if (*this).old_data_.op_eq(kClearedValue) {
            return;
        }
        SetCurrentPerThreadAsserts((*this).old_data_);
        (*this).old_data_ = kClearedValue;
    }
}

impl PerThreadAssertScope_1_6 {
    pub unsafe fn Release(this: *mut Self) {
        if (*this).old_data_.op_eq(kClearedValue) {
            return;
        }
        SetCurrentPerThreadAsserts((*this).old_data_);
        (*this).old_data_ = kClearedValue;
    }
}

impl PerThreadAssertScope_1_3 {
    pub unsafe fn Release(this: *mut Self) {
        if (*this).old_data_.op_eq(kClearedValue) {
            return;
        }
        SetCurrentPerThreadAsserts((*this).old_data_);
        (*this).old_data_ = kClearedValue;
    }
}

impl PerThreadAssertScope_1_4 {
    pub unsafe fn Release(this: *mut Self) {
        if (*this).old_data_.op_eq(kClearedValue) {
            return;
        }
        SetCurrentPerThreadAsserts((*this).old_data_);
        (*this).old_data_ = kClearedValue;
    }
}

impl PerThreadAssertScope_1_5 {
    pub unsafe fn Release(this: *mut Self) {
        if (*this).old_data_.op_eq(kClearedValue) {
            return;
        }
        SetCurrentPerThreadAsserts((*this).old_data_);
        (*this).old_data_ = kClearedValue;
    }
}

impl AllowHeapAllocationInRelease {
    pub unsafe fn Release(this: *mut Self) {
        if (*this).old_data_.op_eq(kClearedValue) {
            return;
        }
        SetCurrentPerThreadAsserts((*this).old_data_);
        (*this).old_data_ = kClearedValue;
    }
}

impl PerThreadAssertScope_1_9 {
    pub unsafe fn Release(this: *mut Self) {
        if (*this).old_data_.op_eq(kClearedValue) {
            return;
        }
        SetCurrentPerThreadAsserts((*this).old_data_);
        (*this).old_data_ = kClearedValue;
    }
}

impl AllowGarbageCollectionInRelease {
    pub unsafe fn Release(this: *mut Self) {
        if (*this).old_data_.op_eq(kClearedValue) {
            return;
        }
        SetCurrentPerThreadAsserts((*this).old_data_);
        (*this).old_data_ = kClearedValue;
    }
}

impl PerThreadAssertScope_1_1 {
    pub unsafe fn Release(this: *mut Self) {
        if (*this).old_data_.op_eq(kClearedValue) {
            return;
        }
        SetCurrentPerThreadAsserts((*this).old_data_);
        (*this).old_data_ = kClearedValue;
    }
}

impl PerThreadAssertScope_0_7 {
    // static
    pub unsafe fn IsAllowed() -> bool { CurrentPerThreadAsserts().contains_all(PerThreadAsserts { bits_: 128 }) }
}

impl PerThreadAssertScope_0_6_4_3_2 {
    pub unsafe fn IsAllowed() -> bool { CurrentPerThreadAsserts().contains_all(PerThreadAsserts { bits_: 92 }) }
}

impl PerThreadAssertScope_0_6 {
    pub unsafe fn IsAllowed() -> bool { CurrentPerThreadAsserts().contains_all(PerThreadAsserts { bits_: 64 }) }
}

impl PerThreadAssertScope_0_8 {
    pub unsafe fn IsAllowed() -> bool { CurrentPerThreadAsserts().contains_all(PerThreadAsserts { bits_: 256 }) }
}

impl PerThreadAssertScope_0_3 {
    pub unsafe fn IsAllowed() -> bool { CurrentPerThreadAsserts().contains_all(PerThreadAsserts { bits_: 8 }) }
}

impl PerThreadAssertScope_0_4 {
    pub unsafe fn IsAllowed() -> bool { CurrentPerThreadAsserts().contains_all(PerThreadAsserts { bits_: 16 }) }
}

impl PerThreadAssertScope_0_2 {
    pub unsafe fn IsAllowed() -> bool { CurrentPerThreadAsserts().contains_all(PerThreadAsserts { bits_: 4 }) }
}

impl PerThreadAssertScope_0_9 {
    pub unsafe fn IsAllowed() -> bool { CurrentPerThreadAsserts().contains_all(PerThreadAsserts { bits_: 512 }) }
}

impl DisallowGarbageCollectionInRelease {
    pub unsafe fn IsAllowed() -> bool { CurrentPerThreadAsserts().contains_all(PerThreadAsserts { bits_: 6 }) }
}

impl PerThreadAssertScope_0_1 {
    pub unsafe fn IsAllowed() -> bool { CurrentPerThreadAsserts().contains_all(PerThreadAsserts { bits_: 2 }) }
}

impl PerThreadAssertScope_1_7 {
    pub unsafe fn IsAllowed() -> bool { CurrentPerThreadAsserts().contains_all(PerThreadAsserts { bits_: 128 }) }
}

impl PerThreadAssertScope_1_6_4_3_2 {
    pub unsafe fn IsAllowed() -> bool { CurrentPerThreadAsserts().contains_all(PerThreadAsserts { bits_: 92 }) }
}

impl PerThreadAssertScope_1_6 {
    pub unsafe fn IsAllowed() -> bool { CurrentPerThreadAsserts().contains_all(PerThreadAsserts { bits_: 64 }) }
}

impl PerThreadAssertScope_1_3 {
    pub unsafe fn IsAllowed() -> bool { CurrentPerThreadAsserts().contains_all(PerThreadAsserts { bits_: 8 }) }
}

impl PerThreadAssertScope_1_4 {
    pub unsafe fn IsAllowed() -> bool { CurrentPerThreadAsserts().contains_all(PerThreadAsserts { bits_: 16 }) }
}

impl PerThreadAssertScope_1_5 {
    pub unsafe fn IsAllowed() -> bool { CurrentPerThreadAsserts().contains_all(PerThreadAsserts { bits_: 32 }) }
}

impl AllowHeapAllocationInRelease {
    pub unsafe fn IsAllowed() -> bool { CurrentPerThreadAsserts().contains_all(PerThreadAsserts { bits_: 4 }) }
}

impl PerThreadAssertScope_1_9 {
    pub unsafe fn IsAllowed() -> bool { CurrentPerThreadAsserts().contains_all(PerThreadAsserts { bits_: 512 }) }
}

impl AllowGarbageCollectionInRelease {
    pub unsafe fn IsAllowed() -> bool { CurrentPerThreadAsserts().contains_all(PerThreadAsserts { bits_: 6 }) }
}

impl PerThreadAssertScope_1_1 {
    pub unsafe fn IsAllowed() -> bool { CurrentPerThreadAsserts().contains_all(PerThreadAsserts { bits_: 2 }) }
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

// Empty assert scope, used for debug-only scopes in release mode so that
// the release-enabled PerThreadAssertScope is always an alias for, or a
// subclass of PerThreadAssertScopeDebugOnly, and can be used in place of it.
// This class is also templated so that it still has distinct instances for each
// debug scope -- this is necessary for GCMole to be able to recognise
// DisableGCMole scopes as distinct from other assert scopes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowCodeAllocation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowHeapAccess {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowCodeDependencyChange {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisableGCMole {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowHandleAllocation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowHandleDereference {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowHeapAllocation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowPositionInfoSlow {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowGarbageCollection {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowSafepoints {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowCodeAllocation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowHeapAccess {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowCodeDependencyChange {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowHandleAllocation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowHandleDereference {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowHandleUsageOnAllThreads {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowHeapAllocation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowPositionInfoSlow {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowGarbageCollection {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowSafepoints {
    pub _empty: u8,
}

impl DisallowCodeAllocation {
    // Define a constructor to avoid unused variable warnings.
    // NOLINTNEXTLINE
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl DisallowHeapAccess {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl DisallowCodeDependencyChange {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl DisableGCMole {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl DisallowHandleAllocation {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl DisallowHandleDereference {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl DisallowHeapAllocation {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl DisallowPositionInfoSlow {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl DisallowGarbageCollection {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl DisallowSafepoints {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl AllowCodeAllocation {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl AllowHeapAccess {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl AllowCodeDependencyChange {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl AllowHandleAllocation {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl AllowHandleDereference {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl AllowHandleUsageOnAllThreads {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl AllowHeapAllocation {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl AllowPositionInfoSlow {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl AllowGarbageCollection {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl AllowSafepoints {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerThreadAssertScope_0_7 {
    pub old_data_: PerThreadAsserts,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerThreadAssertScope_0_6_4_3_2 {
    pub old_data_: PerThreadAsserts,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerThreadAssertScope_0_6 {
    pub old_data_: PerThreadAsserts,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerThreadAssertScope_0_8 {
    pub old_data_: PerThreadAsserts,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerThreadAssertScope_0_3 {
    pub old_data_: PerThreadAsserts,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerThreadAssertScope_0_4 {
    pub old_data_: PerThreadAsserts,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerThreadAssertScope_0_2 {
    pub old_data_: PerThreadAsserts,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerThreadAssertScope_0_9 {
    pub old_data_: PerThreadAsserts,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowGarbageCollectionInRelease {
    pub old_data_: PerThreadAsserts,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerThreadAssertScope_0_1 {
    pub old_data_: PerThreadAsserts,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerThreadAssertScope_1_7 {
    pub old_data_: PerThreadAsserts,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerThreadAssertScope_1_6_4_3_2 {
    pub old_data_: PerThreadAsserts,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerThreadAssertScope_1_6 {
    pub old_data_: PerThreadAsserts,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerThreadAssertScope_1_3 {
    pub old_data_: PerThreadAsserts,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerThreadAssertScope_1_4 {
    pub old_data_: PerThreadAsserts,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerThreadAssertScope_1_5 {
    pub old_data_: PerThreadAsserts,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowHeapAllocationInRelease {
    pub old_data_: PerThreadAsserts,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerThreadAssertScope_1_9 {
    pub old_data_: PerThreadAsserts,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowGarbageCollectionInRelease {
    pub old_data_: PerThreadAsserts,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerThreadAssertScope_1_1 {
    pub old_data_: PerThreadAsserts,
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
    pub maybe_disallow_: optional_DisallowHeapAccess,
}

impl DisallowHeapAccessIf {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, condition: bool) {
        (*this).maybe_disallow_ = optional_DisallowHeapAccess::new();
        if condition {
            optional_DisallowHeapAccess::emplace_0(&raw mut (*this).maybe_disallow_);
        }
    }
}

// Like MutexGuard but also asserts that no garbage collection happens while
// we're holding the mutex.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoGarbageCollectionMutexGuard {
    pub guard_: MutexGuard,
    pub mutex_: *mut Mutex,
    pub no_gc_: optional_DisallowGarbageCollection,
}

impl rt::Destroy for NoGarbageCollectionMutexGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut NoGarbageCollectionMutexGuard) { NoGarbageCollectionMutexGuard::dtor(this) }
}

impl NoGarbageCollectionMutexGuard {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MutexGuard::dtor(&raw mut (*this).guard_); }

    #[inline]
    pub unsafe fn new(mutex: *mut Mutex) -> Self {
        Self {
            guard_: MutexGuard::new(mutex),
            mutex_: mutex,
            no_gc_: optional_DisallowGarbageCollection::new_in_place_t_0(in_place),
        }
    }

    #[inline]
    pub unsafe fn Unlock(this: *mut Self) {
        Mutex::Unlock((*this).mutex_);
        __optional_destruct_base_DisallowGarbageCollection_1::reset(
            &raw mut (*this).no_gc_.base.base.base.base.base.base,
        );
    }

    #[inline]
    pub unsafe fn Lock(this: *mut Self) {
        Mutex::Lock((*this).mutex_);
        optional_DisallowGarbageCollection::emplace_0(&raw mut (*this).no_gc_);
    }
}
