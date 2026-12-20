// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/platform.h
// What libv8.so has in another form than include/cppgc/platform.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationSamplerVtable {
    pub destroy: unsafe extern "C" fn(*mut AllocationSampler),
    pub delete: unsafe extern "C" fn(*mut AllocationSampler),
    pub get_sample_interval: unsafe extern "C" fn(*const AllocationSampler) -> usize,
    pub on_allocated: unsafe extern "C" fn(*mut AllocationSampler, *mut rt::c_void, usize) -> bool,
    pub on_freed: unsafe extern "C" fn(*mut AllocationSampler, *mut rt::c_void),
    pub on_move: unsafe extern "C" fn(*mut AllocationSampler, *mut rt::c_void, *mut rt::c_void, usize) -> bool,
}

unsafe extern "C" fn allocation_sampler_vtable_destroy(p0: *mut AllocationSampler) { AllocationSampler::destroy(p0) }

unsafe extern "C" fn allocation_sampler_vtable_delete(p0: *mut AllocationSampler) {
    AllocationSampler::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn allocation_sampler_vtable_get_sample_interval(p0: *const AllocationSampler) -> usize {
    AllocationSampler::get_sample_interval(p0)
}

unsafe extern "C" fn allocation_sampler_vtable_on_allocated(
    p0: *mut AllocationSampler,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    rt::pure_virtual()
}

unsafe extern "C" fn allocation_sampler_vtable_on_freed(p0: *mut AllocationSampler, p1: *mut rt::c_void) {
    rt::pure_virtual()
}

unsafe extern "C" fn allocation_sampler_vtable_on_move(
    p0: *mut AllocationSampler,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
    p3: usize,
) -> bool {
    rt::pure_virtual()
}

pub static ALLOCATION_SAMPLER_VTABLE: rt::Const<(rt::VTable<AllocationSamplerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AllocationSamplerVtable {
            destroy: allocation_sampler_vtable_destroy,
            delete: allocation_sampler_vtable_delete,
            get_sample_interval: allocation_sampler_vtable_get_sample_interval,
            on_allocated: allocation_sampler_vtable_on_allocated,
            on_freed: allocation_sampler_vtable_on_freed,
            on_move: allocation_sampler_vtable_on_move,
        },
    },));

pub unsafe fn platform_destroy_for_cxx(i0: usize) -> usize {
    Platform::destroy(i0 as *mut Platform);
    0
}

pub unsafe fn platform_destroy_delete_for_cxx(i0: usize) -> usize {
    Platform::destroy(i0 as *mut Platform);
    rt::operator_delete(i0 as *mut Platform as *mut rt::c_void);
    0
}

impl Platform {
    /// Foreground task runner that should be used by a Heap.
    #[inline]
    pub unsafe fn get_foreground_task_runner(this: *mut Self) -> shared_ptr<TaskRunner> {
        ((**(this as *const *const PlatformVtable)).get_foreground_task_runner_2)(
            this,
            TaskPriority::UserBlocking as u8,
        )
    }
}

pub unsafe fn platform_get_foreground_task_runner_for_cxx(i0: usize) -> [usize; 2] {
    let r = Platform::get_foreground_task_runner(i0 as *mut Platform);
    rt::c_words::<shared_ptr<TaskRunner>, 2>(r)
}

pub unsafe fn platform_get_foreground_task_runner_for_cxx_with_priority(i0: usize, i1: usize) -> [usize; 2] {
    let r = Platform::get_foreground_task_runner_with_priority(i0 as *mut Platform, TaskPriority::from_raw(i1 as u8));
    rt::c_words::<shared_ptr<TaskRunner>, 2>(r)
}

pub unsafe fn platform_post_job_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Platform::post_job(
        i0 as *mut Platform,
        TaskPriority::from_raw(i1 as u8),
        rt::from_c_words::<unique_ptr<JobTask, default_delete<JobTask>>, 1>([i2]),
    );
    let w_r = rt::c_words::<unique_ptr<JobHandle, default_delete<JobHandle>>, 1>(r);
    w_r[0]
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformVtable {
    pub destroy: unsafe extern "C" fn(*mut Platform),
    pub delete: unsafe extern "C" fn(*mut Platform),
    pub get_page_allocator: unsafe extern "C" fn(*mut Platform) -> *mut PageAllocator,
    pub monotonically_increasing_time: unsafe extern "C" fn(*mut Platform) -> f64,
    pub get_foreground_task_runner: unsafe extern "C" fn(*mut Platform) -> shared_ptr<TaskRunner>,
    pub get_foreground_task_runner_2: unsafe extern "C" fn(*mut Platform, u8) -> shared_ptr<TaskRunner>,
    pub post_job: unsafe extern "C" fn(*mut Platform, u8, usize) -> usize,
    pub get_tracing_controller: unsafe extern "C" fn(*mut Platform) -> *mut TracingController,
}

unsafe extern "C" fn platform_vtable_destroy(p0: *mut Platform) { Platform::destroy(p0) }

unsafe extern "C" fn platform_vtable_delete(p0: *mut Platform) {
    Platform::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn platform_vtable_get_page_allocator(p0: *mut Platform) -> *mut PageAllocator { rt::pure_virtual() }

unsafe extern "C" fn platform_vtable_monotonically_increasing_time(p0: *mut Platform) -> f64 { rt::pure_virtual() }

unsafe extern "C" fn platform_vtable_get_foreground_task_runner(p0: *mut Platform) -> shared_ptr<TaskRunner> {
    Platform::get_foreground_task_runner(p0)
}

unsafe extern "C" fn platform_vtable_get_foreground_task_runner_2(p0: *mut Platform, p1: u8) -> shared_ptr<TaskRunner> {
    Platform::get_foreground_task_runner_with_priority(p0, TaskPriority::from_raw(p1))
}

unsafe extern "C" fn platform_vtable_post_job(p0: *mut Platform, p1: u8, p2: usize) -> usize {
    rt::same_bytes(Platform::post_job(p0, TaskPriority::from_raw(p1), rt::same_bytes(p2)))
}

unsafe extern "C" fn platform_vtable_get_tracing_controller(p0: *mut Platform) -> *mut TracingController {
    Platform::get_tracing_controller(p0)
}

pub static PLATFORM_VTABLE: rt::Const<(rt::VTable<PlatformVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PlatformVtable {
        destroy: platform_vtable_destroy,
        delete: platform_vtable_delete,
        get_page_allocator: platform_vtable_get_page_allocator,
        monotonically_increasing_time: platform_vtable_monotonically_increasing_time,
        get_foreground_task_runner: platform_vtable_get_foreground_task_runner,
        get_foreground_task_runner_2: platform_vtable_get_foreground_task_runner_2,
        post_job: platform_vtable_post_job,
        get_tracing_controller: platform_vtable_get_tracing_controller,
    },
},));
