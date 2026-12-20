// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/compiler.cc

use crate::lib::vector::FinalizeUnoptimizedCompilationDataList;
use crate::src::base::platform::time::TimeDelta;
use crate::src::codegen::compiler::{CompilationJobStatus, UnoptimizedCompilationJob, install_unoptimized_code};
use crate::src::codegen::unoptimized_compilation_info::UnoptimizedCompilationInfo;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::{LocalIsolate, MutexGuardIfOffThread};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::debug_objects::CoverageInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;

/// Finalize a single compilation job. This function can return
/// RETRY_ON_MAIN_THREAD if the job cannot be finalized off-thread, in which case
/// it should be safe to call it again on the main thread with the same job.
pub unsafe fn finalize_single_unoptimized_compilation_job_isolate(
    job: *mut UnoptimizedCompilationJob,
    shared_info: Handle<SharedFunctionInfo>,
    isolate: *mut Isolate,
    finalize_unoptimized_compilation_data_list: *mut FinalizeUnoptimizedCompilationDataList,
) -> CompilationJobStatus {
    let compilation_info = UnoptimizedCompilationJob::compilation_info(job);
    let status = UnoptimizedCompilationJob::finalize_job(job, DirectHandle::from_handle(shared_info), isolate);
    if matches!(status, CompilationJobStatus::SUCCEEDED) {
        install_unoptimized_code(compilation_info, DirectHandle::from_handle(shared_info), isolate);
        let mut coverage_info = MaybeHandle::<CoverageInfo>::new();
        if UnoptimizedCompilationInfo::has_coverage_info(compilation_info) {
            if !SharedFunctionInfo::has_coverage_info(
                shared_info.arrow().arrow(),
                Isolate::get_main_thread_isolate_unsafe(isolate),
            ) {
                coverage_info = MaybeHandle::<CoverageInfo>::from_handle(UnoptimizedCompilationInfo::coverage_info(
                    compilation_info,
                ));
            }
        }
        FinalizeUnoptimizedCompilationDataList::emplace_back_ref::<
            *mut *mut Isolate,
            *mut Handle<SharedFunctionInfo>,
            TimeDelta,
            TimeDelta,
            _,
            _,
            _,
            _,
            _,
            MaybeHandle<CoverageInfo>,
        >(
            finalize_unoptimized_compilation_data_list,
            isolate,
            shared_info,
            coverage_info,
            UnoptimizedCompilationJob::time_taken_to_execute(job),
            UnoptimizedCompilationJob::time_taken_to_finalize(job),
        );
    }
    // DCHECK_IMPLIES(status == CompilationJob::RETRY_ON_MAIN_THREAD, (std::is_same_v<IsolateT, LocalIsolate>));
    status
}

pub unsafe fn finalize_single_unoptimized_compilation_job_local_isolate(
    job: *mut UnoptimizedCompilationJob,
    shared_info: Handle<SharedFunctionInfo>,
    isolate: *mut LocalIsolate,
    finalize_unoptimized_compilation_data_list: *mut FinalizeUnoptimizedCompilationDataList,
) -> CompilationJobStatus {
    let compilation_info = UnoptimizedCompilationJob::compilation_info(job);
    let status =
        UnoptimizedCompilationJob::finalize_job_local_isolate(job, DirectHandle::from_handle(shared_info), isolate);
    if matches!(status, CompilationJobStatus::SUCCEEDED) {
        install_unoptimized_code(compilation_info, DirectHandle::from_handle(shared_info), isolate);
        let mut coverage_info = MaybeHandle::<CoverageInfo>::new();
        if UnoptimizedCompilationInfo::has_coverage_info(compilation_info) {
            rt::object!(
                mutex_guard =
                    MutexGuardIfOffThread::construct(LocalIsolate::shared_function_info_access(isolate), isolate)
            );
            if !SharedFunctionInfo::has_coverage_info(
                shared_info.arrow().arrow(),
                LocalIsolate::get_main_thread_isolate_unsafe(isolate),
            ) {
                coverage_info = MaybeHandle::<CoverageInfo>::from_handle(UnoptimizedCompilationInfo::coverage_info(
                    compilation_info,
                ));
            }
        }
        FinalizeUnoptimizedCompilationDataList::emplace_back_ref::<
            *mut *mut LocalIsolate,
            *mut Handle<SharedFunctionInfo>,
            TimeDelta,
            TimeDelta,
            _,
            _,
            _,
            _,
            _,
            MaybeHandle<CoverageInfo>,
        >(
            finalize_unoptimized_compilation_data_list,
            isolate,
            shared_info,
            coverage_info,
            UnoptimizedCompilationJob::time_taken_to_execute(job),
            UnoptimizedCompilationJob::time_taken_to_finalize(job),
        );
    }
    // DCHECK_IMPLIES(status == CompilationJob::RETRY_ON_MAIN_THREAD, (std::is_same_v<IsolateT, LocalIsolate>));
    status
}
