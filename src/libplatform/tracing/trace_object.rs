// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/tracing/trace-object.cc

use crate::include::libplatform::v8_tracing::{ArgValue, TRACE_MAX_NUM_ARGS, TraceObject};
use crate::include::v8_platform::ConvertableToTraceFormat;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::src::base::platform::platform::OS;

/// We perform checks for nullptr strings since it is possible that a string arg
/// value is nullptr.
#[inline(always)]
pub unsafe fn get_alloc_length(str_: *const i8) -> usize {
    if !str_.is_null() { rt::strlen(str_).wrapping_add(1) } else { 0 }
}

/// Copies |*member| into |*buffer|, sets |*member| to point to this new
/// location, and then advances |*buffer| by the amount written.
#[inline(always)]
pub unsafe fn copy_trace_object_parameter(buffer: *mut *mut i8, member: *mut *const i8) {
    if (*member).is_null() {
        return;
    }
    let length: usize = rt::strlen(*member).wrapping_add(1);
    rt::memcpy(*buffer as *mut rt::c_void, *member as *const rt::c_void, length);
    *member = *buffer;
    *buffer = (*buffer).add(length);
}

impl TraceObject {
    #[cfg(not(feature = "libv8.so"))]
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
                unique_ptr::<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>::assign_move::<
                    (),
                    (),
                    (),
                >(
                    (&raw mut (*this).arg_convertables
                        as *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>)
                        .offset(i as isize),
                    arg_convertables.offset(i as isize),
                );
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

    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).parameter_copy_storage.is_null() {
            rt::operator_delete_array((*this).parameter_copy_storage as *mut rt::c_void);
        }
        rt::destroy_array(
            &raw mut (*this).arg_convertables
                as *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
            rt::len(&raw const (*this).arg_convertables),
        );
    }

    pub unsafe fn update_duration(this: *mut Self, timestamp: isize, cpu_timestamp: isize) {
        (*this).duration = timestamp.wrapping_sub((*this).ts) as usize;
        (*this).cpu_duration = cpu_timestamp.wrapping_sub((*this).tts) as usize;
    }

    pub unsafe fn initialize_for_testing(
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
        pid: i32,
        tid: i32,
        ts: isize,
        tts: isize,
        duration: usize,
        cpu_duration: usize,
    ) {
        (*this).pid = pid;
        (*this).tid = tid;
        (*this).phase = phase;
        (*this).category_enabled_flag = category_enabled_flag;
        (*this).name = name;
        (*this).scope = scope;
        (*this).id = id;
        (*this).bind_id = bind_id;
        (*this).num_args = num_args;
        (*this).flags = flags;
        (*this).ts = ts;
        (*this).tts = tts;
        (*this).duration = duration;
        (*this).cpu_duration = cpu_duration;
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/libplatform/tracing/trace_object.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
