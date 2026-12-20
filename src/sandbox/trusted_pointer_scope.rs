// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/trusted-pointer-scope.cc, src/sandbox/trusted-pointer-scope.h

use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::common::assert_scope::DisallowJavascriptExecution;
use crate::src::execution::isolate::Isolate;
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;

/// A TrustedPointerPublishingScope is an optional facility for tracking
/// (multiple) newly created TrustedPointerTable entries, and having the
/// ability to neuter them afterwards, e.g. if their initialization as a
/// group failed in such a way that they should not be made accessible to
/// untrusted code (not even via existing in-sandbox corruption).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerPublishingScope {
    pub state: TrustedPointerPublishingScopeState,
    pub storage: TrustedPointerPublishingScopeStorage,
    pub singleton: *mut TrustedPointerTableEntry,
    pub isolate: *mut Isolate,
}

impl TrustedPointerPublishingScope {
    #[inline(always)]
    pub unsafe fn vector(
        &self,
    ) -> *mut *mut vector<*mut TrustedPointerTableEntry, allocator<*mut TrustedPointerTableEntry>> {
        &raw const self.singleton
            as *mut *mut vector<*mut TrustedPointerTableEntry, allocator<*mut TrustedPointerTableEntry>>
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TrustedPointerPublishingScopeState {
    InProgress,
    Success,
    Failure,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TrustedPointerPublishingScopeStorage {
    Empty,
    Singleton,
    Vector,
}

impl TrustedPointerPublishingScope {
    /// Decide whether the tracked pointers should be published or discarded.
    #[inline]
    pub unsafe fn mark_success(this: *mut Self) { (*this).state = TrustedPointerPublishingScopeState::Success; }

    #[inline]
    pub unsafe fn mark_failure(this: *mut Self) { (*this).state = TrustedPointerPublishingScopeState::Failure; }
}

impl rt::Destroy for TrustedPointerPublishingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut TrustedPointerPublishingScope) { TrustedPointerPublishingScope::destroy(this) }
}

/// Temporarily disables a TrustedPointerPublishingScope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisableTrustedPointerPublishingScope {
    pub isolate: *mut Isolate,
    pub saved: *mut TrustedPointerPublishingScope,
}

impl rt::Destroy for DisableTrustedPointerPublishingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisableTrustedPointerPublishingScope) {
        DisableTrustedPointerPublishingScope::destroy(this)
    }
}

impl TrustedPointerPublishingScope {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, no_js: *const DisallowJavascriptExecution) {
        (*this).state = TrustedPointerPublishingScopeState::InProgress;
        (*this).storage = TrustedPointerPublishingScopeStorage::Empty;
        (*this).singleton = std::ptr::null_mut::<TrustedPointerTableEntry>();
        (*this).isolate = isolate;
        // Nesting TrustedPointerPublishingScopes is not supported for now.
        Isolate::set_trusted_pointer_publishing_scope(isolate, this);
    }

    pub unsafe fn destroy(this: *mut Self) {
        if matches!((*this).state, TrustedPointerPublishingScopeState::Failure) {
            if matches!((*this).storage, TrustedPointerPublishingScopeStorage::Singleton) {
                TrustedPointerTableEntry::unpublish((*this).singleton);
            } else if matches!((*this).storage, TrustedPointerPublishingScopeStorage::Vector) {
                for entry in rt::values(
                    vector::<*mut TrustedPointerTableEntry, allocator<*mut TrustedPointerTableEntry>>::begin_mut(
                        *(*this).vector(),
                    )
                    .__i,
                    vector::<*mut TrustedPointerTableEntry, allocator<*mut TrustedPointerTableEntry>>::end_mut(
                        *(*this).vector(),
                    )
                    .__i,
                ) {
                    TrustedPointerTableEntry::unpublish(entry);
                }
            }
        } else {
            // If this DCHECK fails, you probably forgot to call {mark_success()}.
        }
        if matches!((*this).storage, TrustedPointerPublishingScopeStorage::Vector) {
            let p = *(*this).vector();
            if !p.is_null() {
                vector::<*mut TrustedPointerTableEntry, allocator<*mut TrustedPointerTableEntry>>::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
        }
        Isolate::set_trusted_pointer_publishing_scope((*this).isolate, std::ptr::null_mut::<Self>());
    }

    pub unsafe fn track_pointer(this: *mut Self, entry: *mut TrustedPointerTableEntry) {
        if matches!((*this).storage, TrustedPointerPublishingScopeStorage::Empty) {
            (*this).singleton = entry;
            (*this).storage = TrustedPointerPublishingScopeStorage::Singleton;
            return;
        }
        if matches!((*this).storage, TrustedPointerPublishingScopeStorage::Singleton) {
            let previous = (*this).singleton;
            *(*this).vector() = rt::new_at(
                rt::operator_new(size_of::<
                    vector<*mut TrustedPointerTableEntry, allocator<*mut TrustedPointerTableEntry>>,
                >())
                    as *mut vector<*mut TrustedPointerTableEntry, allocator<*mut TrustedPointerTableEntry>>,
                vector::<*mut TrustedPointerTableEntry, allocator<*mut TrustedPointerTableEntry>>::new(),
            );
            vector::<*mut TrustedPointerTableEntry, allocator<*mut TrustedPointerTableEntry>>::reserve(
                *(*this).vector(),
                4,
            );
            vector::<*mut TrustedPointerTableEntry, allocator<*mut TrustedPointerTableEntry>>::push_back_copy(
                *(*this).vector(),
                previous,
            );
            (*this).storage = TrustedPointerPublishingScopeStorage::Vector;
        }
        vector::<*mut TrustedPointerTableEntry, allocator<*mut TrustedPointerTableEntry>>::push_back_copy(
            *(*this).vector(),
            entry,
        );
    }
}

impl DisableTrustedPointerPublishingScope {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        (*this).saved = std::ptr::null_mut::<TrustedPointerPublishingScope>();
        (*this).saved = Isolate::trusted_pointer_publishing_scope(isolate);
        if !(*this).saved.is_null() {
            Isolate::set_trusted_pointer_publishing_scope(
                isolate,
                std::ptr::null_mut::<TrustedPointerPublishingScope>(),
            );
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).saved.is_null() {
            Isolate::set_trusted_pointer_publishing_scope((*this).isolate, (*this).saved);
        }
    }
}
