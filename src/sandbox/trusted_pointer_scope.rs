// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/trusted-pointer-scope.cc, src/sandbox/trusted-pointer-scope.h

use crate::lib::__vector::vector::vector_TrustedPointerTableEntry_ptr;
use crate::src::common::assert_scope::DisallowJavascriptExecution;
use crate::src::execution::isolate::Isolate;
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;

impl TrustedPointerPublishingScope {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, no_js: *const DisallowJavascriptExecution) {
        (*this).state_ = trusted_pointer_publishing_scope_state::kInProgress;
        (*this).storage_ = trusted_pointer_publishing_scope_storage::kEmpty;
        (*this).singleton_ = std::ptr::null_mut::<TrustedPointerTableEntry>();
        (*this).isolate_ = isolate;
        // Nesting TrustedPointerPublishingScopes is not supported for now.
        Isolate::set_trusted_pointer_publishing_scope(isolate, this);
    }

    pub unsafe fn dtor(this: *mut Self) {
        if (*this).state_ == trusted_pointer_publishing_scope_state::kFailure {
            if (*this).storage_ == trusted_pointer_publishing_scope_storage::kSingleton {
                TrustedPointerTableEntry::Unpublish((*this).singleton_);
            } else if (*this).storage_ == trusted_pointer_publishing_scope_storage::kVector {
                for entry in rt::values(
                    vector_TrustedPointerTableEntry_ptr::begin(*(*this).vector_()).__i_,
                    vector_TrustedPointerTableEntry_ptr::end(*(*this).vector_()).__i_,
                ) {
                    TrustedPointerTableEntry::Unpublish(entry);
                }
            }
        } else {
            // If this DCHECK fails, you probably forgot to call {MarkSuccess()}.
        }
        if (*this).storage_ == trusted_pointer_publishing_scope_storage::kVector {
            let p_1 = *(*this).vector_();
            if !p_1.is_null() {
                vector_TrustedPointerTableEntry_ptr::__Cr_dtor_6810b(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
        }
        Isolate::set_trusted_pointer_publishing_scope((*this).isolate_, std::ptr::null_mut::<Self>());
    }

    pub unsafe fn TrackPointer(this: *mut Self, entry: *mut TrustedPointerTableEntry) {
        if (*this).storage_ == trusted_pointer_publishing_scope_storage::kEmpty {
            (*this).singleton_ = entry;
            (*this).storage_ = trusted_pointer_publishing_scope_storage::kSingleton;
            return;
        }
        if (*this).storage_ == trusted_pointer_publishing_scope_storage::kSingleton {
            let previous = (*this).singleton_;
            *(*this).vector_() = rt::new_at(
                rt::operator_new(size_of::<vector_TrustedPointerTableEntry_ptr>())
                    as *mut vector_TrustedPointerTableEntry_ptr,
                vector_TrustedPointerTableEntry_ptr::new(),
            );
            vector_TrustedPointerTableEntry_ptr::__Cr_reserve_usize_4df19(*(*this).vector_(), 4);
            vector_TrustedPointerTableEntry_ptr::__Cr_push_back_T_7444b(*(*this).vector_(), previous);
            (*this).storage_ = trusted_pointer_publishing_scope_storage::kVector;
        }
        vector_TrustedPointerTableEntry_ptr::__Cr_push_back_T_7444b(*(*this).vector_(), entry);
    }
}

impl DisableTrustedPointerPublishingScope {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).saved_ = std::ptr::null_mut::<TrustedPointerPublishingScope>();
        (*this).saved_ = Isolate::trusted_pointer_publishing_scope(isolate);
        if !(*this).saved_.is_null() {
            Isolate::set_trusted_pointer_publishing_scope(
                isolate,
                std::ptr::null_mut::<TrustedPointerPublishingScope>(),
            );
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).saved_.is_null() {
            Isolate::set_trusted_pointer_publishing_scope((*this).isolate_, (*this).saved_);
        }
    }
}

/// A TrustedPointerPublishingScope is an optional facility for tracking
/// (multiple) newly created TrustedPointerTable entries, and having the
/// ability to neuter them afterwards, e.g. if their initialization as a
/// group failed in such a way that they should not be made accessible to
/// untrusted code (not even via existing in-sandbox corruption).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerPublishingScope {
    pub state_: TrustedPointerPublishingScope_State,
    pub storage_: TrustedPointerPublishingScope_Storage,
    pub singleton_: *mut TrustedPointerTableEntry,
    pub isolate_: *mut Isolate,
}

impl TrustedPointerPublishingScope {
    #[inline(always)]
    pub unsafe fn vector_(&self) -> *mut *mut vector_TrustedPointerTableEntry_ptr {
        (&raw const *self as *mut u8).add(8) as *mut *mut vector_TrustedPointerTableEntry_ptr
    }
}

impl rt::Destroy for TrustedPointerPublishingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut TrustedPointerPublishingScope) { TrustedPointerPublishingScope::dtor(this) }
}

impl TrustedPointerPublishingScope {
    /// Decide whether the tracked pointers should be published or discarded.
    #[inline]
    pub unsafe fn MarkSuccess(this: *mut Self) { (*this).state_ = trusted_pointer_publishing_scope_state::kSuccess; }

    #[inline]
    pub unsafe fn MarkFailure(this: *mut Self) { (*this).state_ = trusted_pointer_publishing_scope_state::kFailure; }
}

pub type TrustedPointerPublishingScope_State = u8;
pub mod trusted_pointer_publishing_scope_state {
    pub const kInProgress: u8 = 0;
    pub const kSuccess: u8 = 1;
    pub const kFailure: u8 = 2;
}

pub type TrustedPointerPublishingScope_Storage = u8;
pub mod trusted_pointer_publishing_scope_storage {
    pub const kEmpty: u8 = 0;
    pub const kSingleton: u8 = 1;
    pub const kVector: u8 = 2;
}

/// Temporarily disables a TrustedPointerPublishingScope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisableTrustedPointerPublishingScope {
    pub isolate_: *mut Isolate,
    pub saved_: *mut TrustedPointerPublishingScope,
}

impl rt::Destroy for DisableTrustedPointerPublishingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisableTrustedPointerPublishingScope) {
        DisableTrustedPointerPublishingScope::dtor(this)
    }
}
