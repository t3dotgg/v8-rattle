//
// Copyright (c) 2011 Google, Inc
// Contributed by Stephane Eranian <eranian@google.com>
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies
// of the Software, and to permit persons to whom the Software is furnished to do so,
// subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED,
// INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A
// PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
// HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF
// CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE
// OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
//
// From third_party/libpfm4/src/include/perfmon/perf_event.h

use crate::imports::syscall;
use crate::lib::linux::perf_event::perf_event_attr;
use rt::{Place as _, Ptr, Text as _};

// CoreSight PMU AUX buffer formats

// flags for perf_event_open()

/// perf_event_open() syscall stub
#[inline]
pub unsafe fn perf_event_open(
    hw_event_uptr: Ptr<perf_event_attr>,
    pid: i32,
    cpu: i32,
    group_fd: i32,
    flags: usize,
) -> i32 {
    syscall(298, hw_event_uptr.raw(), pid, cpu, group_fd, flags) as i32
}
