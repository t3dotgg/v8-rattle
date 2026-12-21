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
use rt::{Place as _, Ptr, Text as _};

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
    pub singleton: Ptr<TrustedPointerTableEntry>,
    pub isolate: Ptr<Isolate>,
}

impl TrustedPointerPublishingScope {
    #[inline(always)]
    pub unsafe fn vector(
        &self,
    ) -> Ptr<Ptr<vector<Ptr<TrustedPointerTableEntry>, allocator<Ptr<TrustedPointerTableEntry>>>>> {
        Ptr::new(
            &raw const self.singleton
                as *mut Ptr<vector<Ptr<TrustedPointerTableEntry>, allocator<Ptr<TrustedPointerTableEntry>>>>,
        )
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
    pub unsafe fn mark_success(&self) { self.m().state = TrustedPointerPublishingScopeState::Success; }

    #[inline]
    pub unsafe fn mark_failure(&self) { self.m().state = TrustedPointerPublishingScopeState::Failure; }
}

impl rt::Destroy for TrustedPointerPublishingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut TrustedPointerPublishingScope) { TrustedPointerPublishingScope::destroy(&*this) }
}

/// Temporarily disables a TrustedPointerPublishingScope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisableTrustedPointerPublishingScope {
    pub isolate: Ptr<Isolate>,
    pub saved: Ptr<TrustedPointerPublishingScope>,
}

impl rt::Destroy for DisableTrustedPointerPublishingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisableTrustedPointerPublishingScope) {
        DisableTrustedPointerPublishingScope::destroy(&*this)
    }
}

impl TrustedPointerPublishingScope {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, no_js: Ptr<DisallowJavascriptExecution>) {
        self.m().state = TrustedPointerPublishingScopeState::InProgress;
        self.m().storage = TrustedPointerPublishingScopeStorage::Empty;
        self.m().singleton = Ptr::null();
        self.m().isolate = isolate;
        // Nesting TrustedPointerPublishingScopes is not supported for now.
        rt::dcheck!(isolate.trusted_pointer_publishing_scope().is_null());
        isolate.set_trusted_pointer_publishing_scope(self.p());
    }

    pub unsafe fn destroy(&self) {
        if matches!(self.state, TrustedPointerPublishingScopeState::Failure) {
            if matches!(self.storage, TrustedPointerPublishingScopeStorage::Singleton) {
                self.singleton.unpublish();
            } else if matches!(self.storage, TrustedPointerPublishingScopeStorage::Vector) {
                for entry in rt::values((*self.vector()).begin_mut().__i, (*self.vector()).end_mut().__i) {
                    entry.unpublish();
                }
            }
        } else {
            // If this DCHECK fails, you probably forgot to call {mark_success()}.
            rt::dcheck!(matches!(self.state, TrustedPointerPublishingScopeState::Success));
        }
        if matches!(self.storage, TrustedPointerPublishingScopeStorage::Vector) {
            let p = *self.vector();
            if !p.is_null() {
                p.destroy();
                rt::operator_delete(p.cast::<rt::c_void>());
            }
        }
        rt::dcheck!(self.p() == self.isolate.trusted_pointer_publishing_scope());
        self.isolate.set_trusted_pointer_publishing_scope(Ptr::null());
    }

    pub unsafe fn track_pointer(&self, entry: Ptr<TrustedPointerTableEntry>) {
        if matches!(self.storage, TrustedPointerPublishingScopeStorage::Empty) {
            self.m().singleton = entry;
            self.m().storage = TrustedPointerPublishingScopeStorage::Singleton;
            return;
        }
        if matches!(self.storage, TrustedPointerPublishingScopeStorage::Singleton) {
            let previous = self.singleton;
            *self.vector().m() = rt::new_at(
                rt::operator_new(size_of::<
                    vector<Ptr<TrustedPointerTableEntry>, allocator<Ptr<TrustedPointerTableEntry>>>,
                >())
                .cast::<vector<Ptr<TrustedPointerTableEntry>, allocator<Ptr<TrustedPointerTableEntry>>>>(),
                vector::<Ptr<TrustedPointerTableEntry>, allocator<Ptr<TrustedPointerTableEntry>>>::new(),
            );
            (*self.vector()).reserve(4);
            (*self.vector()).push_back_copy(previous);
            self.m().storage = TrustedPointerPublishingScopeStorage::Vector;
        }
        (*self.vector()).push_back_copy(entry);
    }
}

impl DisableTrustedPointerPublishingScope {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().saved = Ptr::null();
        self.m().saved = isolate.trusted_pointer_publishing_scope();
        if !self.saved.is_null() {
            isolate.set_trusted_pointer_publishing_scope(Ptr::null());
        }
    }

    pub unsafe fn destroy(&self) {
        if !self.saved.is_null() {
            self.isolate.set_trusted_pointer_publishing_scope(self.saved);
        }
    }
}
