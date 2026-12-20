//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector.h

use crate::lib::iterator::{__wrap_iter, distance_2, next, sub_wrap_iter_ptr_wrap_iter};
use crate::lib::memory::{allocator, allocator_traits};
use crate::lib::split_buffer::{SplitBufferSizeLayoutStringPairF64, __split_buffer, __split_buffer_size_layout};
use crate::lib::string::string;
use crate::lib::utility::pair;
use crate::lib::vector::{
    VectorConstructTransactionBenchmarkReporterRun, VectorConstructTransactionBigO,
    VectorConstructTransactionIsizeVector, VectorConstructTransactionThread, VectorIsizeVector,
    VectorLayoutStringPairF64, VectorStringPairF64, __vector_layout, vector,
};
use crate::test_::benchmarks::cpp::copies::lib::memory::__uninitialized_allocator_copy;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::{
    BenchmarkReporterRun, PerFamilyRunReports,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{BigO, StatisticUnit, Statistics};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::CacheInfo;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::BenchmarkRunner;
use crate::third_party::google_benchmark_chrome::src::src::perf_counters::PerfCountersMeasurement;

impl rt::Destroy for VectorConstructTransactionBenchmarkReporterRun {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBenchmarkReporterRun) {
        VectorConstructTransactionBenchmarkReporterRun::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionBigO {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBigO) { VectorConstructTransactionBigO::destroy(this) }
}

impl rt::Destroy for VectorConstructTransactionThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionThread) { VectorConstructTransactionThread::destroy(this) }
}

impl rt::Destroy for VectorConstructTransactionIsizeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionIsizeVector) {
        VectorConstructTransactionIsizeVector::destroy(this)
    }
}

