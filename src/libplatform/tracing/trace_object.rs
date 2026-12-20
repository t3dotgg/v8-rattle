// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/tracing/trace-object.cc

use crate::include::libplatform::v8_tracing::{TraceObject, TraceObject_ArgValue, kTraceMaxNumArgs};
use crate::lib::__memory::unique_ptr::unique_ptr_ConvertableToTraceFormat;
use crate::src::base::platform::platform::OS;

/// We perform checks for nullptr strings since it is possible that a string arg
/// value is nullptr.
#[inline(always)]
pub unsafe fn GetAllocLength(str_: *const i8) -> usize {
    if !str_.is_null() { rt::strlen(str_).wrapping_add(1) } else { 0 }
}

/// Copies |*member| into |*buffer|, sets |*member| to point to this new
/// location, and then advances |*buffer| by the amount written.
#[inline(always)]
pub unsafe fn CopyTraceObjectParameter(buffer: *mut *mut i8, member: *mut *const i8) {
    if (*member).is_null() {
        return;
    }
    let length: usize = rt::strlen(*member).wrapping_add(1);
    rt::memcpy(*buffer as *mut rt::c_void, *member as *const rt::c_void, length);
    *member = *buffer;
    *buffer = (*buffer).add(length);
}

impl TraceObject {
    pub unsafe fn Initialize(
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
        arg_convertables: *mut unique_ptr_ConvertableToTraceFormat,
        flags: u32,
        timestamp: isize,
        cpu_timestamp: isize,
    ) {
        (*this).pid_ = OS::GetCurrentProcessId();
        (*this).tid_ = OS::GetCurrentThreadId();
        (*this).phase_ = phase;
        (*this).category_enabled_flag_ = category_enabled_flag;
        (*this).name_ = name;
        (*this).scope_ = scope;
        (*this).id_ = id;
        (*this).bind_id_ = bind_id;
        (*this).flags_ = flags;
        (*this).ts_ = timestamp;
        (*this).tts_ = cpu_timestamp;
        (*this).duration_ = 0;
        (*this).cpu_duration_ = 0;
        // Clamp num_args since it may have been set by a third-party library.
        (*this).num_args_ = if num_args > kTraceMaxNumArgs { kTraceMaxNumArgs } else { num_args };
        let mut i: i32 = 0;
        while i < (*this).num_args_ {
            *(&raw mut (*this).arg_names_ as *mut *const i8).offset(i as isize) = *arg_names.offset(i as isize);
            (*(&raw mut (*this).arg_values_ as *mut TraceObject_ArgValue).offset(i as isize)).as_uint =
                *arg_values.offset(i as isize);
            *(&raw mut (*this).arg_types_ as *mut u8).offset(i as isize) = *arg_types.offset(i as isize);
            if *arg_types.offset(i as isize) == 8 {
                unique_ptr_ConvertableToTraceFormat::op_assign_unique_ptr_ConvertableToTraceFormat_ref(
                    (&raw mut (*this).arg_convertables_ as *mut unique_ptr_ConvertableToTraceFormat).offset(i as isize),
                    arg_convertables.offset(i as isize),
                );
            }
            i = i.wrapping_add(1);
        }
        let copy = (flags & (1 << 0)) != 0;
        // Allocate a long string to fit all string copies.
        let mut alloc_size: usize = 0;
        if copy {
            alloc_size = alloc_size.wrapping_add(GetAllocLength(name).wrapping_add(GetAllocLength(scope)));
            let mut i: i32 = 0;
            while i < (*this).num_args_ {
                alloc_size = alloc_size
                    .wrapping_add(GetAllocLength(*(&raw mut (*this).arg_names_ as *mut *const i8).offset(i as isize)));
                if *(&raw mut (*this).arg_types_ as *mut u8).offset(i as isize) == 6 {
                    *(&raw mut (*this).arg_types_ as *mut u8).offset(i as isize) = 7;
                }
                i = i.wrapping_add(1);
            }
        }
        let mut arg_is_copy = rt::room!([bool; kTraceMaxNumArgs as usize]);
        for i in 0..(*this).num_args_ {
            // We only take a copy of arg_vals if they are of type COPY_STRING.
            *(&raw mut arg_is_copy as *mut bool).offset(i as isize) =
                *(&raw mut (*this).arg_types_ as *mut u8).offset(i as isize) == 7;
            if *(&raw mut arg_is_copy as *mut bool).offset(i as isize) {
                alloc_size = alloc_size.wrapping_add(GetAllocLength(
                    *(*(&raw mut (*this).arg_values_ as *mut TraceObject_ArgValue).offset(i as isize)).as_string(),
                ));
            }
        }
        if alloc_size != 0 {
            // Since TraceObject can be initialized multiple times, we might need
            // to free old memory.
            if !(*this).parameter_copy_storage_.is_null() {
                rt::operator_delete((*this).parameter_copy_storage_ as *mut rt::c_void);
            }
            (*this).parameter_copy_storage_ = rt::operator_new(rt::array_size::<i8>(alloc_size, 0)) as *mut i8;
            let mut ptr = (*this).parameter_copy_storage_;
            if copy {
                CopyTraceObjectParameter(&raw mut ptr, &raw mut (*this).name_);
                CopyTraceObjectParameter(&raw mut ptr, &raw mut (*this).scope_);
                let mut i: i32 = 0;
                while i < (*this).num_args_ {
                    CopyTraceObjectParameter(
                        &raw mut ptr,
                        (&raw mut (*this).arg_names_ as *mut *const i8).offset(i as isize),
                    );
                    i = i.wrapping_add(1);
                }
            }
            let mut i: i32 = 0;
            while i < (*this).num_args_ {
                if *(&raw mut arg_is_copy as *mut bool).offset(i as isize) {
                    CopyTraceObjectParameter(
                        &raw mut ptr,
                        (*(&raw mut (*this).arg_values_ as *mut TraceObject_ArgValue).offset(i as isize)).as_string(),
                    );
                }
                i = i.wrapping_add(1);
            }
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).parameter_copy_storage_.is_null() {
            rt::operator_delete((*this).parameter_copy_storage_ as *mut rt::c_void);
        }
        rt::destroy_array(
            &raw mut (*this).arg_convertables_ as *mut unique_ptr_ConvertableToTraceFormat,
            rt::len(&raw const (*this).arg_convertables_),
        );
    }

    pub unsafe fn UpdateDuration(this: *mut Self, timestamp: isize, cpu_timestamp: isize) {
        (*this).duration_ = timestamp.wrapping_sub((*this).ts_) as usize;
        (*this).cpu_duration_ = cpu_timestamp.wrapping_sub((*this).tts_) as usize;
    }

    pub unsafe fn InitializeForTesting(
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
        arg_convertables: *mut unique_ptr_ConvertableToTraceFormat,
        flags: u32,
        pid: i32,
        tid: i32,
        ts: isize,
        tts: isize,
        duration: usize,
        cpu_duration: usize,
    ) {
        (*this).pid_ = pid;
        (*this).tid_ = tid;
        (*this).phase_ = phase;
        (*this).category_enabled_flag_ = category_enabled_flag;
        (*this).name_ = name;
        (*this).scope_ = scope;
        (*this).id_ = id;
        (*this).bind_id_ = bind_id;
        (*this).num_args_ = num_args;
        (*this).flags_ = flags;
        (*this).ts_ = ts;
        (*this).tts_ = tts;
        (*this).duration_ = duration;
        (*this).cpu_duration_ = cpu_duration;
    }
}
