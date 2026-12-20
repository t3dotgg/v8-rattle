// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-regexp.cc
// What libv8.so has in another form than src/runtime/runtime_regexp.rs, or alone.

use super::*;

pub unsafe fn regexp_exec(
    isolate: *mut Isolate,
    regexp_data: DirectHandle<RegExpData>,
    subject: DirectHandle<String>,
    index: i32,
    result_offsets_vector: *mut i32,
    result_offsets_vector_length: u32,
) -> optional<i32> {
    // Due to the way the JS calls are constructed this must be less than the
    // length of a string, i.e. it is always a Smi.  We check anyway for security.
    check_le_2!(0, index, c"0 <= index");
    let _cmp = cmp_ge_impl_u32_2::<u32>(String::length(subject.arrow().arrow().arrow()), index);
    rt::check!(_cmp, v8_fatal, c"subject->length() >= index");
    StatsCounter::increment(Counters::regexp_entry_runtime(Isolate::counters(isolate)), 1);
    RegExp::exec_(isolate, regexp_data, subject, index, result_offsets_vector, result_offsets_vector_length)
}

pub unsafe fn experimental_oneshot_exec(
    isolate: *mut Isolate,
    regexp_data: DirectHandle<RegExpData>,
    subject: DirectHandle<String>,
    index: i32,
    result_offsets_vector: *mut i32,
    result_offsets_vector_length: u32,
) -> optional<i32> {
    let _cmp = cmp_ge_impl_u32_2::<u32>(
        result_offsets_vector_length,
        JSRegExp::registers_for_capture_count(RegExpData::capture_count(regexp_data.arrow().arrow().arrow())),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"result_offsets_vector_length >= JSRegExp::RegistersForCaptureCount(regexp_data->capture_count())"
    );
    // Due to the way the JS calls are constructed this must be less than the
    // length of a string, i.e. it is always a Smi.  We check anyway for security.
    check_le_2!(0, index, c"0 <= index");
    let _cmp = cmp_ge_impl_u32_2::<u32>(String::length(subject.arrow().arrow().arrow()), index);
    rt::check!(_cmp, v8_fatal, c"subject->length() >= index");
    StatsCounter::increment(Counters::regexp_entry_runtime(Isolate::counters(isolate)), 1);
    RegExp::experimental_oneshot_exec(
        isolate,
        regexp_data,
        subject,
        index,
        result_offsets_vector,
        result_offsets_vector_length,
    )
}
