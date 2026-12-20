// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__split_buffer

use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{allocator, allocator_traits, default_delete, unique_ptr};
use crate::lib::split_buffer::{
    SplitBufferConstructTransactionBenchmarkReporterRun, SplitBufferConstructTransactionF64, __split_buffer,
    __split_buffer_size_layout,
};
use crate::lib::vector::vector;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::Benchmark;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporterRun;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::Statistics;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::CacheInfo;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::BenchmarkRunner;

impl rt::Destroy for SplitBufferConstructTransactionBenchmarkReporterRun {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionBenchmarkReporterRun) {
        SplitBufferConstructTransactionBenchmarkReporterRun::destroy::<
            __split_buffer_size_layout<__split_buffer<BenchmarkReporterRun>, BenchmarkReporterRun>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionF64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionF64) {
        SplitBufferConstructTransactionF64::destroy::<__split_buffer_size_layout<__split_buffer<f64>, f64>>(this)
    }
}

/// `__split_buffer` is a contiguous array data structure. It may hold spare capacity at both ends of
/// the sequence. This allows for a `__split_buffer` to grow from both the front and the back without
/// relocating its contents until it runs out of room. This characteristic sets it apart from
/// `std::vector`, which only holds spare capacity at its end. As such, `__split_buffer` is useful
/// for implementing both `std::vector` and `std::deque`.
///
/// The sequence is stored as a contiguous chunk of memory delimited by the following "pointers" (`o` denotes
/// uninitialized memory and `x` denotes a valid object):
///
///     |oooooooooooooooooooxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxoooooooooooooooooooooooo|
///      ^                  ^                                    ^                       ^
///  __front_cap_        __begin_                              __end_               __back_cap_
///
/// The range [__front_cap_, __begin_) contains uninitialized memory. It is referred to as the "front spare capacity".
/// The range [__begin_, __end_) contains valid objects. It is referred to as the "valid range".
/// The range [__end_, __back_cap_) contains uninitialized memory. It is referred to as the "back spare capacity".
///
/// The layout of `__split_buffer` is determined by the `_Layout` template template parameter. This
/// `_Layout` allows the above pointers to be stored as different representations, such as integer
/// offsets. A layout class template must provide the following interface:
///
///    template<class _Tp, class _Allocator, class _Layout>
///    class __layout {
///    protected:
///      using value_type                     = _Tp;
///      using allocator_type                 = _Allocator;
///      using __alloc_traits                 = allocator_traits<allocator_type>;
///      using reference                      = value_type&;
///      using const_reference                = const value_type&;
///      using size_type                      = typename __alloc_traits::size_type;
///      using difference_type                = typename __alloc_traits::difference_type;
///      using pointer                        = typename __alloc_traits::pointer;
///      using const_pointer                  = typename __alloc_traits::const_pointer;
///      using iterator                       = pointer;
///      using const_iterator                 = const_pointer;
///      using __sentinel_type                = /* type that represents the layout's sentinel */;
///
///    public:
///      __layout() = default;
///      explicit __layout(const allocator_type&);
///
///      pointer __front_cap();
///      const_pointer __front_cap() const;
///
///      pointer begin();
///      const_pointer begin() const;
///
///      pointer end();
///      pointer end() const;
///
///      size_type size() const;
///      bool empty() const;
///      size_type capacity() const;
///
///      allocator_type& __get_allocator();
///      allocator_type const& __get_allocator() const;
///
///      __sentinel_type __raw_sentinel() const;
///      __sentinel_type __raw_capacity() const;
///
///      void __set_data(pointer);
///      void __set_valid_range(pointer __begin, pointer __end);
///      void __set_valid_range(pointer __begin, size_type __size);
///      void __set_sentinel(pointer __end);
///      void __set_sentinel(size_type __size);
///
///      void __set_capacity(size_type __capacity);
///      void __set_capacity(pointer __capacity);
///
///      size_type __front_spare() const;
///      size_type __back_spare() const;
///
///      reference back();
///      const_reference back() const;
///
///      template<class _OtherLayout>
///      void __swap_without_allocator(_OtherLayout&);
///      void swap(__layout&);
///
///      void __reset();
///      void __copy_without_alloc(__layout const&);
///    };
impl rt::Destroy for __split_buffer<BenchmarkReporterRun> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BenchmarkReporterRun>) {
        __split_buffer::<BenchmarkReporterRun>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<CacheInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CacheInfo>) { __split_buffer::<CacheInfo>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<BenchmarkInstance> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BenchmarkInstance>) {
        __split_buffer::<BenchmarkInstance>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<BenchmarkRunner> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BenchmarkRunner>) {
        __split_buffer::<BenchmarkRunner>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<Statistics> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Statistics>) { __split_buffer::<Statistics>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<unique_ptr<Benchmark, default_delete<Benchmark>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Benchmark, default_delete<Benchmark>>>) {
        __split_buffer::<unique_ptr<Benchmark, default_delete<Benchmark>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<vector<isize, allocator<isize>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<vector<isize, allocator<isize>>>) {
        __split_buffer::<vector<isize, allocator<isize>>>::destroy_2::<()>(this)
    }
}

impl __split_buffer<BenchmarkReporterRun> {
    #[inline]
    pub unsafe fn __construct_at_end_with_size_benchmark_reporter_run(
        this: *mut Self,
        mut __first: __wrap_iter<*mut BenchmarkReporterRun>,
        __n: usize,
    ) {
        rt::scoped!(
            SplitBufferConstructTransactionBenchmarkReporterRun,
            tx = SplitBufferConstructTransactionBenchmarkReporterRun::new(
                this,
                __split_buffer_size_layout::<__split_buffer<BenchmarkReporterRun>, BenchmarkReporterRun>::end(
                    this as *mut __split_buffer_size_layout<__split_buffer<BenchmarkReporterRun>, BenchmarkReporterRun>
                ),
                __n
            )
        );
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<BenchmarkReporterRun>>::construct_allocator_11(*__split_buffer_size_layout::<__split_buffer<BenchmarkReporterRun>, BenchmarkReporterRun>::__get_allocator(this as *mut __split_buffer_size_layout<__split_buffer<BenchmarkReporterRun>, BenchmarkReporterRun>), tx.__pos, __first.deref());
            tx.__pos = tx.__pos.add(1);
            __wrap_iter::<*mut BenchmarkReporterRun>::inc(&raw mut __first);
        }
    }
}
