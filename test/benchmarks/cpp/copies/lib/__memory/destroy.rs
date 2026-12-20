//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/destroy.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_Run;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::Statistics;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::CPUInfo_CacheInfo;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::BenchmarkRunner;

/// Destroy all elements in [__first, __last) from left to right using allocator destruction.
#[inline]
pub unsafe fn __allocator_destroy_allocator_Run_Run_ptr_Run_ptr(
    __alloc: *mut allocator<BenchmarkReporter_Run>,
    mut __first: *mut BenchmarkReporter_Run,
    __last: *mut BenchmarkReporter_Run,
) {
    while __first != __last {
        allocator_traits::<allocator<BenchmarkReporter_Run>>::destroy_Run_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_326d(
    __alloc: *mut allocator<CPUInfo_CacheInfo>,
    mut __first: *mut CPUInfo_CacheInfo,
    __last: *mut CPUInfo_CacheInfo,
) {
    while __first != __last {
        allocator_traits::<allocator<CPUInfo_CacheInfo>>::destroy_CacheInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_0073(
    __alloc: *mut allocator<BenchmarkInstance>,
    mut __first: *mut BenchmarkInstance,
    __last: *mut BenchmarkInstance,
) {
    while __first != __last {
        allocator_traits::<allocator<BenchmarkInstance>>::destroy_BenchmarkInstance_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_0922(
    __alloc: *mut allocator<BenchmarkRunner>,
    mut __first: *mut BenchmarkRunner,
    __last: *mut BenchmarkRunner,
) {
    while __first != __last {
        allocator_traits::<allocator<BenchmarkRunner>>::destroy_BenchmarkRunner_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_6a68(
    __alloc: *mut allocator<Statistics>,
    mut __first: *mut Statistics,
    __last: *mut Statistics,
) {
    while __first != __last {
        allocator_traits::<allocator<Statistics>>::destroy_Statistics_0(*__alloc, __first);
        __first = __first.add(1);
    }
}
