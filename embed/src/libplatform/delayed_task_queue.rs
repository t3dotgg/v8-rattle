// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/delayed-task-queue.cc, src/libplatform/delayed-task-queue.h
// What libv8.so has in another form than src/libplatform/delayed_task_queue.rs, or alone.

use super::*;

impl MaybeNextTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<Task, default_delete<Task>>::destroy_task(&raw mut (*this).task);
    }
}
