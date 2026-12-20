//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/comparison.h, third_party/libc++/src/include/__optional/optional.h

use crate::include::v8_context::{BackupIncumbentScope, Context};
use crate::include::v8_local_handle::Local;
use crate::lib::optional::{
    OptionalBackupIncumbentScope, OptionalCopyAssignBaseEntrySourceLocation, OptionalEntrySourceLocation,
    OptionalMoveAssignBaseEntrySourceLocation, OptionalMoveBaseTrue, OptionalTryCatch, __optional_copy_base,
    __optional_destruct_base, __optional_storage_base, optional,
};
use crate::lib::utility::{IN_PLACE, in_place_t};
use crate::src::profiler::heap_snapshot_generator::EntrySourceLocation;
use crate::test_::cctest::copies::lib::memory::__construct_at;

#[inline]
pub unsafe fn eq(__v: *const usize, __x: *const optional<usize>) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return *__v == *optional::<usize>::deref(__x);
    }
    false
}

impl __optional_storage_base<BackupIncumbentScope, __optional_destruct_base<BackupIncumbentScope>> {
    #[inline]
    pub unsafe fn __construct_backup_incumbent_scope(this: *mut Self, __args: Local<Context>) {
        __construct_at(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl OptionalCopyAssignBaseEntrySourceLocation {
    #[inline]
    pub unsafe fn with_in_place_t_entry_source_location(p1: in_place_t, p2: *const EntrySourceLocation) -> Self {
        Self { base: OptionalMoveBaseTrue::<EntrySourceLocation, __optional_copy_base<EntrySourceLocation>>::with_in_place_t_and__3(p1, p2), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveAssignBaseEntrySourceLocation {
    #[inline]
    pub unsafe fn with_in_place_t_entry_source_location(p1: in_place_t, p2: *const EntrySourceLocation) -> Self {
        Self {
            base: OptionalCopyAssignBaseEntrySourceLocation::with_in_place_t_entry_source_location(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalEntrySourceLocation {
    #[inline]
    pub unsafe fn from_v_entry_source_location(__v: *const EntrySourceLocation) -> Self {
        Self {
            base: OptionalMoveAssignBaseEntrySourceLocation::with_in_place_t_entry_source_location(IN_PLACE, __v),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalBackupIncumbentScope {
    #[inline]
    pub unsafe fn emplace_context(this: *mut Self, __args: *mut Local<Context>) -> *mut BackupIncumbentScope {
        __optional_destruct_base::<BackupIncumbentScope>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<BackupIncumbentScope, __optional_destruct_base<BackupIncumbentScope>>::__construct_backup_incumbent_scope(&raw mut (*this).base.base.base.base.base, *__args);
        __optional_storage_base::<BackupIncumbentScope, __optional_destruct_base<BackupIncumbentScope>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}

impl rt::Destroy for OptionalBackupIncumbentScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalBackupIncumbentScope) { OptionalBackupIncumbentScope::destroy(this) }
}

impl rt::Destroy for OptionalTryCatch {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalTryCatch) { OptionalTryCatch::destroy(this) }
}
