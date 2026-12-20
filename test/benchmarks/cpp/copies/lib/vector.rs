//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector.h

use crate::lib::iterator::{__wrap_iter, distance_4, next, sub_wrap_iter_ptr_wrap_iter};
use crate::lib::memory::{allocator, allocator_traits};
use crate::lib::split_buffer::{SplitBufferSizeLayoutF64Allocator, __split_buffer};
use crate::lib::vector::{
    VectorBenchmarkInstance, VectorBenchmarkReporterRun, VectorBenchmarkRunner, VectorBigO, VectorCacheInfo,
    VectorConstructTransactionBenchmarkReporterRun, VectorConstructTransactionBigO,
    VectorConstructTransactionIsizeVectorAllocator, VectorConstructTransactionThread, VectorF64Allocator,
    VectorIsizeVectorAllocator, VectorLayoutBenchmarkReporterRun, VectorLayoutF64Allocator,
};
use crate::test_::benchmarks::cpp::copies::lib::memory::__uninitialized_allocator_copy;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporterRun;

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

impl rt::Destroy for VectorConstructTransactionIsizeVectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionIsizeVectorAllocator) {
        VectorConstructTransactionIsizeVectorAllocator::destroy(this)
    }
}

impl VectorBenchmarkReporterRun {
    #[inline]
    pub unsafe fn insert_with_last_benchmark_reporter_run(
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
            distance_4::<__wrap_iter<*mut BenchmarkReporterRun>, *mut BenchmarkReporterRun>(__first, __last),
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
            VectorLayoutBenchmarkReporterRun::__alloc(&raw mut (*this).__layout),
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
        let mut p = VectorLayoutBenchmarkReporterRun::__begin_ptr(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<BenchmarkReporterRun>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= VectorLayoutBenchmarkReporterRun::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = VectorLayoutBenchmarkReporterRun::__end_ptr(&raw mut (*this).__layout);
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
                        Self::__move_range_ptr(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_ptr___wrap_iter(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_ptr(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_ptr___wrap_iter(this, __first, __n, p);
                }
            } else {
                rt::object!(
                    v = __split_buffer::<BenchmarkReporterRun>::construct(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, VectorLayoutBenchmarkReporterRun::__begin_ptr(&raw mut (*this).__layout))
                            as usize,
                        *VectorLayoutBenchmarkReporterRun::__alloc(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<BenchmarkReporterRun>::__construct_at_end_with_size_benchmark_reporter_run(
                    v,
                    __first,
                    __n as usize,
                );
                p = VectorLayoutBenchmarkReporterRun::__relocate_with_pivot_split_buffer_ref(
                    &raw mut (*this).__layout,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }
}

impl rt::Destroy for VectorBenchmarkReporterRun {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBenchmarkReporterRun) { VectorBenchmarkReporterRun::destroy_2(this) }
}

impl rt::Destroy for VectorBigO {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBigO) { VectorBigO::destroy(this) }
}

impl rt::Destroy for VectorCacheInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorCacheInfo) { VectorCacheInfo::destroy_2(this) }
}

impl rt::Destroy for VectorBenchmarkInstance {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBenchmarkInstance) { VectorBenchmarkInstance::destroy_2(this) }
}

impl rt::Destroy for VectorBenchmarkRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBenchmarkRunner) { VectorBenchmarkRunner::destroy_2(this) }
}

impl rt::Destroy for VectorIsizeVectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorIsizeVectorAllocator) { VectorIsizeVectorAllocator::destroy_2(this) }
}

impl VectorF64Allocator {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_counter(this: *mut Self, __args: *const Counter) -> *mut f64 {
        rt::object!(
            v = __split_buffer::<f64>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutF64Allocator::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutF64Allocator::end(v as *mut SplitBufferSizeLayoutF64Allocator);
        allocator_traits::<allocator<f64>>::construct_f64(
            *VectorLayoutF64Allocator::__alloc(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutF64Allocator::__set_sentinel(v as *mut SplitBufferSizeLayoutF64Allocator, end);
        VectorLayoutF64Allocator::__relocate(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_counter(this: *mut Self, __args: *const Counter) -> *mut f64 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<f64>>::construct_f64(
                *VectorLayoutF64Allocator::__alloc(&raw mut (*this).__layout),
                VectorLayoutF64Allocator::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutF64Allocator::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_counter(this, __args);
        }
        VectorLayoutF64Allocator::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}
