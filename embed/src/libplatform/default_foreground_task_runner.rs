// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/default-foreground-task-runner.cc, src/libplatform/default-foreground-task-runner.h
// What libv8.so has in another form than src/libplatform/default_foreground_task_runner.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultForegroundTaskRunnerVtable {
    pub idle_tasks_enabled: unsafe extern "C" fn(*mut DefaultForegroundTaskRunner) -> bool,
    pub non_nestable_tasks_enabled: unsafe extern "C" fn(*const DefaultForegroundTaskRunner) -> bool,
    pub non_nestable_delayed_tasks_enabled: unsafe extern "C" fn(*const DefaultForegroundTaskRunner) -> bool,
    pub destroy: unsafe extern "C" fn(*mut DefaultForegroundTaskRunner),
    pub delete: unsafe extern "C" fn(*mut DefaultForegroundTaskRunner),
    pub post_task_impl: unsafe extern "C" fn(*mut DefaultForegroundTaskRunner, usize, *const SourceLocation),
    pub post_non_nestable_task_impl:
        unsafe extern "C" fn(*mut DefaultForegroundTaskRunner, usize, *const SourceLocation),
    pub post_delayed_task_impl:
        unsafe extern "C" fn(*mut DefaultForegroundTaskRunner, usize, f64, *const SourceLocation),
    pub post_non_nestable_delayed_task_impl:
        unsafe extern "C" fn(*mut DefaultForegroundTaskRunner, usize, f64, *const SourceLocation),
    pub post_idle_task_impl: unsafe extern "C" fn(*mut DefaultForegroundTaskRunner, usize, *const SourceLocation),
}

unsafe extern "C" fn default_foreground_task_runner_vtable_idle_tasks_enabled(
    p0: *mut DefaultForegroundTaskRunner,
) -> bool {
    DefaultForegroundTaskRunner::idle_tasks_enabled(p0)
}

unsafe extern "C" fn default_foreground_task_runner_vtable_non_nestable_tasks_enabled(
    p0: *const DefaultForegroundTaskRunner,
) -> bool {
    DefaultForegroundTaskRunner::non_nestable_tasks_enabled(p0)
}

unsafe extern "C" fn default_foreground_task_runner_vtable_non_nestable_delayed_tasks_enabled(
    p0: *const DefaultForegroundTaskRunner,
) -> bool {
    DefaultForegroundTaskRunner::non_nestable_delayed_tasks_enabled(p0)
}

unsafe extern "C" fn default_foreground_task_runner_vtable_destroy(p0: *mut DefaultForegroundTaskRunner) {
    DefaultForegroundTaskRunner::destroy(p0)
}

unsafe extern "C" fn default_foreground_task_runner_vtable_delete(p0: *mut DefaultForegroundTaskRunner) {
    DefaultForegroundTaskRunner::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn default_foreground_task_runner_vtable_post_task_impl(
    p0: *mut DefaultForegroundTaskRunner,
    p1: usize,
    p2: *const SourceLocation,
) {
    DefaultForegroundTaskRunner::post_task_impl(p0, rt::same_bytes(p1), p2)
}

unsafe extern "C" fn default_foreground_task_runner_vtable_post_non_nestable_task_impl(
    p0: *mut DefaultForegroundTaskRunner,
    p1: usize,
    p2: *const SourceLocation,
) {
    DefaultForegroundTaskRunner::post_non_nestable_task_impl(p0, rt::same_bytes(p1), p2)
}

unsafe extern "C" fn default_foreground_task_runner_vtable_post_delayed_task_impl(
    p0: *mut DefaultForegroundTaskRunner,
    p1: usize,
    p2: f64,
    p3: *const SourceLocation,
) {
    DefaultForegroundTaskRunner::post_delayed_task_impl(p0, rt::same_bytes(p1), p2, p3)
}

unsafe extern "C" fn default_foreground_task_runner_vtable_post_non_nestable_delayed_task_impl(
    p0: *mut DefaultForegroundTaskRunner,
    p1: usize,
    p2: f64,
    p3: *const SourceLocation,
) {
    DefaultForegroundTaskRunner::post_non_nestable_delayed_task_impl(p0, rt::same_bytes(p1), p2, p3)
}

unsafe extern "C" fn default_foreground_task_runner_vtable_post_idle_task_impl(
    p0: *mut DefaultForegroundTaskRunner,
    p1: usize,
    p2: *const SourceLocation,
) {
    DefaultForegroundTaskRunner::post_idle_task_impl(p0, rt::same_bytes(p1), p2)
}

pub static DEFAULT_FOREGROUND_TASK_RUNNER_VTABLE: rt::Const<(rt::VTable<DefaultForegroundTaskRunnerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DefaultForegroundTaskRunnerVtable {
            idle_tasks_enabled: default_foreground_task_runner_vtable_idle_tasks_enabled,
            non_nestable_tasks_enabled: default_foreground_task_runner_vtable_non_nestable_tasks_enabled,
            non_nestable_delayed_tasks_enabled:
                default_foreground_task_runner_vtable_non_nestable_delayed_tasks_enabled,
            destroy: default_foreground_task_runner_vtable_destroy,
            delete: default_foreground_task_runner_vtable_delete,
            post_task_impl: default_foreground_task_runner_vtable_post_task_impl,
            post_non_nestable_task_impl: default_foreground_task_runner_vtable_post_non_nestable_task_impl,
            post_delayed_task_impl: default_foreground_task_runner_vtable_post_delayed_task_impl,
            post_non_nestable_delayed_task_impl:
                default_foreground_task_runner_vtable_post_non_nestable_delayed_task_impl,
            post_idle_task_impl: default_foreground_task_runner_vtable_post_idle_task_impl,
        },
    },));
