// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-microtask.h

/// *
/// Policy for running microtasks:
///  - explicit: microtasks are invoked with the
///              Isolate::PerformMicrotaskCheckpoint() method;
///  - scoped: microtasks invocation is controlled by MicrotasksScope objects;
///  - auto: microtasks are invoked when the script call depth decrements
///          to zero.
pub type MicrotasksPolicy = i32;
pub mod microtasks_policy {
    pub const kExplicit: i32 = 0;
    pub const kScoped: i32 = 1;
    pub const kAuto: i32 = 2;
}
