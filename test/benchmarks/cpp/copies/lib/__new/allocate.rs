//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__new/allocate.h

use crate::lib::__new::allocate::__Cr___is_overaligned_for_new_usize_e19b5;
use crate::lib::__utility::element_count::__element_count;
use crate::src::copies::lib::__vector::vector::vector_isize;
use crate::test_::benchmarks::cpp::copies::lib::__memory::unique_ptr::unique_ptr_Benchmark;
use crate::test_::benchmarks::cpp::copies::lib::__tree::{
    __tree_node_1bea, __tree_node_3459, __tree_node_8d61, __tree_node_d867,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_Run;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{BigO, Statistics};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::CPUInfo_CacheInfo;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::BenchmarkRunner;

#[inline]
pub unsafe fn __libcpp_allocate_Run(__n: __element_count, __align: usize) -> *mut BenchmarkReporter_Run {
    let size: usize = __n.wrapping_mul(size_of::<BenchmarkReporter_Run>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut BenchmarkReporter_Run;
    }
    rt::operator_new(size) as *mut BenchmarkReporter_Run
}

#[inline]
pub unsafe fn __libcpp_allocate_BigO(__n: __element_count, __align: usize) -> *mut BigO {
    let size: usize = __n.wrapping_mul(size_of::<BigO>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut BigO;
    }
    rt::operator_new(size) as *mut BigO
}

#[inline]
pub unsafe fn __libcpp_allocate_CacheInfo(__n: __element_count, __align: usize) -> *mut CPUInfo_CacheInfo {
    let size: usize = __n.wrapping_mul(size_of::<CPUInfo_CacheInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut CPUInfo_CacheInfo;
    }
    rt::operator_new(size) as *mut CPUInfo_CacheInfo
}

#[inline]
pub unsafe fn __libcpp_allocate_BenchmarkInstance(__n: __element_count, __align: usize) -> *mut BenchmarkInstance {
    let size: usize = __n.wrapping_mul(size_of::<BenchmarkInstance>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut BenchmarkInstance;
    }
    rt::operator_new(size) as *mut BenchmarkInstance
}

#[inline]
pub unsafe fn __libcpp_allocate_BenchmarkRunner(__n: __element_count, __align: usize) -> *mut BenchmarkRunner {
    let size: usize = __n.wrapping_mul(size_of::<BenchmarkRunner>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut BenchmarkRunner;
    }
    rt::operator_new(size) as *mut BenchmarkRunner
}

#[inline]
pub unsafe fn __libcpp_allocate_Statistics(__n: __element_count, __align: usize) -> *mut Statistics {
    let size: usize = __n.wrapping_mul(size_of::<Statistics>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Statistics;
    }
    rt::operator_new(size) as *mut Statistics
}

#[inline]
pub unsafe fn __libcpp_allocate_2d6e(__n: __element_count, __align: usize) -> *mut __tree_node_1bea {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_1bea>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_1bea;
    }
    rt::operator_new(size) as *mut __tree_node_1bea
}

#[inline]
pub unsafe fn __libcpp_allocate_d0a6(__n: __element_count, __align: usize) -> *mut __tree_node_d867 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_d867>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_d867;
    }
    rt::operator_new(size) as *mut __tree_node_d867
}

#[inline]
pub unsafe fn __libcpp_allocate_bd59(__n: __element_count, __align: usize) -> *mut __tree_node_3459 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_3459>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_3459;
    }
    rt::operator_new(size) as *mut __tree_node_3459
}

#[inline]
pub unsafe fn __libcpp_allocate_4980(__n: __element_count, __align: usize) -> *mut __tree_node_8d61 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_8d61>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_8d61;
    }
    rt::operator_new(size) as *mut __tree_node_8d61
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_Benchmark(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_Benchmark {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Benchmark>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_Benchmark;
    }
    rt::operator_new(size) as *mut unique_ptr_Benchmark
}

#[inline]
pub unsafe fn __libcpp_allocate_vector_isize(__n: __element_count, __align: usize) -> *mut vector_isize {
    let size: usize = __n.wrapping_mul(size_of::<vector_isize>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut vector_isize;
    }
    rt::operator_new(size) as *mut vector_isize
}

#[inline]
pub unsafe fn __libcpp_deallocate_Run(__ptr: *mut BenchmarkReporter_Run, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<BenchmarkReporter_Run>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_BigO(__ptr: *mut BigO, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<BigO>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_CacheInfo(__ptr: *mut CPUInfo_CacheInfo, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<CPUInfo_CacheInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_BenchmarkInstance(
    __ptr: *mut BenchmarkInstance,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<BenchmarkInstance>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_BenchmarkRunner(__ptr: *mut BenchmarkRunner, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<BenchmarkRunner>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Statistics(__ptr: *mut Statistics, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Statistics>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_bca0(__ptr: *mut __tree_node_1bea, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_1bea>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b816(__ptr: *mut __tree_node_d867, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_d867>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d6a8(__ptr: *mut __tree_node_3459, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_3459>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_3120(__ptr: *mut __tree_node_8d61, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_8d61>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_Benchmark(
    __ptr: *mut unique_ptr_Benchmark,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Benchmark>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_vector_isize(__ptr: *mut vector_isize, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<vector_isize>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}
