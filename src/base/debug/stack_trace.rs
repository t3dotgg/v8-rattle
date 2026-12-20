// Copyright (c) 2012 The Chromium Authors. All rights reserved.
// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Slightly adapted for inclusion in V8.
// Copyright 2016 the V8 project authors. All rights reserved.
//
// From src/base/debug/stack_trace.cc, src/base/debug/stack_trace.h

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::lib::sstream::stringstream;
use crate::lib::string::basic_string;
use rt::offset_of;

impl StackTrace {
    /// Creates a stacktrace from an existing array of instruction
    /// pointers (such as returned by Addresses()).  |count| will be
    /// trimmed to |kMaxTraces|.
    pub unsafe fn ctor_void_ptr_ptr(this: *mut Self, trace: *const *const rt::c_void, mut count: usize) {
        (*this).count_ = 0;
        count = count.min(rt::len(&raw const (*this).trace_));
        if count != 0 {
            rt::memcpy(
                &raw mut (*this).trace_ as *mut rt::c_void,
                trace as *const rt::c_void,
                count.wrapping_mul(size_of::<*mut rt::c_void>()),
            );
        }
        (*this).count_ = count;
    }

    // Copying and assignment are allowed with the default functions.

    pub unsafe fn dtor(this: *mut Self) {}

    /// Gets an array of instruction pointer values. |*count| will be set to the
    /// number of elements in the returned array.
    pub unsafe fn Addresses(this: *const Self, count: *mut usize) -> *const *const rt::c_void {
        *count = (*this).count_;
        if (*this).count_ != 0 {
            return &raw const (*this).trace_ as *const *const rt::c_void;
        }
        std::ptr::null::<*const rt::c_void>()
    }

    /// Resolves backtrace to symbols and returns as string.
    pub unsafe fn ToString(ret: *mut basic_string<i8>, this: *const Self) {
        rt::local!(stream, stringstream);
        stringstream::ctor(stream);
        let _stream = rt::guard(stream);
        Self::OutputToStream(this, (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream);
        stringstream::str__const(ret, stream);
    }
}

/// A stacktrace can be helpful in debugging. For example, you can include a
/// stacktrace member in an object (probably around #ifndef NDEBUG) so that you
/// can later see where the given object was created from.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTrace {
    pub trace_: [*mut rt::c_void; StackTrace::kMaxTraces as usize],
    /// The number of valid frames in |trace_|.
    pub count_: usize,
}

impl rt::Destroy for StackTrace {
    #[inline(always)]
    unsafe fn destroy(this: *mut StackTrace) { StackTrace::dtor(this) }
}

impl StackTrace {
    /// From http://msdn.microsoft.com/en-us/library/bb204633.aspx,
    /// the sum of FramesToSkip and FramesToCapture must be less than 63,
    /// so set it to 62. Even if on POSIX it could be a larger value, it usually
    /// doesn't give much more information.
    pub const kMaxTraces: i32 = 62;
}
