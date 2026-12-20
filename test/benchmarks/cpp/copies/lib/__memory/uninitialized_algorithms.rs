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

use crate::lib::__algorithm::unwrap_iter::{__Cr___rewrap_iter_T_T_75_3dc93, __Cr___unwrap_iter_T_62_5a597};
use crate::lib::__algorithm::unwrap_range::__Cr___unwrap_range_T_T_35_4158b;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::uninitialized_algorithms::{
    _AllocatorDestroyRangeReverse_8874, _AllocatorDestroyRangeReverse_94a1, _AllocatorDestroyRangeReverse_a7f8,
    _AllocatorDestroyRangeReverse_allocator_Run_Run_ptr, _AllocatorDestroyRangeReverse_d051,
};
use crate::lib::__utility::exception_guard::{__Cr___make_exception_guard_T_135_366b1, __exception_guard_noexceptions};
use crate::test_::benchmarks::cpp::copies::lib::__memory::destroy::{
    __allocator_destroy_0073, __allocator_destroy_0922, __allocator_destroy_326d, __allocator_destroy_6a68,
    __allocator_destroy_allocator_Run_Run_ptr_Run_ptr,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_Run;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::Statistics;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::CPUInfo_CacheInfo;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::BenchmarkRunner;

/// Copy-construct [__first1, __last1) in [__first2, __first2 + N), where N is distance(__first1, __last1).
///
/// The caller has to ensure that __first2 can hold at least N uninitialized elements. If an exception is thrown the
/// already copied elements are destroyed in reverse order of their construction.
#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_Run_67c9(
    __alloc: *mut allocator<BenchmarkReporter_Run>,
    mut __first1: *mut BenchmarkReporter_Run,
    __last1: *mut BenchmarkReporter_Run,
    mut __first2: *mut BenchmarkReporter_Run,
) -> *mut BenchmarkReporter_Run {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_Run_Run_ptr>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_Run_Run_ptr>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_Run_Run_ptr::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<BenchmarkReporter_Run>>::__Cr_construct_Run_Run_ref_0_allocator_Run_ref_Run_ptr_Run_ref_361_66bf0(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_Run_Run_ptr>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_Run_0434(
    __alloc: *mut allocator<BenchmarkReporter_Run>,
    __first1: __wrap_iter<*mut BenchmarkReporter_Run>,
    __last1: __wrap_iter<*mut BenchmarkReporter_Run>,
    __first2: *mut BenchmarkReporter_Run,
) -> *mut BenchmarkReporter_Run {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_4158b::<*mut BenchmarkReporter_Run>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_Run_67c9(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut BenchmarkReporter_Run>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<BenchmarkReporter_Run>(__first2, result)
}

/// __uninitialized_allocator_relocate relocates the objects in [__first, __last) into __result.
/// Relocation means that the objects in [__first, __last) are placed into __result as-if by move-construct and destroy,
/// except that the move constructor and destructor may never be called if they are known to be equivalent to a memcpy.
///
/// Preconditions:  __result doesn't contain any objects and [__first, __last) contains objects
/// Postconditions: __result contains the objects from [__first, __last) and
///                 [__first, __last) doesn't contain any objects
///
/// The strong exception guarantee is provided if any of the following are true:
/// - is_nothrow_move_constructible<_ValueType>
/// - is_copy_constructible<_ValueType>
/// - __is_trivially_relocatable_v<_ValueType>
#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Run_Run_ptr(
    __alloc: *mut allocator<BenchmarkReporter_Run>,
    __first: *mut BenchmarkReporter_Run,
    __last: *mut BenchmarkReporter_Run,
    mut __result: *mut BenchmarkReporter_Run,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_Run_Run_ptr>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_Run_Run_ptr>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_Run_Run_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<BenchmarkReporter_Run>>::construct_Run_Run_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_Run_Run_ptr>::__complete(
            &raw mut guard,
        );
        __allocator_destroy_allocator_Run_Run_ptr_Run_ptr(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3bd2(
    __alloc: *mut allocator<CPUInfo_CacheInfo>,
    __first: *mut CPUInfo_CacheInfo,
    __last: *mut CPUInfo_CacheInfo,
    mut __result: *mut CPUInfo_CacheInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_a7f8>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_a7f8>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_a7f8::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<CPUInfo_CacheInfo>>::construct_CacheInfo_CacheInfo_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_a7f8>::__complete(&raw mut guard);
        __allocator_destroy_326d(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_5c1d(
    __alloc: *mut allocator<BenchmarkInstance>,
    __first: *mut BenchmarkInstance,
    __last: *mut BenchmarkInstance,
    mut __result: *mut BenchmarkInstance,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_d051>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_d051>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_d051::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<BenchmarkInstance>>::construct_8abe(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_d051>::__complete(&raw mut guard);
        __allocator_destroy_0073(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a0e2(
    __alloc: *mut allocator<BenchmarkRunner>,
    __first: *mut BenchmarkRunner,
    __last: *mut BenchmarkRunner,
    mut __result: *mut BenchmarkRunner,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_8874>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_8874>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_8874::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<BenchmarkRunner>>::construct_BenchmarkRunner_47bb(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_8874>::__complete(&raw mut guard);
        __allocator_destroy_0922(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_4d6a(
    __alloc: *mut allocator<Statistics>,
    __first: *mut Statistics,
    __last: *mut Statistics,
    mut __result: *mut Statistics,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_94a1>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_94a1>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_94a1::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<Statistics>>::construct_Statistics_Statistics_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_94a1>::__complete(&raw mut guard);
        __allocator_destroy_6a68(__alloc, __first, __last);
    }
}
