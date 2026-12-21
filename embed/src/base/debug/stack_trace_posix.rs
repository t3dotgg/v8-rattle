// Copyright (c) 2012 The Chromium Authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Slightly adapted for inclusion in V8.
// Copyright 2016 the V8 project authors. All rights reserved.
//
// From src/base/debug/stack_trace_posix.cc
// What libv8.so has in another form than src/base/debug/stack_trace_posix.rs, or alone.

use super::*;
use crate::imports::{backtrace_symbols, write};

pub unsafe fn process_backtrace(trace: Ptr<Ptr<rt::c_void>>, size: usize, handler: Ptr<BacktraceOutputHandler>) {
    // NOTE: This code MUST be async-signal safe (it's used by in-process
    // stack dumping signal handler). NO malloc or stdio is allowed here.
    handler.handle_output(c"\n".p());
    handler.handle_output(c"==== C stack trace ===============================\n".p());
    handler.handle_output(c"\n".p());
    let mut printed = false;
    // Below part is async-signal unsafe (uses malloc), so execute it only
    // when we are not executing the signal handler.
    if rt::load_volatile(IN_SIGNAL_HANDLER.p()) == 0 {
        rt::scoped!(
            unique_ptr<Ptr<i8>, FreeDeleter>,
            trace_symbols =
                unique_ptr::<Ptr<i8>, FreeDeleter>::with_ptr(Ptr::new(backtrace_symbols(trace.raw(), size as i32)))
        );
        if trace_symbols.to_bool() {
            for i in 0..size {
                rt::scoped!(
                    string,
                    trace_symbol = string::with_value(*trace_symbols.get().add(i), rt::zeroed!(allocator<i8>))
                );
                demangle_symbols(trace_symbol.p());
                handler.handle_output(c"    ".p());
                handler.handle_output(trace_symbol.c_str());
                handler.handle_output(c"\n".p());
            }
            printed = true;
        }
    } else if handler.dyn_output_file_descriptor() != 0 {
        // In this case, we can use backtrace_symbols_fd to write directly to the
        // output file descriptor. This isn't quite as nice as we don't control the
        // formatting and because mangled function names will be used, but still
        // better than just raw addresses (which are also included in this output).
        backtrace_symbols_fd(trace.raw(), size as i32, handler.dyn_output_file_descriptor());
        printed = true;
    }
    if !printed {
        for i in 0..size {
            handler.handle_output(c" [".p());
            output_pointer(*trace.add(i), handler);
            handler.handle_output(c"]\n".p());
        }
    }
}

/// A library has the glibc of the program that loads it, and one frame is enough for that.
pub unsafe fn warm_up_backtrace() {
    let mut frame = core::ptr::null_mut();
    rt::libc::backtrace(&mut frame, 1);
}
