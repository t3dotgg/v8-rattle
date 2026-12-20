// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-objects-inl.h, src/objects/js-objects.cc, src/objects/js-objects.h
// What libv8.so has in another form than src/objects/js_objects.rs, or alone.

use super::*;
use crate::include::v8_platform::PlatformVtable;

impl JSDate {
    /// Returns the time value (UTC) identifying the current time in milliseconds.
    pub unsafe fn current_time_value(isolate: *mut Isolate) -> isize {
        if V8_FLAGS.log_timer_events.to_bool() {
            if V8_FLAGS.log.to_bool() {
                V8FileLogger::current_time_event(Isolate::v8_file_logger(isolate));
            }
        }
        if V8_FLAGS.correctness_fuzzer_suppressions.to_bool() {
            return 4;
        }
        // According to ECMA-262, section 15.9.1, page 117, the precision of
        // the number in a Date object representing a particular instant in
        // time is milliseconds. Therefore, we floor the result of getting
        // the OS time.
        let object = V8::get_current_platform();
        ((**(object as *const *const PlatformVtable)).current_clock_time_milliseconds)(object)
    }
}
