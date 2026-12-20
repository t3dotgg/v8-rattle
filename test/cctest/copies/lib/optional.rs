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
use crate::include::v8_exception::TryCatch;
use crate::include::v8_local_handle::Local;
use crate::lib::optional::{
    OptionalCopyAssignBaseFalse, OptionalMoveAssignBaseFalse, OptionalMoveBaseBackupIncumbentScope,
    OptionalMoveBaseEntrySourceLocation, OptionalMoveBaseTryCatch, OptionalStorageBaseBackupIncumbentScope,
    __optional_destruct_base, optional, optional_2,
};
use crate::lib::utility::{IN_PLACE, in_place_t};
use crate::src::profiler::heap_snapshot_generator::EntrySourceLocation;
use crate::test_::cctest::copies::lib::memory::__construct_at_backup_incumbent_scope;

#[inline]
pub unsafe fn eq(__v: *const usize, __x: *const optional<usize>) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return *__v == *optional::<usize>::deref(__x);
    }
    false
}

impl OptionalStorageBaseBackupIncumbentScope {
    #[inline]
    pub unsafe fn __construct_context(this: *mut Self, __args: Local<Context>) {
        __construct_at_backup_incumbent_scope(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl OptionalCopyAssignBaseFalse<EntrySourceLocation, OptionalMoveBaseEntrySourceLocation> {
    #[inline]
    pub unsafe fn with_in_place_t_entry_source_location(p1: in_place_t, p2: *const EntrySourceLocation) -> Self {
        Self {
            base: OptionalMoveBaseEntrySourceLocation::with_in_place_t_and__2(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalMoveAssignBaseFalse<EntrySourceLocation, OptionalMoveBaseEntrySourceLocation> {
    #[inline]
    pub unsafe fn with_in_place_t_entry_source_location(p1: in_place_t, p2: *const EntrySourceLocation) -> Self {
        Self { base: OptionalCopyAssignBaseFalse::<EntrySourceLocation, OptionalMoveBaseEntrySourceLocation>::with_in_place_t_entry_source_location(p1, p2), _of: std::marker::PhantomData }
    }
}

impl optional_2<EntrySourceLocation, OptionalMoveBaseEntrySourceLocation> {
    #[inline]
    pub unsafe fn from_v_entry_source_location(__v: *const EntrySourceLocation) -> Self {
        Self { base: OptionalMoveAssignBaseFalse::<EntrySourceLocation, OptionalMoveBaseEntrySourceLocation>::with_in_place_t_entry_source_location(IN_PLACE, __v), _of: std::marker::PhantomData }
    }
}

impl optional_2<BackupIncumbentScope, OptionalMoveBaseBackupIncumbentScope> {
    #[inline]
    pub unsafe fn emplace_context(this: *mut Self, __args: *mut Local<Context>) -> *mut BackupIncumbentScope {
        __optional_destruct_base::<BackupIncumbentScope>::reset(&raw mut (*this).base.base.base.base.base.base);
        OptionalStorageBaseBackupIncumbentScope::__construct_context(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        OptionalStorageBaseBackupIncumbentScope::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_2<BackupIncumbentScope, OptionalMoveBaseBackupIncumbentScope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<BackupIncumbentScope, OptionalMoveBaseBackupIncumbentScope>) {
        optional_2::<BackupIncumbentScope, OptionalMoveBaseBackupIncumbentScope>::destroy(this)
    }
}

impl rt::Destroy for optional_2<TryCatch, OptionalMoveBaseTryCatch> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<TryCatch, OptionalMoveBaseTryCatch>) {
        optional_2::<TryCatch, OptionalMoveBaseTryCatch>::destroy(this)
    }
}
