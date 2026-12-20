// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/worker-thread.cc, src/libplatform/worker-thread.h
// What libv8.so has in another form than src/libplatform/worker_thread.rs, or alone.

use super::*;
use crate::include::v8_platform::TaskVtable;

impl WorkerThread {
    /// Thread implementation.
    pub unsafe fn run(this: *mut Self) {
        loop {
            rt::scoped!(unique_ptr<Task, default_delete<Task>>, task = TaskQueue::get_next((*this).queue));
            if !task.to_bool() {
                break;
            }
            let object = task.arrow();
            ((**(object as *const *const TaskVtable)).run)(object);
        }
    }
}
