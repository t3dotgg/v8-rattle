// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/allocation-tracker.cc, src/profiler/allocation-tracker.h
// What libv8.so has in another form than src/profiler/allocation_tracker.rs, or alone.

use super::*;

impl AllocationTrackerScriptData {
    pub unsafe fn construct(
        this: *mut Self,
        script: Tagged<script::Script>,
        isolate: *mut Isolate,
        tracker: *mut AllocationTracker,
        no_gc: *const DisallowGarbageCollection,
    ) {
        (*this).script = Global::new();
        (*this).script_id = script::Script::id(script.arrow());
        script::Script::get_line_ends(&raw mut (*this).line_ends, script.arrow(), no_gc);
        (*this).tracker = tracker;
        let script_direct_handle = DirectHandle::with_object(script, isolate);
        let local_script = to_api_handle::<Script>(DirectHandle::from_direct_handle_script(script_direct_handle));
        PersistentBase::reset_with_isolate(
            &raw mut (*this).script.base,
            isolate as *mut v8_isolate::Isolate,
            &raw const local_script,
        );
        PersistentBase::<Script>::set_weak_with_parameter(
            &raw mut (*this).script.base,
            this,
            Some(Self::handle_weak_script),
            WeakCallbackType::Parameter,
        );
    }
}
