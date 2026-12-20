// Copyright 2016 the V8 project authors. All rights reserved.
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
//       notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
//       copyright notice, this list of conditions and the following
//       disclaimer in the documentation and/or other materials provided
//       with the distribution.
//     * Neither the name of Google Inc. nor the names of its
//       contributors may be used to endorse or promote products derived
//       from this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From src/diagnostics/perf-jit.cc, src/diagnostics/perf-jit.h
// What libv8.so has in another form than src/diagnostics/perf_jit.rs, or alone.

use super::*;
use crate::include::v8_platform::PlatformVtable;

impl PerfJitLogger {
    pub unsafe fn log_write_header(this: *mut Self) {
        let mut header = rt::room!(PerfJitHeader);
        header.magic = PerfJitHeader::MAGIC;
        header.version = PerfJitHeader::VERSION;
        header.size = size_of::<PerfJitHeader>() as u32;
        header.elf_mach_target = Self::get_elf_mach(this);
        header.reserved = 0xDEADBEEF;
        header.process_id = *PROCESS_ID.p() as u32;
        let object = V8::get_current_platform();
        header.time_stamp = rt::f64_to_usize(
            ((**(object as *const *const PlatformVtable)).current_clock_time_milliseconds_high_resolution)(object)
                * TimeConstants::MICROSECONDS_PER_MILLISECOND as f64,
        );
        header.flags = 0;
        Self::log_write_bytes(this, &raw mut header as *const i8, size_of::<PerfJitHeader>());
    }
}
