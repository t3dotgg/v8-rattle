// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/libplatform/libplatform.h

pub type IdleTaskSupport = i32;
pub mod idle_task_support {
    pub const kDisabled: i32 = 0;
    pub const kEnabled: i32 = 1;
}

pub type InProcessStackDumping = i32;
pub mod in_process_stack_dumping {
    pub const kDisabled: i32 = 0;
    pub const kEnabled: i32 = 1;
}

pub type MessageLoopBehavior = bool;
pub mod message_loop_behavior {
    pub const kDoNotWait: bool = false;
    pub const kWaitForWork: bool = true;
}

pub type PriorityMode = bool;
pub mod priority_mode {
    pub const kDontApply: bool = false;
    pub const kApply: bool = true;
}
