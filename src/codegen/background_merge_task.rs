// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/background-merge-task.h

use crate::lib::__memory::unique_ptr::unique_ptr_PersistentHandles;
use crate::lib::__vector::vector::{
    vector_Handle_ScopeInfo, vector_Handle_SharedFunctionInfo, vector_NewCompiledDataForCachedSfi,
};
use crate::lib::unordered_set::unordered_set_i32;
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;

/// Contains data transferred between threads for background merging between a
/// newly compiled or deserialized script and an existing script from the Isolate
/// compilation cache.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundMergeTask {
    pub persistent_handles_: unique_ptr_PersistentHandles,
    // Data from main thread:
    pub cached_script_: MaybeHandle<Script>,
    // Data from background thread:
    /// The top-level SharedFunctionInfo from the cached script, if one existed,
    /// just to keep it alive.
    pub toplevel_sfi_from_cached_script_: MaybeHandle<SharedFunctionInfo>,
    /// New SharedFunctionInfos which are used because there was no corresponding
    /// SharedFunctionInfo in the cached script. The main thread must:
    /// 1. Check whether the cached script gained corresponding SharedFunctionInfos
    ///    for any of these, and if so, redo the merge.
    /// 2. Update the cached script's infos list to refer to these.
    pub used_new_sfis_: vector_Handle_SharedFunctionInfo,
    pub used_new_scope_infos_: vector_Handle_ScopeInfo,
    pub new_compiled_data_for_cached_sfis_: vector_NewCompiledDataForCachedSfi,
    pub sfis_without_scope_info_: unordered_set_i32,
    pub state_: BackgroundMergeTask_State,
}

impl rt::Destroy for BackgroundMergeTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut BackgroundMergeTask) { BackgroundMergeTask::dtor(this) }
}

impl BackgroundMergeTask {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).persistent_handles_ = unique_ptr_PersistentHandles::new_157();
        (*this).cached_script_ = MaybeHandle::<Script>::new();
        (*this).toplevel_sfi_from_cached_script_ = MaybeHandle::<SharedFunctionInfo>::new();
        (*this).used_new_sfis_ = vector_Handle_SharedFunctionInfo::new();
        (*this).used_new_scope_infos_ = vector_Handle_ScopeInfo::new();
        (*this).new_compiled_data_for_cached_sfis_ = vector_NewCompiledDataForCachedSfi::new();
        (*this).sfis_without_scope_info_ = unordered_set_i32::new();
        (*this).state_ = Self::kNotStarted;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_set_i32::__Cr_dtor_eee2f(&raw mut (*this).sfis_without_scope_info_);
        vector_NewCompiledDataForCachedSfi::__Cr_dtor_6810b(&raw mut (*this).new_compiled_data_for_cached_sfis_);
        vector_Handle_ScopeInfo::__Cr_dtor_6810b(&raw mut (*this).used_new_scope_infos_);
        vector_Handle_SharedFunctionInfo::__Cr_dtor_6810b(&raw mut (*this).used_new_sfis_);
        unique_ptr_PersistentHandles::__Cr_dtor_6d1e6(&raw mut (*this).persistent_handles_);
    }

    #[inline]
    pub unsafe fn HasPendingBackgroundWork(this: *const Self) -> bool { (*this).state_ == Self::kPendingBackgroundWork }

    #[inline]
    pub unsafe fn HasPendingForegroundWork(this: *const Self) -> bool { (*this).state_ == Self::kPendingForegroundWork }
}

/// SharedFunctionInfos from the cached script which were not compiled, with
/// the corresponding new SharedFunctionInfo. If the SharedFunctionInfo from
/// the cached script is still uncompiled when finishing, the main thread must
/// copy all fields from the new SharedFunctionInfo to the SharedFunctionInfo
/// from the cached script.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundMergeTask_NewCompiledDataForCachedSfi {
    pub cached_sfi: Handle<SharedFunctionInfo>,
    pub new_sfi: Handle<SharedFunctionInfo>,
}

pub type BackgroundMergeTask_State = u32;
impl BackgroundMergeTask {
    pub const kNotStarted: BackgroundMergeTask_State = 0;
    pub const kPendingBackgroundWork: BackgroundMergeTask_State = 1;
    pub const kPendingForegroundWork: BackgroundMergeTask_State = 2;
    pub const kDone: BackgroundMergeTask_State = 3;
}