impl VectorStringPairF64 {
    #[inline]
    pub unsafe fn push_back_string_f64(this: *mut Self, __x: *mut pair<string, f64>) {
        Self::emplace_back_string_pair_f64(this, __x);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_pair_f64(
        this: *mut Self,
        __args: *mut pair<string, f64>,
    ) -> *mut pair<string, f64> {
        rt::scoped!(
            __split_buffer<pair<string, f64>>,
            v = __split_buffer::<pair<string, f64>>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutStringPairF64::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutStringPairF64::end(&raw mut v.base);
        allocator_traits::<allocator<pair<string, f64>>>::construct_string_move_string_pair_2(
            *VectorLayoutStringPairF64::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutStringPairF64::__set_sentinel(&raw mut v.base, end);
        VectorLayoutStringPairF64::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_string_pair_f64(
        this: *mut Self,
        __args: *mut pair<string, f64>,
    ) -> *mut pair<string, f64> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<pair<string, f64>>>::construct_string_move_string_pair_2(
                *VectorLayoutStringPairF64::__alloc_mut(&raw mut (*this).__layout),
                VectorLayoutStringPairF64::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutStringPairF64::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_string_pair_f64(this, __args);
        }
        VectorLayoutStringPairF64::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl vector<BenchmarkReporterRun, allocator<BenchmarkReporterRun>> {
    #[inline]
    pub unsafe fn insert_copy_with_last_benchmark_reporter_run(
        this: *mut Self,
        __position: __wrap_iter<*const BenchmarkReporterRun>,
        __first: __wrap_iter<*mut BenchmarkReporterRun>,
        __last: __wrap_iter<*mut BenchmarkReporterRun>,
    ) -> __wrap_iter<*mut BenchmarkReporterRun> {
        Self::__insert_with_size_benchmark_reporter_run(
            this,
            __position,
            __first,
            __last,
            distance_2::<__wrap_iter<*mut BenchmarkReporterRun>, *mut BenchmarkReporterRun>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __construct_at_end_first_benchmark_reporter_run(
        this: *mut Self,
        __first: __wrap_iter<*mut BenchmarkReporterRun>,
        __last: __wrap_iter<*mut BenchmarkReporterRun>,
        __n: usize,
    ) {
        rt::scoped!(
            VectorConstructTransactionBenchmarkReporterRun,
            tx = VectorConstructTransactionBenchmarkReporterRun::new(this, __n)
        );
        tx.__pos = __uninitialized_allocator_copy(
            __vector_layout::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::__alloc_mut(
                &raw mut (*this).__layout,
            ),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[inline]
    pub unsafe fn __insert_with_size_benchmark_reporter_run(
        this: *mut Self,
        __position: __wrap_iter<*const BenchmarkReporterRun>,
        __first: __wrap_iter<*mut BenchmarkReporterRun>,
        __last: __wrap_iter<*mut BenchmarkReporterRun>,
        __n: isize,
    ) -> __wrap_iter<*mut BenchmarkReporterRun> {
        let mut p = __vector_layout::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::__begin_ptr_mut(
            &raw mut (*this).__layout,
        )
        .offset(sub_wrap_iter_ptr_wrap_iter::<BenchmarkReporterRun>(__position, Self::begin_mut(this)));
        if __n > 0 {
            if __n
                <= __vector_layout::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::__remaining_capacity(
                    &raw const (*this).__layout,
                ) as isize
            {
                let end = __vector_layout::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::__end_ptr_mut(
                    &raw mut (*this).__layout,
                );
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next::<__wrap_iter<*mut BenchmarkReporterRun>>(__first, dx);
                    Self::__construct_at_end_first_benchmark_reporter_run(
                        this,
                        m,
                        __last,
                        __n.wrapping_sub(dx) as usize,
                    );
                    if dx > 0 {
                        Self::__move_range_5(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_ptr___wrap_iter_3(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_5(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_ptr___wrap_iter_3(this, __first, __n, p);
                }
            } else {
                rt::scoped!(
                    __split_buffer<BenchmarkReporterRun>,
                    v = __split_buffer::<BenchmarkReporterRun>::new(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(
                            p,
                            __vector_layout::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::__begin_ptr_mut(
                                &raw mut (*this).__layout
                            )
                        ) as usize,
                        *__vector_layout::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::__alloc_mut(
                            &raw mut (*this).__layout
                        )
                    )
                );
                __split_buffer::<BenchmarkReporterRun>::__construct_at_end_with_size_benchmark_reporter_run(
                    &raw mut v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::__relocate_with_pivot_split_buffer_ref_4(&raw mut (*this).__layout, &raw mut v, p);
            }
        }
        Self::__make_iter(this, p)
    }
}

impl rt::Destroy for vector<BenchmarkReporterRun, allocator<BenchmarkReporterRun>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>) {
        vector::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::destroy_2(this)
    }
}

impl rt::Destroy for vector<BigO, allocator<BigO>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<BigO, allocator<BigO>>) { vector::<BigO, allocator<BigO>>::destroy(this) }
}

impl rt::Destroy for vector<CacheInfo, allocator<CacheInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<CacheInfo, allocator<CacheInfo>>) {
        vector::<CacheInfo, allocator<CacheInfo>>::destroy_2(this)
    }
}

impl rt::Destroy for vector<BenchmarkInstance, allocator<BenchmarkInstance>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<BenchmarkInstance, allocator<BenchmarkInstance>>) {
        vector::<BenchmarkInstance, allocator<BenchmarkInstance>>::destroy_2(this)
    }
}

impl rt::Destroy for vector<BenchmarkRunner, allocator<BenchmarkRunner>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<BenchmarkRunner, allocator<BenchmarkRunner>>) {
        vector::<BenchmarkRunner, allocator<BenchmarkRunner>>::destroy_2(this)
    }
}

impl rt::Destroy for VectorIsizeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorIsizeVector) { VectorIsizeVector::destroy_2(this) }
}

impl vector<BenchmarkRunner, allocator<BenchmarkRunner>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_benchmark_instance(
        this: *mut Self,
        __args: *const BenchmarkInstance,
        __args_2: *mut *mut PerfCountersMeasurement,
        __args_3: *mut *mut PerFamilyRunReports,
    ) -> *mut BenchmarkRunner {
        rt::scoped!(
            __split_buffer<BenchmarkRunner>,
            v = __split_buffer::<BenchmarkRunner>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<BenchmarkRunner, allocator<BenchmarkRunner>>::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end =
            __split_buffer_size_layout::<__split_buffer<BenchmarkRunner>, BenchmarkRunner>::end(&raw mut v.base);
        allocator_traits::<allocator<BenchmarkRunner>>::construct_ref_7::<
            allocator<BenchmarkRunner>,
            BenchmarkRunner,
            *const BenchmarkInstance,
            *mut PerfCountersMeasurement,
            *mut PerFamilyRunReports,
            *const BenchmarkInstance,
            *mut PerfCountersMeasurement,
            *mut *mut PerFamilyRunReports,
            (),
            0,
        >(
            *__vector_layout::<BenchmarkRunner, allocator<BenchmarkRunner>>::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
            *__args_2,
            *__args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<BenchmarkRunner>, BenchmarkRunner>::__set_sentinel(
            &raw mut v.base,
            end,
        );
        __vector_layout::<BenchmarkRunner, allocator<BenchmarkRunner>>::__relocate_split_buffer_2(
            &raw mut (*this).__layout,
            &raw mut v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_benchmark_instance(
        this: *mut Self,
        __args: *const BenchmarkInstance,
        __args_2: *mut *mut PerfCountersMeasurement,
        __args_3: *mut *mut PerFamilyRunReports,
    ) -> *mut BenchmarkRunner {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<BenchmarkRunner>>::construct_ref_7::<
                allocator<BenchmarkRunner>,
                BenchmarkRunner,
                *const BenchmarkInstance,
                *mut PerfCountersMeasurement,
                *mut PerFamilyRunReports,
                *const BenchmarkInstance,
                *mut PerfCountersMeasurement,
                *mut *mut PerFamilyRunReports,
                (),
                0,
            >(
                *__vector_layout::<BenchmarkRunner, allocator<BenchmarkRunner>>::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::<BenchmarkRunner, allocator<BenchmarkRunner>>::__end_ptr_mut(
                    &raw mut (*this).__layout,
                ),
                __args,
                *__args_2,
                *__args_3,
            );
            __vector_layout::<BenchmarkRunner, allocator<BenchmarkRunner>>::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_benchmark_instance(this, __args, __args_2, __args_3);
        }
        __vector_layout::<BenchmarkRunner, allocator<BenchmarkRunner>>::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl vector<Statistics, allocator<Statistics>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string(
        this: *mut Self,
        __args: *const string,
        __args_2: *mut Option<unsafe fn(*const vector<f64, allocator<f64>>) -> f64>,
        __args_3: *mut StatisticUnit,
    ) -> *mut Statistics {
        rt::scoped!(
            __split_buffer<Statistics>,
            v = __split_buffer::<Statistics>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<Statistics, allocator<Statistics>>::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::<__split_buffer<Statistics>, Statistics>::end(&raw mut v.base);
        allocator_traits::<allocator<Statistics>>::construct_ref_8::<
            allocator<Statistics>,
            Statistics,
            *const string,
            Option<unsafe fn(*const vector<f64, allocator<f64>>) -> f64>,
            StatisticUnit,
            (),
            (),
        >(
            *__vector_layout::<Statistics, allocator<Statistics>>::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
            *__args_2,
            *__args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<Statistics>, Statistics>::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<Statistics, allocator<Statistics>>::__relocate_split_buffer(
            &raw mut (*this).__layout,
            &raw mut v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_string(
        this: *mut Self,
        __args: *const string,
        __args_2: *mut Option<unsafe fn(*const vector<f64, allocator<f64>>) -> f64>,
        __args_3: *mut StatisticUnit,
    ) -> *mut Statistics {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Statistics>>::construct_ref_8::<
                allocator<Statistics>,
                Statistics,
                *const string,
                Option<unsafe fn(*const vector<f64, allocator<f64>>) -> f64>,
                StatisticUnit,
                (),
                (),
            >(
                *__vector_layout::<Statistics, allocator<Statistics>>::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::<Statistics, allocator<Statistics>>::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
                *__args_2,
                *__args_3,
            );
            __vector_layout::<Statistics, allocator<Statistics>>::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_string(this, __args, __args_2, __args_3);
        }
        __vector_layout::<Statistics, allocator<Statistics>>::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl vector<f64, allocator<f64>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_counter(this: *mut Self, __args: *const Counter) -> *mut f64 {
        rt::scoped!(
            __split_buffer<f64>,
            v = __split_buffer::<f64>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<f64, allocator<f64>>::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::<__split_buffer<f64>, f64>::end(&raw mut v.base);
        allocator_traits::<allocator<f64>>::construct_f64_allocator(
            *__vector_layout::<f64, allocator<f64>>::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<f64>, f64>::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<f64, allocator<f64>>::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_counter(this: *mut Self, __args: *const Counter) -> *mut f64 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<f64>>::construct_f64_allocator(
                *__vector_layout::<f64, allocator<f64>>::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::<f64, allocator<f64>>::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::<f64, allocator<f64>>::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_counter(this, __args);
        }
        __vector_layout::<f64, allocator<f64>>::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}
