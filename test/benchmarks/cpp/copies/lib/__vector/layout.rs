//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/layout.h

use crate::lib::__split_buffer::{
    __Cr___split_buffer_03b59, __split_buffer_size_layout_3c49, __split_buffer_size_layout_47fd,
    __split_buffer_size_layout_76f2, __split_buffer_size_layout_ba6f, __split_buffer_size_layout_e946,
};
use crate::lib::__vector::layout::{
    __vector_layout_3d6f, __vector_layout_BenchmarkRunner_13a6, __vector_layout_CacheInfo_allocator_CacheInfo,
    __vector_layout_Run_allocator_Run, __vector_layout_Statistics_allocator_Statistics,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_Run;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::Statistics;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::CPUInfo_CacheInfo;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::BenchmarkRunner;

impl __vector_layout_Run_allocator_Run {
    #[inline]
    pub unsafe fn __relocate___split_buffer_Run_1acd_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<BenchmarkReporter_Run>,
    ) {
        __split_buffer_size_layout_e946::__relocate_Run_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_e946,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }

    #[inline]
    pub unsafe fn __relocate_with_pivot___split_buffer_Run_1acd_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<BenchmarkReporter_Run>,
        __pivot: *mut BenchmarkReporter_Run,
    ) -> *mut BenchmarkReporter_Run {
        let result = __split_buffer_size_layout_e946::__relocate_with_pivot_Run_ptr(
            __buffer as *mut __split_buffer_size_layout_e946,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl __vector_layout_CacheInfo_allocator_CacheInfo {
    #[inline]
    pub unsafe fn __relocate___split_buffer_CacheInfo_6125_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<CPUInfo_CacheInfo>,
    ) {
        __split_buffer_size_layout_3c49::__relocate_CacheInfo_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_3c49,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_3d6f {
    #[inline]
    pub unsafe fn __relocate___split_buffer_4c01_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<BenchmarkInstance>,
    ) {
        __split_buffer_size_layout_ba6f::__relocate_BenchmarkInstance_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_ba6f,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_BenchmarkRunner_13a6 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_BenchmarkRunner_10a1_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<BenchmarkRunner>,
    ) {
        __split_buffer_size_layout_76f2::__relocate_BenchmarkRunner_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_76f2,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Statistics_allocator_Statistics {
    #[inline]
    pub unsafe fn __relocate___split_buffer_Statistics_6bb6_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<Statistics>,
    ) {
        __split_buffer_size_layout_47fd::__relocate_Statistics_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_47fd,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}
