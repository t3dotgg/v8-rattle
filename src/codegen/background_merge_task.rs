// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/background-merge-task.h

use crate::lib::memory::UniquePtrPersistentHandles;
use crate::lib::unordered_set::UnorderedSetI32EqualTo;
use crate::lib::vector::{VectorNewCompiledDataForCachedSfi, VectorScopeInfo, VectorSharedFunctionInfoHandleAllocator};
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
    pub persistent_handles: UniquePtrPersistentHandles,
    // Data from main thread:
    pub cached_script: MaybeHandle<Script>,
    // Data from background thread:
    /// The top-level SharedFunctionInfo from the cached script, if one existed,
    /// just to keep it alive.
    pub toplevel_sfi_from_cached_script: MaybeHandle<SharedFunctionInfo>,
    /// New SharedFunctionInfos which are used because there was no corresponding
    /// SharedFunctionInfo in the cached script. The main thread must:
    /// 1. Check whether the cached script gained corresponding SharedFunctionInfos
    ///    for any of these, and if so, redo the merge.
    /// 2. Update the cached script's infos list to refer to these.
    pub used_new_sfis: VectorSharedFunctionInfoHandleAllocator,
    pub used_new_scope_infos: VectorScopeInfo,
    pub new_compiled_data_for_cached_sfis: VectorNewCompiledDataForCachedSfi,
    pub sfis_without_scope_info: UnorderedSetI32EqualTo,
    pub state: BackgroundMergeTaskState,
}

impl BackgroundMergeTask {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).persistent_handles = UniquePtrPersistentHandles::new();
        (*this).cached_script = MaybeHandle::<Script>::new();
        (*this).toplevel_sfi_from_cached_script = MaybeHandle::<SharedFunctionInfo>::new();
        (*this).used_new_sfis = VectorSharedFunctionInfoHandleAllocator::new();
        (*this).used_new_scope_infos = VectorScopeInfo::new();
        (*this).new_compiled_data_for_cached_sfis = VectorNewCompiledDataForCachedSfi::new();
        (*this).sfis_without_scope_info = UnorderedSetI32EqualTo::new();
        (*this).state = BackgroundMergeTaskState::NotStarted;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UnorderedSetI32EqualTo::destroy(&raw mut (*this).sfis_without_scope_info);
        VectorNewCompiledDataForCachedSfi::destroy(&raw mut (*this).new_compiled_data_for_cached_sfis);
        VectorScopeInfo::destroy(&raw mut (*this).used_new_scope_infos);
        VectorSharedFunctionInfoHandleAllocator::destroy(&raw mut (*this).used_new_sfis);
        UniquePtrPersistentHandles::destroy_2::<()>(&raw mut (*this).persistent_handles);
    }
}

/// SharedFunctionInfos from the cached script which were not compiled, with
/// the corresponding new SharedFunctionInfo. If the SharedFunctionInfo from
/// the cached script is still uncompiled when finishing, the main thread must
/// copy all fields from the new SharedFunctionInfo to the SharedFunctionInfo
/// from the cached script.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewCompiledDataForCachedSfi {
    pub cached_sfi: Handle<SharedFunctionInfo>,
    pub new_sfi: Handle<SharedFunctionInfo>,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BackgroundMergeTaskState {
    NotStarted,
    PendingBackgroundWork,
    PendingForegroundWork,
    Done,
}

impl BackgroundMergeTask {
    #[inline]
    pub unsafe fn has_pending_background_work(this: *const Self) -> bool {
        matches!((*this).state, BackgroundMergeTaskState::PendingBackgroundWork)
    }

    #[inline]
    pub unsafe fn has_pending_foreground_work(this: *const Self) -> bool {
        matches!((*this).state, BackgroundMergeTaskState::PendingForegroundWork)
    }
}

impl rt::Destroy for BackgroundMergeTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut BackgroundMergeTask) { BackgroundMergeTask::destroy(this) }
}
