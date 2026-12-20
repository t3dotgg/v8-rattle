// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/tracing/trace-object.cc
// What libv8.so has in another form than src/libplatform/tracing/trace_object.rs, or alone.

use super::*;

pub unsafe fn trace_object_initialize_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
    i5: usize,
    s0: usize,
    s1: usize,
    s2: usize,
    s3: usize,
    s4: usize,
    s5: usize,
    s6: usize,
    s7: usize,
    s8: usize,
) -> usize {
    TraceObject::initialize(
        i0 as *mut TraceObject,
        i1 as i8,
        i2 as *const u8,
        i3 as *const i8,
        i4 as *const i8,
        i5 as usize,
        s0 as usize,
        s1 as i32,
        s2 as *mut *const i8,
        s3 as *const u8,
        s4 as *const usize,
        s5 as *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
        s6 as u32,
        s7 as isize,
        s8 as isize,
    );
    0
}

impl TraceObject {
    pub unsafe fn initialize(
        this: *mut Self,
        phase: i8,
        category_enabled_flag: *const u8,
        name: *const i8,
        scope: *const i8,
        id: usize,
        bind_id: usize,
        num_args: i32,
        arg_names: *mut *const i8,
        arg_types: *const u8,
        arg_values: *const usize,
        arg_convertables: *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
        flags: u32,
        timestamp: isize,
        cpu_timestamp: isize,
    ) {
        (*this).pid = OS::get_current_process_id();
        (*this).tid = OS::get_current_thread_id();
        (*this).phase = phase;
        (*this).category_enabled_flag = category_enabled_flag;
        (*this).name = name;
        (*this).scope = scope;
        (*this).id = id;
        (*this).bind_id = bind_id;
        (*this).flags = flags;
        (*this).ts = timestamp;
        (*this).tts = cpu_timestamp;
        (*this).duration = 0;
        (*this).cpu_duration = 0;
        // Clamp num_args since it may have been set by a third-party library.
        (*this).num_args = if num_args > TRACE_MAX_NUM_ARGS { TRACE_MAX_NUM_ARGS } else { num_args };
        let mut i: i32 = 0;
        while i < (*this).num_args {
            *(&raw mut (*this).arg_names as *mut *const i8).offset(i as isize) = *arg_names.offset(i as isize);
            (*(&raw mut (*this).arg_values as *mut ArgValue).offset(i as isize)).as_uint =
                *arg_values.offset(i as isize);
            *(&raw mut (*this).arg_types as *mut u8).offset(i as isize) = *arg_types.offset(i as isize);
            if *arg_types.offset(i as isize) == 8 {
                unique_ptr::<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>::assign_move_convertable_to_trace_format((&raw mut (*this).arg_convertables as *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>).offset(i as isize), arg_convertables.offset(i as isize));
            }
            i += 1;
        }
        let copy = (flags & (1 << 0)) != 0;
        // Allocate a long string to fit all string copies.
        let mut alloc_size: usize = 0;
        if copy {
            alloc_size = alloc_size.wrapping_add(get_alloc_length(name).wrapping_add(get_alloc_length(scope)));
            let mut i: i32 = 0;
            while i < (*this).num_args {
                alloc_size = alloc_size
                    .wrapping_add(get_alloc_length(*(&raw mut (*this).arg_names as *mut *const i8).offset(i as isize)));
                if *(&raw mut (*this).arg_types as *mut u8).offset(i as isize) == 6 {
                    *(&raw mut (*this).arg_types as *mut u8).offset(i as isize) = 7;
                }
                i += 1;
            }
        }
        let mut arg_is_copy = rt::room!([bool; TRACE_MAX_NUM_ARGS as usize]);
        for i in 0..(*this).num_args {
            // We only take a copy of arg_vals if they are of type COPY_STRING.
            *(&raw mut arg_is_copy as *mut bool).offset(i as isize) =
                *(&raw mut (*this).arg_types as *mut u8).offset(i as isize) == 7;
            if *(&raw mut arg_is_copy as *mut bool).offset(i as isize) {
                alloc_size = alloc_size.wrapping_add(get_alloc_length(
                    *(*(&raw mut (*this).arg_values as *mut ArgValue).offset(i as isize)).as_string(),
                ));
            }
        }
        if alloc_size != 0 {
            // Since TraceObject can be initialized multiple times, we might need
            // to free old memory.
            if !(*this).parameter_copy_storage.is_null() {
                rt::operator_delete_array((*this).parameter_copy_storage as *mut rt::c_void);
            }
            (*this).parameter_copy_storage = rt::operator_new_array(rt::array_size::<i8>(alloc_size, 0)) as *mut i8;
            let mut ptr = (*this).parameter_copy_storage;
            if copy {
                copy_trace_object_parameter(&raw mut ptr, &raw mut (*this).name);
                copy_trace_object_parameter(&raw mut ptr, &raw mut (*this).scope);
                let mut i: i32 = 0;
                while i < (*this).num_args {
                    copy_trace_object_parameter(
                        &raw mut ptr,
                        (&raw mut (*this).arg_names as *mut *const i8).offset(i as isize),
                    );
                    i += 1;
                }
            }
            let mut i: i32 = 0;
            while i < (*this).num_args {
                if *(&raw mut arg_is_copy as *mut bool).offset(i as isize) {
                    copy_trace_object_parameter(
                        &raw mut ptr,
                        (*(&raw mut (*this).arg_values as *mut ArgValue).offset(i as isize)).as_string(),
                    );
                }
                i += 1;
            }
        }
    }
}

pub unsafe fn trace_object_destroy_for_cxx(i0: usize) -> usize {
    TraceObject::destroy(i0 as *mut TraceObject);
    0
}

pub unsafe fn trace_object_update_duration_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    TraceObject::update_duration(i0 as *mut TraceObject, i1 as isize, i2 as isize);
    0
}

pub unsafe fn trace_object_initialize_for_testing_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
    i5: usize,
    s: usize,
) -> usize {
    TraceObject::initialize_for_testing(
        i0 as *mut TraceObject,
        i1 as i8,
        i2 as *const u8,
        i3 as *const i8,
        i4 as *const i8,
        i5 as usize,
        *(s as *const usize).add(0) as usize,
        *(s as *const usize).add(1) as i32,
        *(s as *const usize).add(2) as *mut *const i8,
        *(s as *const usize).add(3) as *const u8,
        *(s as *const usize).add(4) as *const usize,
        *(s as *const usize).add(5)
            as *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
        *(s as *const usize).add(6) as u32,
        *(s as *const usize).add(7) as i32,
        *(s as *const usize).add(8) as i32,
        *(s as *const usize).add(9) as isize,
        *(s as *const usize).add(10) as isize,
        *(s as *const usize).add(11) as usize,
        *(s as *const usize).add(12) as usize,
    );
    0
}
