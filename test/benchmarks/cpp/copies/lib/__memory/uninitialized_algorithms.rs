// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/uninitialized_algorithms.h

use crate::src::copies::lib::__algorithm::unwrap_iter::__unwrap_iter_isize_ptr_ab0b;
use crate::src::copies::lib::__memory::allocator::allocator_isize;
use crate::src::copies::lib::__vector::vector::vector_isize;
use crate::test_::benchmarks::cpp::copies::lib::__algorithm::copy::{
    copy_const_BigO_ptr_BigO_ptr, copy_const_isize_ptr_isize_ptr,
};
use crate::test_::benchmarks::cpp::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_BigO_ptr_5c9c, __rewrap_iter_Run_ptr_Run_ptr_ea8d, __rewrap_iter_isize_ptr_2f67,
    __unwrap_iter_BigO_ptr_3c99, __unwrap_iter_Run_ptr_eb39,
};
use crate::test_::benchmarks::cpp::copies::lib::__algorithm::unwrap_range::{
    __unwrap_range_01cf, __unwrap_range_const_BigO_ptr_const_BigO_ptr, __unwrap_range_const_isize_ptr_const_isize_ptr,
};
use crate::test_::benchmarks::cpp::copies::lib::__iterator::wrap_iter::__wrap_iter_Run_ptr;
use crate::test_::benchmarks::cpp::copies::lib::__memory::allocator::{
    allocator_BenchmarkInstance, allocator_BenchmarkRunner, allocator_BigO, allocator_CacheInfo, allocator_Run,
    allocator_Statistics, allocator_unique_ptr_Benchmark, allocator_vector_isize,
};
use crate::test_::benchmarks::cpp::copies::lib::__memory::allocator_traits::{
    allocator_traits_allocator_BenchmarkInstance, allocator_traits_allocator_BenchmarkRunner,
    allocator_traits_allocator_CacheInfo, allocator_traits_allocator_Run, allocator_traits_allocator_Statistics,
};
use crate::test_::benchmarks::cpp::copies::lib::__memory::destroy::{
    __allocator_destroy_0073, __allocator_destroy_0922, __allocator_destroy_326d, __allocator_destroy_6a68,
    __allocator_destroy_allocator_Run_Run_ptr_Run_ptr,
};
use crate::test_::benchmarks::cpp::copies::lib::__memory::pointer_traits::{
    __to_address_BenchmarkInstance, __to_address_BenchmarkRunner, __to_address_CacheInfo, __to_address_Run,
    __to_address_Statistics, __to_address_unique_ptr_Benchmark, __to_address_vector_isize,
};
use crate::test_::benchmarks::cpp::copies::lib::__memory::unique_ptr::unique_ptr_Benchmark;
use crate::test_::benchmarks::cpp::copies::lib::__utility::exception_guard::{
    __exception_guard_noexceptions_243d, __exception_guard_noexceptions_29b3, __exception_guard_noexceptions_6923,
    __exception_guard_noexceptions_8ab2, __exception_guard_noexceptions_bb79, __make_exception_guard_0e9a,
    __make_exception_guard_26cd, __make_exception_guard_2d06, __make_exception_guard_5acd, __make_exception_guard_d321,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_Run;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{BigO, Statistics};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::CPUInfo_CacheInfo;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::BenchmarkRunner;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_Run_Run_ptr {
    pub __alloc_: *mut allocator_Run,
    pub __first_: *mut *mut BenchmarkReporter_Run,
    pub __last_: *mut *mut BenchmarkReporter_Run,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_a7f8 {
    pub __alloc_: *mut allocator_CacheInfo,
    pub __first_: *mut *mut CPUInfo_CacheInfo,
    pub __last_: *mut *mut CPUInfo_CacheInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_d051 {
    pub __alloc_: *mut allocator_BenchmarkInstance,
    pub __first_: *mut *mut BenchmarkInstance,
    pub __last_: *mut *mut BenchmarkInstance,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_8874 {
    pub __alloc_: *mut allocator_BenchmarkRunner,
    pub __first_: *mut *mut BenchmarkRunner,
    pub __last_: *mut *mut BenchmarkRunner,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_94a1 {
    pub __alloc_: *mut allocator_Statistics,
    pub __first_: *mut *mut Statistics,
    pub __last_: *mut *mut Statistics,
}

impl _AllocatorDestroyRangeReverse_allocator_Run_Run_ptr {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_Run,
        __first: *mut *mut BenchmarkReporter_Run,
        __last: *mut *mut BenchmarkReporter_Run,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_a7f8 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_CacheInfo,
        __first: *mut *mut CPUInfo_CacheInfo,
        __last: *mut *mut CPUInfo_CacheInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_d051 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_BenchmarkInstance,
        __first: *mut *mut BenchmarkInstance,
        __last: *mut *mut BenchmarkInstance,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_8874 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_BenchmarkRunner,
        __first: *mut *mut BenchmarkRunner,
        __last: *mut *mut BenchmarkRunner,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_94a1 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_Statistics,
        __first: *mut *mut Statistics,
        __last: *mut *mut Statistics,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

// Copy-construct [__first1, __last1) in [__first2, __first2 + N), where N is distance(__first1, __last1).
//
// The caller has to ensure that __first2 can hold at least N uninitialized elements. If an exception is thrown the
// already copied elements are destroyed in reverse order of their construction.
#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_Run_67c9(
    __alloc: *mut allocator_Run,
    mut __first1: *mut BenchmarkReporter_Run,
    __last1: *mut BenchmarkReporter_Run,
    mut __first2: *mut BenchmarkReporter_Run,
) -> *mut BenchmarkReporter_Run {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_8ab2);
    __make_exception_guard_0e9a(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_Run_Run_ptr::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_Run::__Cr_construct_Run_Run_ref_0_allocator_Run_ref_Run_ptr_Run_ref_361_66bf0(
            *__alloc,
            __to_address_Run(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_8ab2::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_BigO_const_BigO_BigO_0(
    p1: allocator_BigO,
    __first1: *const BigO,
    __last1: *const BigO,
    __first2: *mut BigO,
) -> *mut BigO {
    copy_const_BigO_ptr_BigO_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_isize_7168(
    p1: allocator_isize,
    __first1: *const isize,
    __last1: *const isize,
    __first2: *mut isize,
) -> *mut isize {
    copy_const_isize_ptr_isize_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_Run_0434(
    __alloc: *mut allocator_Run,
    __first1: __wrap_iter_Run_ptr,
    __last1: __wrap_iter_Run_ptr,
    __first2: *mut BenchmarkReporter_Run,
) -> *mut BenchmarkReporter_Run {
    let unwrapped_range = __unwrap_range_01cf(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_Run_67c9(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_Run_ptr_eb39(__first2),
    );
    __rewrap_iter_Run_ptr_Run_ptr_ea8d(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_BigO_74a4(
    __alloc: allocator_BigO,
    __first1: *const BigO,
    __last1: *const BigO,
    __first2: *mut BigO,
) -> *mut BigO {
    let unwrapped_range = __unwrap_range_const_BigO_ptr_const_BigO_ptr(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_BigO_const_BigO_BigO_0(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_BigO_ptr_3c99(__first2),
    );
    __rewrap_iter_BigO_ptr_5c9c(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_isize_7af5(
    __alloc: allocator_isize,
    __first1: *const isize,
    __last1: *const isize,
    __first2: *mut isize,
) -> *mut isize {
    let unwrapped_range = __unwrap_range_const_isize_ptr_const_isize_ptr(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_isize_7168(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_isize_ptr_ab0b(__first2),
    );
    __rewrap_iter_isize_ptr_2f67(__first2, result)
}

// __uninitialized_allocator_relocate relocates the objects in [__first, __last) into __result.
// Relocation means that the objects in [__first, __last) are placed into __result as-if by move-construct and destroy,
// except that the move constructor and destructor may never be called if they are known to be equivalent to a memcpy.
//
// Preconditions:  __result doesn't contain any objects and [__first, __last) contains objects
// Postconditions: __result contains the objects from [__first, __last) and
//                 [__first, __last) doesn't contain any objects
//
// The strong exception guarantee is provided if any of the following are true:
// - is_nothrow_move_constructible<_ValueType>
// - is_copy_constructible<_ValueType>
// - __is_trivially_relocatable_v<_ValueType>
#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Run_Run_ptr(
    __alloc: *mut allocator_Run,
    __first: *mut BenchmarkReporter_Run,
    __last: *mut BenchmarkReporter_Run,
    mut __result: *mut BenchmarkReporter_Run,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_8ab2);
        __make_exception_guard_0e9a(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_Run_Run_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_Run::construct_Run_Run_0(*__alloc, __to_address_Run(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_8ab2::__complete(&raw mut guard);
        __allocator_destroy_allocator_Run_Run_ptr_Run_ptr(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3bd2(
    __alloc: *mut allocator_CacheInfo,
    __first: *mut CPUInfo_CacheInfo,
    __last: *mut CPUInfo_CacheInfo,
    mut __result: *mut CPUInfo_CacheInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_6923);
        __make_exception_guard_d321(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_a7f8::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_CacheInfo::construct_CacheInfo_CacheInfo_0(
                *__alloc,
                __to_address_CacheInfo(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_6923::__complete(&raw mut guard);
        __allocator_destroy_326d(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_5c1d(
    __alloc: *mut allocator_BenchmarkInstance,
    __first: *mut BenchmarkInstance,
    __last: *mut BenchmarkInstance,
    mut __result: *mut BenchmarkInstance,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_243d);
        __make_exception_guard_5acd(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_d051::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_BenchmarkInstance::construct_8abe(
                *__alloc,
                __to_address_BenchmarkInstance(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_243d::__complete(&raw mut guard);
        __allocator_destroy_0073(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a0e2(
    __alloc: *mut allocator_BenchmarkRunner,
    __first: *mut BenchmarkRunner,
    __last: *mut BenchmarkRunner,
    mut __result: *mut BenchmarkRunner,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_29b3);
        __make_exception_guard_26cd(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_8874::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_BenchmarkRunner::construct_BenchmarkRunner_47bb(
                *__alloc,
                __to_address_BenchmarkRunner(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_29b3::__complete(&raw mut guard);
        __allocator_destroy_0922(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_4d6a(
    __alloc: *mut allocator_Statistics,
    __first: *mut Statistics,
    __last: *mut Statistics,
    mut __result: *mut Statistics,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_bb79);
        __make_exception_guard_2d06(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_94a1::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_Statistics::construct_Statistics_Statistics_0(
                *__alloc,
                __to_address_Statistics(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_bb79::__complete(&raw mut guard);
        __allocator_destroy_6a68(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_6d59(
    __alloc: *mut allocator_unique_ptr_Benchmark,
    __first: *mut unique_ptr_Benchmark,
    __last: *mut unique_ptr_Benchmark,
    __result: *mut unique_ptr_Benchmark,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_Benchmark(__result) as *mut rt::c_void,
        __to_address_unique_ptr_Benchmark(__first) as *const rt::c_void,
        size_of::<unique_ptr_Benchmark>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_2808(
    __alloc: *mut allocator_vector_isize,
    __first: *mut vector_isize,
    __last: *mut vector_isize,
    __result: *mut vector_isize,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_vector_isize(__result) as *mut rt::c_void,
        __to_address_vector_isize(__first) as *const rt::c_void,
        size_of::<vector_isize>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}
