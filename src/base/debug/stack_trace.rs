// Copyright (c) 2012 The Chromium Authors. All rights reserved.
// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Slightly adapted for inclusion in V8.
// Copyright 2016 the V8 project authors. All rights reserved.
//
// From src/base/debug/stack_trace.cc, src/base/debug/stack_trace.h

use crate::lib::ostream::basic_ostream;
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::basic_string;
use rt::offset_of;

/// A stacktrace can be helpful in debugging. For example, you can include a
/// stacktrace member in an object (probably around #ifndef NDEBUG) so that you
/// can later see where the given object was created from.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTrace {
    pub trace: [*mut rt::c_void; StackTrace::MAX_TRACES as usize],
    /// The number of valid frames in |trace|.
    pub count: usize,
}

impl StackTrace {
    /// From http://msdn.microsoft.com/en-us/library/bb204633.aspx,
    /// the sum of FramesToSkip and FramesToCapture must be less than 63,
    /// so set it to 62. Even if on POSIX it could be a larger value, it usually
    /// doesn't give much more information.
    pub const MAX_TRACES: i32 = 62;
}

impl rt::Destroy for StackTrace {
    #[inline(always)]
    unsafe fn destroy(this: *mut StackTrace) { StackTrace::destroy(this) }
}

impl StackTrace {
    /// Creates a stacktrace from an existing array of instruction
    /// pointers (such as returned by addresses()).  |count| will be
    /// trimmed to |MAX_TRACES|.
    pub unsafe fn construct_with_trace(this: *mut Self, trace: *const *const rt::c_void, mut count: usize) {
        (*this).count = 0;
        count = count.min(rt::len(&raw const (*this).trace));
        if count != 0 {
            rt::memcpy(
                &raw mut (*this).trace as *mut rt::c_void,
                trace as *const rt::c_void,
                count.wrapping_mul(size_of::<*mut rt::c_void>()),
            );
        }
        (*this).count = count;
    }

    // Copying and assignment are allowed with the default functions.

    pub unsafe fn destroy(this: *mut Self) {}

    /// Gets an array of instruction pointer values. |*count| will be set to the
    /// number of elements in the returned array.
    pub unsafe fn addresses(this: *const Self, count: *mut usize) -> *const *const rt::c_void {
        *count = (*this).count;
        if (*this).count != 0 {
            return &raw const (*this).trace as *const *const rt::c_void;
        }
        std::ptr::null::<*const rt::c_void>()
    }

    /// Resolves backtrace to symbols and returns as string.
    pub unsafe fn to_string(ret: *mut basic_string<i8>, this: *const Self) {
        rt::object!(stream = basic_stringstream::construct());
        Self::output_to_stream(
            this,
            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        basic_stringstream::str(ret, stream);
    }
}
