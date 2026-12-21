// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/allocation-tracker.cc, src/profiler/allocation-tracker.h
// What libv8.so has in another form than src/profiler/allocation_tracker.rs, or alone.

use super::*;

impl AllocationTrackerScriptData {
    pub unsafe fn construct(
        &self,
        script: Tagged<script::Script>,
        isolate: Ptr<Isolate>,
        tracker: Ptr<AllocationTracker>,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) {
        self.m().script = Global::<Script>::new();
        self.m().script_id = script.id();
        script.get_line_ends(self.line_ends.p(), no_gc);
        self.m().tracker = tracker;
        let script_direct_handle = <DirectHandle<script::Script>>::with_object(script, isolate);
        let local_script = to_api_handle::<Script>(DirectHandle::from_direct_handle_script(script_direct_handle));
        self.script.reset_with_isolate(isolate.cast(), local_script.p());
        self.script.set_weak_with_parameter(
            self.p(),
            Some(Self::handle_weak_script_plain),
            WeakCallbackType::Parameter,
        );
    }
}
