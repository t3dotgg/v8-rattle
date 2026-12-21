//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector.h

use crate::lib::memory::{allocator, allocator_traits};
use crate::lib::split_buffer::__split_buffer;
use crate::lib::string::string;
use crate::lib::vector::{
    VectorConstructTransactionBenchmarkReporterRun, VectorConstructTransactionBigO,
    VectorConstructTransactionIsizeVector, VectorConstructTransactionThread, VectorIsizeVector, vector,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::{
    BenchmarkReporterRun, PerFamilyRunReports,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{BigO, StatisticUnit, Statistics};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::CacheInfo;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::BenchmarkRunner;
use crate::third_party::google_benchmark_chrome::src::src::perf_counters::PerfCountersMeasurement;
use rt::{Place as _, Ptr, Text as _};

impl rt::Destroy for VectorConstructTransactionBenchmarkReporterRun {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBenchmarkReporterRun) {
        VectorConstructTransactionBenchmarkReporterRun::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionBigO {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBigO) { VectorConstructTransactionBigO::destroy(&*this) }
}

impl rt::Destroy for VectorConstructTransactionThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionThread) { VectorConstructTransactionThread::destroy(&*this) }
}

impl rt::Destroy for VectorConstructTransactionIsizeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionIsizeVector) {
        VectorConstructTransactionIsizeVector::destroy(&*this)
    }
}

impl rt::Destroy for vector<BenchmarkReporterRun, allocator<BenchmarkReporterRun>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>) {
        vector::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<BigO, allocator<BigO>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<BigO, allocator<BigO>>) { vector::<BigO, allocator<BigO>>::destroy(&*this) }
}

impl rt::Destroy for vector<CacheInfo, allocator<CacheInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<CacheInfo, allocator<CacheInfo>>) {
        vector::<CacheInfo, allocator<CacheInfo>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<BenchmarkInstance, allocator<BenchmarkInstance>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<BenchmarkInstance, allocator<BenchmarkInstance>>) {
        vector::<BenchmarkInstance, allocator<BenchmarkInstance>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<BenchmarkRunner, allocator<BenchmarkRunner>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<BenchmarkRunner, allocator<BenchmarkRunner>>) {
        vector::<BenchmarkRunner, allocator<BenchmarkRunner>>::destroy_2(&*this)
    }
}

impl rt::Destroy for VectorIsizeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorIsizeVector) { VectorIsizeVector::destroy_2(&*this) }
}

impl vector<BenchmarkRunner, allocator<BenchmarkRunner>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_per_family_run_reports(
        &self,
        __args: Ptr<BenchmarkInstance>,
        __args_2: Ptr<Ptr<PerfCountersMeasurement>>,
        __args_3: Ptr<Ptr<PerFamilyRunReports>>,
    ) -> Ptr<BenchmarkRunner> {
        rt::scoped!(
            __split_buffer<BenchmarkRunner>,
            v = __split_buffer::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::construct_with_3_args_allocator_ref(
            *self.__layout.__alloc_mut(),
            end,
            __args,
            *__args_2,
            *__args_3,
        );
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate_split_buffer_ref(v.p());
        end
    }

    #[inline]
    pub unsafe fn emplace_back_per_family_run_reports(
        &self,
        __args: Ptr<BenchmarkInstance>,
        __args_2: Ptr<Ptr<PerfCountersMeasurement>>,
        __args_3: Ptr<Ptr<PerFamilyRunReports>>,
    ) -> Ptr<BenchmarkRunner> {
        if self.size() != self.capacity() {
            allocator_traits::construct_with_3_args_allocator_ref(
                *self.__layout.__alloc_mut(),
                self.__layout.__end_ptr_mut(),
                __args,
                *__args_2,
                *__args_3,
            );
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_per_family_run_reports(__args, __args_2, __args_3);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }
}

impl vector<Statistics, allocator<Statistics>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_statistic_unit(
        &self,
        __args: Ptr<string>,
        __args_2: Ptr<Option<unsafe fn(*const vector<f64, allocator<f64>>) -> f64>>,
        __args_3: Ptr<StatisticUnit>,
    ) -> Ptr<Statistics> {
        rt::scoped!(
            __split_buffer<Statistics>,
            v = __split_buffer::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::<allocator<Statistics>>::construct_with_3_args::<
            _,
            _,
            _,
            Option<unsafe fn(*const vector<f64, allocator<f64>>) -> f64>,
            _,
        >(*self.__layout.__alloc_mut(), end, __args, *__args_2, *__args_3);
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate_split_buffer_ref(v.p());
        end
    }

    #[inline]
    pub unsafe fn emplace_back_statistic_unit(
        &self,
        __args: Ptr<string>,
        __args_2: Ptr<Option<unsafe fn(*const vector<f64, allocator<f64>>) -> f64>>,
        __args_3: Ptr<StatisticUnit>,
    ) -> Ptr<Statistics> {
        if self.size() != self.capacity() {
            allocator_traits::<allocator<Statistics>>::construct_with_3_args::<
                _,
                _,
                _,
                Option<unsafe fn(*const vector<f64, allocator<f64>>) -> f64>,
                _,
            >(*self.__layout.__alloc_mut(), self.__layout.__end_ptr_mut(), __args, *__args_2, *__args_3);
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_statistic_unit(__args, __args_2, __args_3);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }
}
