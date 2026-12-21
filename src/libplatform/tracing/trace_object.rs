// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/tracing/trace-object.cc

use crate::include::libplatform::v8_tracing::{ArgValue, TRACE_MAX_NUM_ARGS, TraceObject};
use crate::include::v8_platform::ConvertableToTraceFormat;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::src::base::platform::platform::OS;
use rt::{Place as _, Ptr, Text as _};

/// We perform checks for nullptr strings since it is possible that a string arg
/// value is nullptr.
#[inline(always)]
pub unsafe fn get_alloc_length(str_: Ptr<i8>) -> usize {
    if !str_.is_null() { rt::strlen(str_).wrapping_add(1) } else { 0 }
}

/// Copies |*member| into |*buffer|, sets |*member| to point to this new
/// location, and then advances |*buffer| by the amount written.
#[inline(always)]
pub unsafe fn copy_trace_object_parameter(buffer: Ptr<Ptr<i8>>, member: Ptr<Ptr<i8>>) {
    if (*member).is_null() {
        return;
    }
    let length: usize = rt::strlen(*member).wrapping_add(1);
    rt::memcpy((*buffer).cast::<rt::c_void>(), (*member).cast::<rt::c_void>(), length);
    *member.m() = *buffer;
    *buffer.m() = (*buffer).add(length);
}

impl TraceObject {
    pub unsafe fn initialize(
        &self,
        phase: i8,
        category_enabled_flag: Ptr<u8>,
        name: Ptr<i8>,
        scope: Ptr<i8>,
        id: usize,
        bind_id: usize,
        num_args: i32,
        arg_names: Ptr<Ptr<i8>>,
        arg_types: Ptr<u8>,
        arg_values: Ptr<usize>,
        arg_convertables: Ptr<unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>>,
        flags: u32,
        timestamp: isize,
        cpu_timestamp: isize,
    ) {
        self.m().pid = OS::get_current_process_id();
        self.m().tid = OS::get_current_thread_id();
        self.m().phase = phase;
        self.m().category_enabled_flag = category_enabled_flag;
        self.m().name = name;
        self.m().scope = scope;
        self.m().id = id;
        self.m().bind_id = bind_id;
        self.m().flags = flags;
        self.m().ts = timestamp;
        self.m().tts = cpu_timestamp;
        self.m().duration = 0;
        self.m().cpu_duration = 0;
        // Clamp num_args since it may have been set by a third-party library.
        self.m().num_args = if num_args > TRACE_MAX_NUM_ARGS { TRACE_MAX_NUM_ARGS } else { num_args };
        let mut i: i32 = 0;
        while i < self.num_args {
            *self.arg_names.p().cast::<Ptr<i8>>().offset(i as isize).m() = *arg_names.offset(i as isize);
            self.arg_values.p().cast::<ArgValue>().offset(i as isize).m().as_uint = *arg_values.offset(i as isize);
            *self.arg_types.p().cast::<u8>().offset(i as isize).m() = *arg_types.offset(i as isize);
            if *arg_types.offset(i as isize) == 8 {
                self.arg_convertables
                    .p()
                    .cast::<unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>>()
                    .offset(i as isize)
                    .assign_move::<(), (), ()>(arg_convertables.offset(i as isize));
            }
            i += 1;
        }
        let copy = (flags & (1 << 0)) != 0;
        // Allocate a long string to fit all string copies.
        let mut alloc_size: usize = 0;
        if copy {
            alloc_size = alloc_size.wrapping_add(get_alloc_length(name).wrapping_add(get_alloc_length(scope)));
            let mut i: i32 = 0;
            while i < self.num_args {
                alloc_size =
                    alloc_size.wrapping_add(get_alloc_length(*self.arg_names.p().cast::<Ptr<i8>>().offset(i as isize)));
                if *self.arg_types.p().cast::<u8>().offset(i as isize) == 6 {
                    *self.arg_types.p().cast::<u8>().offset(i as isize).m() = 7;
                }
                i += 1;
            }
        }
        let mut arg_is_copy = rt::room!([bool; TRACE_MAX_NUM_ARGS as usize]);
        for i in 0..self.num_args {
            // We only take a copy of arg_vals if they are of type COPY_STRING.
            *arg_is_copy.p().cast::<bool>().offset(i as isize).m() =
                *self.arg_types.p().cast::<u8>().offset(i as isize) == 7;
            if *arg_is_copy.p().cast::<bool>().offset(i as isize) {
                alloc_size = alloc_size.wrapping_add(get_alloc_length(
                    *self.arg_values.p().cast::<ArgValue>().offset(i as isize).as_string(),
                ));
            }
        }
        if alloc_size != 0 {
            // Since TraceObject can be initialized multiple times, we might need
            // to free old memory.
            if !self.parameter_copy_storage.is_null() {
                rt::operator_delete_array(self.parameter_copy_storage.cast::<rt::c_void>());
            }
            self.m().parameter_copy_storage = rt::operator_new_array(rt::array_size::<i8>(alloc_size, 0)).cast();
            let mut ptr = self.parameter_copy_storage;
            if copy {
                copy_trace_object_parameter(ptr.p(), self.name.p());
                copy_trace_object_parameter(ptr.p(), self.scope.p());
                let mut i: i32 = 0;
                while i < self.num_args {
                    copy_trace_object_parameter(ptr.p(), self.arg_names.p().cast::<Ptr<i8>>().offset(i as isize));
                    i += 1;
                }
            }
            let mut i: i32 = 0;
            while i < self.num_args {
                if *arg_is_copy.p().cast::<bool>().offset(i as isize) {
                    copy_trace_object_parameter(
                        ptr.p(),
                        self.arg_values.p().cast::<ArgValue>().offset(i as isize).as_string(),
                    );
                }
                i += 1;
            }
        }
    }

    pub unsafe fn destroy(&self) {
        if !self.parameter_copy_storage.is_null() {
            rt::operator_delete_array(self.parameter_copy_storage.cast::<rt::c_void>());
        }
        rt::destroy_array(
            self.arg_convertables
                .p()
                .cast::<unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>>(),
            rt::len(self.arg_convertables.p()),
        );
    }

    pub unsafe fn update_duration(&self, timestamp: isize, cpu_timestamp: isize) {
        self.m().duration = timestamp.wrapping_sub(self.ts) as usize;
        self.m().cpu_duration = cpu_timestamp.wrapping_sub(self.tts) as usize;
    }

    pub unsafe fn initialize_for_testing(
        &self,
        phase: i8,
        category_enabled_flag: Ptr<u8>,
        name: Ptr<i8>,
        scope: Ptr<i8>,
        id: usize,
        bind_id: usize,
        num_args: i32,
        arg_names: Ptr<Ptr<i8>>,
        arg_types: Ptr<u8>,
        arg_values: Ptr<usize>,
        arg_convertables: Ptr<unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>>,
        flags: u32,
        pid: i32,
        tid: i32,
        ts: isize,
        tts: isize,
        duration: usize,
        cpu_duration: usize,
    ) {
        self.m().pid = pid;
        self.m().tid = tid;
        self.m().phase = phase;
        self.m().category_enabled_flag = category_enabled_flag;
        self.m().name = name;
        self.m().scope = scope;
        self.m().id = id;
        self.m().bind_id = bind_id;
        self.m().num_args = num_args;
        self.m().flags = flags;
        self.m().ts = ts;
        self.m().tts = tts;
        self.m().duration = duration;
        self.m().cpu_duration = cpu_duration;
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/libplatform/tracing/trace_object.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
