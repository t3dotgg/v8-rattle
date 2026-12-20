//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector.h

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__thread::thread::thread;
use crate::lib::__type_traits::integral_constant::true_type;
use crate::lib::stdexcept::__Cr___throw_length_error_i8_ptr_ab1ed;
use crate::lib::string::string;
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_isize_ptr;
use crate::src::copies::lib::__memory::allocate_at_least::__allocate_at_least_allocator_thread_d177;
use crate::src::copies::lib::__memory::allocator_traits::{
    allocator_traits_allocator_f64, allocator_traits_allocator_isize, allocator_traits_allocator_pair_string_f64,
    allocator_traits_allocator_thread,
};
use crate::src::copies::lib::__memory::pointer_traits::{
    __to_address_f64, __to_address_pair_string_f64, __to_address_thread,
};
use crate::src::copies::lib::__split_buffer::{
    __split_buffer_f64_6d1d, __split_buffer_isize_35d5, __split_buffer_pair_string_f64_6436,
    __split_buffer_size_layout_3bb9, __split_buffer_size_layout_67a5,
};
use crate::src::copies::lib::__utility::exception_guard::{
    __Cr___exception_guard_noexceptions___destroy_vector_8d8d4,
    __Cr___make_exception_guard___destroy_vector___destroy_vector_135_58012,
};
use crate::src::copies::lib::__utility::pair::{pair_isize_isize, pair_string_f64};
use crate::src::copies::lib::__vector::layout::{
    __vector_layout_f64_allocator_f64, __vector_layout_isize_allocator_isize, __vector_layout_pair_string_f64_63a3,
    __vector_layout_thread_allocator_thread,
};
use crate::src::copies::lib::__vector::vector::{
    vector_f64, vector_f64__ConstructTransaction, vector_isize, vector_isize__ConstructTransaction,
    vector_isize___destroy_vector, vector_pair_string_f64, vector_pair_string_f64__ConstructTransaction, vector_thread,
    vector_thread__ConstructTransaction, vector_thread___destroy_vector,
};
use crate::test_::benchmarks::cpp::copies::lib::__algorithm::copy_n::__copy_n_3ccb;
use crate::test_::benchmarks::cpp::copies::lib::__algorithm::move_backward::move_backward_Run_ptr_Run_ptr;
use crate::test_::benchmarks::cpp::copies::lib::__iterator::distance::distance___wrap_iter_Run_ptr;
use crate::test_::benchmarks::cpp::copies::lib::__iterator::next::next___wrap_iter_Run_ptr_0;
use crate::test_::benchmarks::cpp::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_BenchmarkInstance_ptr, __wrap_iter_BenchmarkRunner_ptr, __wrap_iter_BigO_ptr,
    __wrap_iter_CacheInfo_ptr, __wrap_iter_Run_ptr, __wrap_iter_Statistics_ptr,
    __wrap_iter_const_BenchmarkInstance_ptr, __wrap_iter_const_CacheInfo_ptr, __wrap_iter_const_Run_ptr,
    __wrap_iter_const_Statistics_ptr, __wrap_iter_const_vector_isize_ptr, __wrap_iter_unique_ptr_Benchmark_ptr,
    __wrap_iter_vector_isize_ptr, op_sub_Run_ptr___wrap_iter_const_Run_ptr_ref,
};
use crate::test_::benchmarks::cpp::copies::lib::__memory::allocate_at_least::{
    __allocate_at_least_allocator_BigO_d69b, __allocate_at_least_bb55,
};
use crate::test_::benchmarks::cpp::copies::lib::__memory::allocator_traits::{
    allocator_traits_allocator_BenchmarkInstance, allocator_traits_allocator_BenchmarkRunner,
    allocator_traits_allocator_BigO, allocator_traits_allocator_CacheInfo, allocator_traits_allocator_Run,
    allocator_traits_allocator_Statistics, allocator_traits_allocator_unique_ptr_Benchmark,
    allocator_traits_allocator_vector_isize,
};
use crate::test_::benchmarks::cpp::copies::lib::__memory::pointer_traits::{
    __to_address_BenchmarkInstance, __to_address_BenchmarkRunner, __to_address_CacheInfo, __to_address_Run,
    __to_address_Statistics, __to_address_unique_ptr_Benchmark, __to_address_vector_isize,
};
use crate::test_::benchmarks::cpp::copies::lib::__memory::uninitialized_algorithms::{
    __uninitialized_allocator_copy_allocator_BigO_74a4, __uninitialized_allocator_copy_allocator_Run_0434,
    __uninitialized_allocator_copy_allocator_isize_7af5,
};
use crate::test_::benchmarks::cpp::copies::lib::__memory::unique_ptr::unique_ptr_Benchmark;
use crate::test_::benchmarks::cpp::copies::lib::__split_buffer::{
    __split_buffer_4c01, __split_buffer_BenchmarkRunner_10a1, __split_buffer_CacheInfo_6125, __split_buffer_Run_1acd,
    __split_buffer_Statistics_6bb6, __split_buffer_e035, __split_buffer_size_layout_3c49,
    __split_buffer_size_layout_47fd, __split_buffer_size_layout_76f2, __split_buffer_size_layout_8809,
    __split_buffer_size_layout_a31b, __split_buffer_size_layout_ba6f, __split_buffer_size_layout_e946,
    __split_buffer_vector_isize_8556,
};
use crate::test_::benchmarks::cpp::copies::lib::__utility::exception_guard::{
    __Cr___exception_guard_noexceptions___destroy_vector_69027,
    __Cr___exception_guard_noexceptions___destroy_vector_7ac87,
    __Cr___exception_guard_noexceptions___destroy_vector_fe1ae,
    __Cr___make_exception_guard___destroy_vector___destroy_vector_135_474a4,
    __Cr___make_exception_guard___destroy_vector___destroy_vector_135_53402,
    __Cr___make_exception_guard___destroy_vector___destroy_vector_135_e24b5,
};
use crate::test_::benchmarks::cpp::copies::lib::__vector::layout::{
    __vector_layout_3d6f, __vector_layout_BenchmarkRunner_13a6, __vector_layout_BigO_allocator_BigO,
    __vector_layout_CacheInfo_allocator_CacheInfo, __vector_layout_Run_allocator_Run,
    __vector_layout_Statistics_allocator_Statistics, __vector_layout_f05f, __vector_layout_pair_isize_isize_8c42,
    __vector_layout_vector_isize_11af,
};
use crate::test_::benchmarks::cpp::copies::lib::initializer_list::{initializer_list_BigO, initializer_list_isize};
use crate::test_::common::copies::lib::__iterator::wrap_iter::__wrap_iter_const_isize_ptr;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::{
    BenchmarkReporter_PerFamilyRunReports, BenchmarkReporter_Run,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{BigO, StatisticUnit, Statistics};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::CPUInfo_CacheInfo;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::BenchmarkRunner;
use crate::third_party::google_benchmark_chrome::src::src::perf_counters::PerfCountersMeasurement;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Run {
    pub __layout_: __vector_layout_Run_allocator_Run,
}

impl rt::Destroy for vector_Run {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Run) { vector_Run::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_BigO {
    pub __layout_: __vector_layout_BigO_allocator_BigO,
}

impl rt::Destroy for vector_BigO {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_BigO) { vector_BigO::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_CacheInfo {
    pub __layout_: __vector_layout_CacheInfo_allocator_CacheInfo,
}

impl rt::Destroy for vector_CacheInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_CacheInfo) { vector_CacheInfo::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_BenchmarkInstance {
    pub __layout_: __vector_layout_3d6f,
}

impl rt::Destroy for vector_BenchmarkInstance {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_BenchmarkInstance) { vector_BenchmarkInstance::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_BenchmarkRunner {
    pub __layout_: __vector_layout_BenchmarkRunner_13a6,
}

impl rt::Destroy for vector_BenchmarkRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_BenchmarkRunner) { vector_BenchmarkRunner::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Statistics {
    pub __layout_: __vector_layout_Statistics_allocator_Statistics,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_pair_isize_isize {
    pub __layout_: __vector_layout_pair_isize_isize_8c42,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_Benchmark {
    pub __layout_: __vector_layout_f05f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_vector_isize {
    pub __layout_: __vector_layout_vector_isize_11af,
}

impl rt::Destroy for vector_vector_isize {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_isize) { vector_vector_isize::dtor(this) }
}

impl vector_Run {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_Run_allocator_Run::new() } }
}

impl vector_CacheInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_CacheInfo_allocator_CacheInfo::new() } }
}

impl vector_BenchmarkInstance {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_3d6f::new() } }
}

impl vector_BenchmarkRunner {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_BenchmarkRunner_13a6::new() } }
}

impl vector_Statistics {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_Statistics_allocator_Statistics::new() } }
}

impl vector_unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_f05f::new() } }
}

impl vector_vector_isize {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_vector_isize_11af::new() } }
}

impl vector_thread {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_thread_allocator_thread::new();
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions___destroy_vector_fe1ae);
        __Cr___make_exception_guard___destroy_vector___destroy_vector_135_53402(
            &raw mut guard,
            vector_thread___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end(this, __n);
        }
        __Cr___exception_guard_noexceptions___destroy_vector_fe1ae::__complete(&raw mut guard);
    }
}

impl vector_vector_isize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_vector_isize_11af::new();
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions___destroy_vector_7ac87);
        __Cr___make_exception_guard___destroy_vector___destroy_vector_135_e24b5(
            &raw mut guard,
            vector_vector_isize___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end(this, __n);
        }
        __Cr___exception_guard_noexceptions___destroy_vector_7ac87::__complete(&raw mut guard);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Run___destroy_vector {
    pub __vec_: *mut vector_Run,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_BigO___destroy_vector {
    pub __vec_: *mut vector_BigO,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_CacheInfo___destroy_vector {
    pub __vec_: *mut vector_CacheInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_BenchmarkInstance___destroy_vector {
    pub __vec_: *mut vector_BenchmarkInstance,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_BenchmarkRunner___destroy_vector {
    pub __vec_: *mut vector_BenchmarkRunner,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Statistics___destroy_vector {
    pub __vec_: *mut vector_Statistics,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_Benchmark___destroy_vector {
    pub __vec_: *mut vector_unique_ptr_Benchmark,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_vector_isize___destroy_vector {
    pub __vec_: *mut vector_vector_isize,
}

impl vector_Run___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_Run) -> Self { Self { __vec_: __vec } }
}

impl vector_BigO___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_BigO) -> Self { Self { __vec_: __vec } }
}

impl vector_CacheInfo___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_CacheInfo) -> Self { Self { __vec_: __vec } }
}

impl vector_BenchmarkInstance___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_BenchmarkInstance) -> Self { Self { __vec_: __vec } }
}

impl vector_BenchmarkRunner___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_BenchmarkRunner) -> Self { Self { __vec_: __vec } }
}

impl vector_Statistics___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_Statistics) -> Self { Self { __vec_: __vec } }
}

impl vector_unique_ptr_Benchmark___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_unique_ptr_Benchmark) -> Self { Self { __vec_: __vec } }
}

impl vector_vector_isize___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_vector_isize) -> Self { Self { __vec_: __vec } }
}

impl vector_Run___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_Run_allocator_Run::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_Run::clear((*this).__vec_);
            allocator_traits_allocator_Run::deallocate(
                __vector_layout_Run_allocator_Run::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_Run_allocator_Run::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_Run::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_BigO___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_BigO_allocator_BigO::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_BigO::clear((*this).__vec_);
            allocator_traits_allocator_BigO::deallocate(
                __vector_layout_BigO_allocator_BigO::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_BigO_allocator_BigO::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_BigO::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_CacheInfo___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_CacheInfo_allocator_CacheInfo::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_CacheInfo::clear((*this).__vec_);
            allocator_traits_allocator_CacheInfo::deallocate(
                __vector_layout_CacheInfo_allocator_CacheInfo::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_CacheInfo_allocator_CacheInfo::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_CacheInfo::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_BenchmarkInstance___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_3d6f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_BenchmarkInstance::clear((*this).__vec_);
            allocator_traits_allocator_BenchmarkInstance::deallocate(
                __vector_layout_3d6f::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_3d6f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_BenchmarkInstance::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_BenchmarkRunner___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_BenchmarkRunner_13a6::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_BenchmarkRunner::clear((*this).__vec_);
            allocator_traits_allocator_BenchmarkRunner::deallocate(
                __vector_layout_BenchmarkRunner_13a6::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_BenchmarkRunner_13a6::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_BenchmarkRunner::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_Statistics___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_Statistics_allocator_Statistics::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null()
        {
            vector_Statistics::clear((*this).__vec_);
            allocator_traits_allocator_Statistics::deallocate(
                __vector_layout_Statistics_allocator_Statistics::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_Statistics_allocator_Statistics::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_Statistics::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_Benchmark___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_f05f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_Benchmark::clear((*this).__vec_);
            allocator_traits_allocator_unique_ptr_Benchmark::deallocate(
                __vector_layout_f05f::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_f05f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_Benchmark::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_vector_isize___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_vector_isize_11af::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_vector_isize::clear((*this).__vec_);
            allocator_traits_allocator_vector_isize::deallocate(
                __vector_layout_vector_isize_11af::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_vector_isize_11af::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_vector_isize::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_Run {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_Run___destroy_vector::call(&mut vector_Run___destroy_vector::new(this));
    }
}

impl vector_BigO {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_BigO___destroy_vector::call(&mut vector_BigO___destroy_vector::new(this));
    }
}

impl vector_CacheInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_CacheInfo___destroy_vector::call(&mut vector_CacheInfo___destroy_vector::new(this));
    }
}

impl vector_BenchmarkInstance {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_BenchmarkInstance___destroy_vector::call(&mut vector_BenchmarkInstance___destroy_vector::new(this));
    }
}

impl vector_BenchmarkRunner {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_BenchmarkRunner___destroy_vector::call(&mut vector_BenchmarkRunner___destroy_vector::new(this));
    }
}

impl vector_Statistics {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_Statistics___destroy_vector::call(&mut vector_Statistics___destroy_vector::new(this));
    }
}

impl vector_unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_unique_ptr_Benchmark___destroy_vector::call(&mut vector_unique_ptr_Benchmark___destroy_vector::new(
            this,
        ));
    }
}

impl vector_vector_isize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_vector_isize___destroy_vector::call(&mut vector_vector_isize___destroy_vector::new(this));
    }
}

impl vector_isize {
    #[inline]
    pub unsafe fn ctor_vector_isize_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_isize_allocator_isize::new_allocator_isize_ref(
            allocator_traits_allocator_isize::select_on_container_copy_construction_allocator_isize_0(
                *__vector_layout_isize_allocator_isize::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_const_isize_ptr_const_isize_ptr(
            this,
            __vector_layout_isize_allocator_isize::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_isize_allocator_isize::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }
}

impl vector_BigO {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __il: initializer_list_BigO) {
        (*this).__layout_ = __vector_layout_BigO_allocator_BigO::new();
        Self::__init_with_size_const_BigO_ptr_const_BigO_ptr(this, __il.begin(), __il.end(), __il.size());
    }
}

impl vector_isize {
    #[inline]
    pub unsafe fn ctor_initializer_list_isize(this: *mut Self, __il: initializer_list_isize) {
        (*this).__layout_ = __vector_layout_isize_allocator_isize::new();
        Self::__init_with_size_const_isize_ptr_const_isize_ptr(this, __il.begin(), __il.end(), __il.size());
    }
}

impl vector_Run {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__move_assign(this, __x, rt::zeroed!(true_type));
        this
    }

    //
    // Iterators
    //
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_Run_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_Run_ptr_0(__vector_layout_Run_allocator_Run::__begin_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_BigO {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_BigO_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_BigO_ptr_0(__vector_layout_BigO_allocator_BigO::__begin_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_isize {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_isize_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_isize_ptr_0(__vector_layout_isize_allocator_isize::__begin_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_unique_ptr_Benchmark_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_unique_ptr_Benchmark_ptr_0(__vector_layout_f05f::__begin_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_vector_isize {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_vector_isize_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_vector_isize_ptr_0(__vector_layout_vector_isize_11af::__begin_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_Run {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __wrap_iter_const_Run_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_Run_ptr_0(__vector_layout_Run_allocator_Run::__begin_ptr_const(
                &raw const (*this).__layout_,
            )),
        )
    }
}

impl vector_CacheInfo {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_CacheInfo_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_CacheInfo_ptr_0(
                __vector_layout_CacheInfo_allocator_CacheInfo::__begin_ptr_const(&raw const (*this).__layout_),
            ),
        )
    }
}

impl vector_BenchmarkInstance {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_BenchmarkInstance_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_BenchmarkInstance_ptr_0(__vector_layout_3d6f::__begin_ptr_const(
                &raw const (*this).__layout_,
            )),
        )
    }
}

impl vector_Statistics {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_Statistics_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_Statistics_ptr_0(
                __vector_layout_Statistics_allocator_Statistics::__begin_ptr_const(&raw const (*this).__layout_),
            ),
        )
    }
}

impl vector_isize {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __wrap_iter_const_isize_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_isize_ptr_0(
                __vector_layout_isize_allocator_isize::__begin_ptr_const(&raw const (*this).__layout_),
            ),
        )
    }
}

impl vector_vector_isize {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __wrap_iter_const_vector_isize_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_vector_isize_ptr_0(
                __vector_layout_vector_isize_11af::__begin_ptr_const(&raw const (*this).__layout_),
            ),
        )
    }
}

impl vector_Run {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_Run_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_Run_ptr_0(__vector_layout_Run_allocator_Run::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_BigO {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_BigO_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_BigO_ptr_0(__vector_layout_BigO_allocator_BigO::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_CacheInfo {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_CacheInfo_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_CacheInfo_ptr_0(__vector_layout_CacheInfo_allocator_CacheInfo::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_BenchmarkInstance {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_BenchmarkInstance_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_BenchmarkInstance_ptr_0(__vector_layout_3d6f::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_BenchmarkRunner {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_BenchmarkRunner_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_BenchmarkRunner_ptr_0(__vector_layout_BenchmarkRunner_13a6::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_Statistics {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_Statistics_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_Statistics_ptr_0(
                __vector_layout_Statistics_allocator_Statistics::__end_ptr(&raw mut (*this).__layout_),
            ),
        )
    }
}

impl vector_unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_unique_ptr_Benchmark_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_unique_ptr_Benchmark_ptr_0(__vector_layout_f05f::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_vector_isize {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_vector_isize_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_vector_isize_ptr_0(__vector_layout_vector_isize_11af::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_Run {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __wrap_iter_const_Run_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_Run_ptr_0(__vector_layout_Run_allocator_Run::__end_ptr_const(
                &raw const (*this).__layout_,
            )),
        )
    }
}

impl vector_CacheInfo {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __wrap_iter_const_CacheInfo_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_CacheInfo_ptr_0(
                __vector_layout_CacheInfo_allocator_CacheInfo::__end_ptr_const(&raw const (*this).__layout_),
            ),
        )
    }
}

impl vector_BenchmarkInstance {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __wrap_iter_const_BenchmarkInstance_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_BenchmarkInstance_ptr_0(__vector_layout_3d6f::__end_ptr_const(
                &raw const (*this).__layout_,
            )),
        )
    }
}

impl vector_Statistics {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __wrap_iter_const_Statistics_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_Statistics_ptr_0(
                __vector_layout_Statistics_allocator_Statistics::__end_ptr_const(&raw const (*this).__layout_),
            ),
        )
    }
}

impl vector_isize {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __wrap_iter_const_isize_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_isize_ptr_0(__vector_layout_isize_allocator_isize::__end_ptr_const(
                &raw const (*this).__layout_,
            )),
        )
    }
}

impl vector_vector_isize {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __wrap_iter_const_vector_isize_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_vector_isize_ptr_0(
                __vector_layout_vector_isize_11af::__end_ptr_const(&raw const (*this).__layout_),
            ),
        )
    }
}

impl vector_Run {
    //
    // [vector.capacity], capacity
    //
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_Run_allocator_Run::__size(&raw const (*this).__layout_)
    }
}

impl vector_BigO {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_BigO_allocator_BigO::__size(&raw const (*this).__layout_)
    }
}

impl vector_CacheInfo {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_CacheInfo_allocator_CacheInfo::__size(&raw const (*this).__layout_)
    }
}

impl vector_BenchmarkInstance {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_3d6f::__size(&raw const (*this).__layout_) }
}

impl vector_BenchmarkRunner {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_BenchmarkRunner_13a6::__size(&raw const (*this).__layout_)
    }
}

impl vector_Statistics {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_Statistics_allocator_Statistics::__size(&raw const (*this).__layout_)
    }
}

impl vector_pair_isize_isize {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_pair_isize_isize_8c42::__size(&raw const (*this).__layout_)
    }
}

impl vector_unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_f05f::__size(&raw const (*this).__layout_) }
}

impl vector_vector_isize {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_vector_isize_11af::__size(&raw const (*this).__layout_)
    }
}

impl vector_Run {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_Run_allocator_Run::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_BigO {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_BigO_allocator_BigO::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_CacheInfo {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_CacheInfo_allocator_CacheInfo::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_BenchmarkInstance {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_3d6f::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_BenchmarkRunner {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_BenchmarkRunner_13a6::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_Statistics {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_Statistics_allocator_Statistics::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_f05f::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_vector_isize {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_vector_isize_11af::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_Run {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __vector_layout_Run_allocator_Run::__empty(&raw const (*this).__layout_)
    }
}

impl vector_CacheInfo {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __vector_layout_CacheInfo_allocator_CacheInfo::__empty(&raw const (*this).__layout_)
    }
}

impl vector_BenchmarkInstance {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout_3d6f::__empty(&raw const (*this).__layout_) }
}

impl vector_BenchmarkRunner {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __vector_layout_BenchmarkRunner_13a6::__empty(&raw const (*this).__layout_)
    }
}

impl vector_Statistics {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __vector_layout_Statistics_allocator_Statistics::__empty(&raw const (*this).__layout_)
    }
}

impl vector_unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout_f05f::__empty(&raw const (*this).__layout_) }
}

impl vector_vector_isize {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __vector_layout_vector_isize_11af::__empty(&raw const (*this).__layout_)
    }
}

impl vector_Run {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_Run::max_size_allocator_Run_0(*__vector_layout_Run_allocator_Run::__alloc_const(
            &raw const (*this).__layout_,
        ))
        .min(isize::MAX as usize)
    }
}

impl vector_BigO {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_BigO::max_size_allocator_BigO_0(*__vector_layout_BigO_allocator_BigO::__alloc_const(
            &raw const (*this).__layout_,
        ))
        .min(isize::MAX as usize)
    }
}

impl vector_CacheInfo {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_CacheInfo::max_size_allocator_CacheInfo_0(
            *__vector_layout_CacheInfo_allocator_CacheInfo::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_BenchmarkInstance {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_BenchmarkInstance::max_size_allocator_BenchmarkInstance_0(
            *__vector_layout_3d6f::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_BenchmarkRunner {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_BenchmarkRunner::max_size_allocator_BenchmarkRunner_0(
            *__vector_layout_BenchmarkRunner_13a6::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_Statistics {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_Statistics::max_size_allocator_Statistics_0(
            *__vector_layout_Statistics_allocator_Statistics::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_unique_ptr_Benchmark::max_size_allocator_unique_ptr_Benchmark_0(
            *__vector_layout_f05f::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_vector_isize {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_vector_isize::max_size_allocator_vector_isize_0(
            *__vector_layout_vector_isize_11af::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_BenchmarkRunner {
    //
    // element access
    //
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut BenchmarkRunner {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_BenchmarkRunner_13a6::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }
}

impl vector_thread {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut thread {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_thread_allocator_thread::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }
}

impl vector_vector_isize {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut vector_isize {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_vector_isize_11af::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }
}

impl vector_Run {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const BenchmarkReporter_Run {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:420: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_Run_allocator_Run::__begin_ptr_const(&raw const (*this).__layout_).add(__n)
    }
}

impl vector_CacheInfo {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const CPUInfo_CacheInfo {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:420: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_CacheInfo_allocator_CacheInfo::__begin_ptr_const(&raw const (*this).__layout_).add(__n)
    }
}

impl vector_isize {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __n: usize) -> *const isize {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:420: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_isize_allocator_isize::__begin_ptr_const(&raw const (*this).__layout_).add(__n)
    }
}

impl vector_pair_isize_isize {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const pair_isize_isize {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:420: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_pair_isize_isize_8c42::__begin_ptr(&raw const (*this).__layout_).add(__n)
    }
}

impl vector_vector_isize {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __n: usize) -> *const vector_isize {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:420: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_vector_isize_11af::__begin_ptr_const(&raw const (*this).__layout_).add(__n)
    }
}

impl vector_Run {
    #[inline]
    pub unsafe fn front(this: *const Self) -> *const BenchmarkReporter_Run {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:439: libc++ Hardening assertion !empty() failed: front() called on an empty vector\n"
                    .as_ptr()
            )
        );
        __vector_layout_Run_allocator_Run::__begin_ptr_const(&raw const (*this).__layout_)
    }
}

impl vector_vector_isize {
    #[inline]
    pub unsafe fn front(this: *const Self) -> *const vector_isize {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:439: libc++ Hardening assertion !empty() failed: front() called on an empty vector\n"
                    .as_ptr()
            )
        );
        __vector_layout_vector_isize_11af::__begin_ptr_const(&raw const (*this).__layout_)
    }
}

impl vector_Run {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut BenchmarkReporter_Run {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_CacheInfo {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut CPUInfo_CacheInfo {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_BenchmarkInstance {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut BenchmarkInstance {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_BenchmarkRunner {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut BenchmarkRunner {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_Statistics {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut Statistics {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut unique_ptr_Benchmark {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_vector_isize {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut vector_isize {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_f64 {
    //
    // [vector.data], data access
    //
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut f64 {
        __vector_layout_f64_allocator_f64::__data(&raw mut (*this).__layout_)
    }
}

impl vector_Run {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *const BenchmarkReporter_Run) {
        Self::emplace_back_Run_ref(this, __x);
    }
}

impl vector_CacheInfo {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *const CPUInfo_CacheInfo) {
        Self::emplace_back_CacheInfo_ref(this, __x);
    }
}

impl vector_vector_isize {
    #[inline]
    pub unsafe fn __Cr_push_back_vector_isize_ref_1d8a6(this: *mut Self, __x: *const vector_isize) {
        Self::emplace_back_vector_isize_ref(this, __x);
    }
}

impl vector_BenchmarkInstance {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut BenchmarkInstance) {
        Self::emplace_back_BenchmarkInstance(this, __x);
    }
}

impl vector_pair_string_f64 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut pair_string_f64) {
        Self::emplace_back_pair_string_f64(this, __x);
    }
}

impl vector_unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut unique_ptr_Benchmark) {
        Self::emplace_back_unique_ptr_Benchmark(this, __x);
    }
}

impl vector_vector_isize {
    #[inline]
    pub unsafe fn __Cr_push_back_vector_isize_ref_b8b31(this: *mut Self, __x: *mut vector_isize) {
        Self::emplace_back_vector_isize(this, __x);
    }
}

impl vector_Run {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_Run_ref(this: *mut Self, __args: *const BenchmarkReporter_Run) {
        let mut tx = vector_Run__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_Run::__Cr_construct_Run_Run_ref_0_allocator_Run_ref_Run_ptr_Run_ref_361_28caf(
            *__vector_layout_Run_allocator_Run::__alloc(&raw mut (*this).__layout_),
            __to_address_Run(tx.__pos_),
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_CacheInfo {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_CacheInfo_ref(this: *mut Self, __args: *const CPUInfo_CacheInfo) {
        let mut tx = vector_CacheInfo__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_CacheInfo::construct_CacheInfo_CacheInfo_ref_0(
            *__vector_layout_CacheInfo_allocator_CacheInfo::__alloc(&raw mut (*this).__layout_),
            __to_address_CacheInfo(tx.__pos_),
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_BenchmarkInstance {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_BenchmarkInstance(this: *mut Self, __args: *mut BenchmarkInstance) {
        let mut tx = vector_BenchmarkInstance__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_BenchmarkInstance::construct_8abe(
            *__vector_layout_3d6f::__alloc(&raw mut (*this).__layout_),
            __to_address_BenchmarkInstance(tx.__pos_),
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_BenchmarkRunner {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_76a6(
        this: *mut Self,
        __args: *const BenchmarkInstance,
        __args_2: *mut *mut PerfCountersMeasurement,
        __args_3: *mut *mut BenchmarkReporter_PerFamilyRunReports,
    ) {
        let mut tx = vector_BenchmarkRunner__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_BenchmarkRunner::construct_BenchmarkRunner_a841(
            *__vector_layout_BenchmarkRunner_13a6::__alloc(&raw mut (*this).__layout_),
            __to_address_BenchmarkRunner(tx.__pos_),
            __args,
            *__args_2,
            *__args_3,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_Statistics {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_string_ref_8ebd(
        this: *mut Self,
        __args: *const string,
        __args_2: *mut Option<unsafe fn(*const vector_f64) -> f64>,
        __args_3: *mut StatisticUnit,
    ) {
        let mut tx = vector_Statistics__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_Statistics::construct_Statistics_fa1b(
            *__vector_layout_Statistics_allocator_Statistics::__alloc(&raw mut (*this).__layout_),
            __to_address_Statistics(tx.__pos_),
            __args,
            *__args_2,
            *__args_3,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_f64 {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_Counter_ref(this: *mut Self, __args: *const Counter) {
        let mut tx = vector_f64__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_f64::construct_f64_Counter_ref_0(
            *__vector_layout_f64_allocator_f64::__alloc(&raw mut (*this).__layout_),
            __to_address_f64(tx.__pos_),
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_pair_string_f64 {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_pair_string_f64(this: *mut Self, __args: *mut pair_string_f64) {
        let mut tx = vector_pair_string_f64__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_pair_string_f64::construct_pair_string_f64_f0a8(
            *__vector_layout_pair_string_f64_63a3::__alloc(&raw mut (*this).__layout_),
            __to_address_pair_string_f64(tx.__pos_),
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_unique_ptr_Benchmark(
        this: *mut Self,
        __args: *mut unique_ptr_Benchmark,
    ) {
        let mut tx = vector_unique_ptr_Benchmark__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_unique_ptr_Benchmark::construct_c07e(
            *__vector_layout_f05f::__alloc(&raw mut (*this).__layout_),
            __to_address_unique_ptr_Benchmark(tx.__pos_),
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_vector_isize {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_vector_isize_ref(this: *mut Self, __args: *const vector_isize) {
        let mut tx = vector_vector_isize__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_vector_isize::construct_vector_isize_vector_isize_ref_0(
            *__vector_layout_vector_isize_11af::__alloc(&raw mut (*this).__layout_),
            __to_address_vector_isize(tx.__pos_),
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }

    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_vector_isize(this: *mut Self, __args: *mut vector_isize) {
        let mut tx = vector_vector_isize__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_vector_isize::construct_vector_isize_vector_isize_0(
            *__vector_layout_vector_isize_11af::__alloc(&raw mut (*this).__layout_),
            __to_address_vector_isize(tx.__pos_),
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_Run {
    #[inline]
    pub unsafe fn insert___wrap_iter_Run_ptr_0(
        this: *mut Self,
        __position: __wrap_iter_const_Run_ptr,
        __first: __wrap_iter_Run_ptr,
        __last: __wrap_iter_Run_ptr,
    ) -> __wrap_iter_Run_ptr {
        Self::__insert_with_size_c915(this, __position, __first, __last, distance___wrap_iter_Run_ptr(__first, __last))
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_Run_allocator_Run::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_BigO {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(
            this,
            __vector_layout_BigO_allocator_BigO::__begin_ptr(&raw mut (*this).__layout_),
        );
    }
}

impl vector_CacheInfo {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(
            this,
            __vector_layout_CacheInfo_allocator_CacheInfo::__begin_ptr(&raw mut (*this).__layout_),
        );
    }
}

impl vector_BenchmarkInstance {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_3d6f::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_BenchmarkRunner {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(
            this,
            __vector_layout_BenchmarkRunner_13a6::__begin_ptr(&raw mut (*this).__layout_),
        );
    }
}

impl vector_Statistics {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(
            this,
            __vector_layout_Statistics_allocator_Statistics::__begin_ptr(&raw mut (*this).__layout_),
        );
    }
}

impl vector_unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_f05f::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_vector_isize {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_vector_isize_11af::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_BigO {
    #[inline]
    pub unsafe fn __vallocate(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__throw_length_error();
        }
        let allocation = __allocate_at_least_allocator_BigO_d69b(
            __vector_layout_BigO_allocator_BigO::__alloc(&raw mut (*this).__layout_),
            __n,
        );
        __vector_layout_BigO_allocator_BigO::__set_layout(
            &raw mut (*this).__layout_,
            allocation.ptr,
            0,
            allocation.count,
        );
    }
}

impl vector_thread {
    #[inline]
    pub unsafe fn __vallocate(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__throw_length_error();
        }
        let allocation = __allocate_at_least_allocator_thread_d177(
            __vector_layout_thread_allocator_thread::__alloc(&raw mut (*this).__layout_),
            __n,
        );
        __vector_layout_thread_allocator_thread::__set_layout(
            &raw mut (*this).__layout_,
            allocation.ptr,
            0,
            allocation.count,
        );
    }
}

impl vector_vector_isize {
    #[inline]
    pub unsafe fn __vallocate(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__throw_length_error();
        }
        let allocation =
            __allocate_at_least_bb55(__vector_layout_vector_isize_11af::__alloc(&raw mut (*this).__layout_), __n);
        __vector_layout_vector_isize_11af::__set_layout(
            &raw mut (*this).__layout_,
            allocation.ptr,
            0,
            allocation.count,
        );
    }
}

impl vector_BigO {
    #[inline]
    pub unsafe fn __init_with_size_const_BigO_ptr_const_BigO_ptr(
        this: *mut Self,
        __first: *const BigO,
        __last: *const BigO,
        __n: usize,
    ) {
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions___destroy_vector_69027);
        __Cr___make_exception_guard___destroy_vector___destroy_vector_135_474a4(
            &raw mut guard,
            vector_BigO___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_const_BigO_ptr_const_BigO_ptr(this, __first, __last, __n);
        }
        __Cr___exception_guard_noexceptions___destroy_vector_69027::__complete(&raw mut guard);
    }
}

impl vector_isize {
    #[inline]
    pub unsafe fn __init_with_size_const_isize_ptr_const_isize_ptr(
        this: *mut Self,
        __first: *const isize,
        __last: *const isize,
        __n: usize,
    ) {
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions___destroy_vector_8d8d4);
        __Cr___make_exception_guard___destroy_vector___destroy_vector_135_58012(
            &raw mut guard,
            vector_isize___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_const_isize_ptr_const_isize_ptr(this, __first, __last, __n);
        }
        __Cr___exception_guard_noexceptions___destroy_vector_8d8d4::__complete(&raw mut guard);
    }
}

impl vector_Run {
    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_b0eb(
        this: *mut Self,
        __first: __wrap_iter_Run_ptr,
        __n: isize,
        __position: *mut BenchmarkReporter_Run,
    ) {
        __copy_n_3ccb(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut BenchmarkReporter_Run) -> __wrap_iter_Run_ptr {
        __wrap_iter_Run_ptr::new(__p)
    }
}

impl vector_BigO {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut BigO) -> __wrap_iter_BigO_ptr {
        __wrap_iter_BigO_ptr::new(__p)
    }
}

impl vector_CacheInfo {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut CPUInfo_CacheInfo) -> __wrap_iter_CacheInfo_ptr {
        __wrap_iter_CacheInfo_ptr::new(__p)
    }
}

impl vector_BenchmarkInstance {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut BenchmarkInstance) -> __wrap_iter_BenchmarkInstance_ptr {
        __wrap_iter_BenchmarkInstance_ptr::new(__p)
    }
}

impl vector_BenchmarkRunner {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut BenchmarkRunner) -> __wrap_iter_BenchmarkRunner_ptr {
        __wrap_iter_BenchmarkRunner_ptr::new(__p)
    }
}

impl vector_Statistics {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut Statistics) -> __wrap_iter_Statistics_ptr {
        __wrap_iter_Statistics_ptr::new(__p)
    }
}

impl vector_unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut unique_ptr_Benchmark) -> __wrap_iter_unique_ptr_Benchmark_ptr {
        __wrap_iter_unique_ptr_Benchmark_ptr::new(__p)
    }
}

impl vector_vector_isize {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut vector_isize) -> __wrap_iter_vector_isize_ptr {
        __wrap_iter_vector_isize_ptr::new(__p)
    }
}

impl vector_Run {
    #[inline]
    pub unsafe fn __make_iter_const(this: *const Self, __p: *const BenchmarkReporter_Run) -> __wrap_iter_const_Run_ptr {
        __wrap_iter_const_Run_ptr::new(__p)
    }
}

impl vector_CacheInfo {
    #[inline]
    pub unsafe fn __make_iter_const(
        this: *const Self,
        __p: *const CPUInfo_CacheInfo,
    ) -> __wrap_iter_const_CacheInfo_ptr {
        __wrap_iter_const_CacheInfo_ptr::new(__p)
    }
}

impl vector_BenchmarkInstance {
    #[inline]
    pub unsafe fn __make_iter_const(
        this: *const Self,
        __p: *const BenchmarkInstance,
    ) -> __wrap_iter_const_BenchmarkInstance_ptr {
        __wrap_iter_const_BenchmarkInstance_ptr::new(__p)
    }
}

impl vector_Statistics {
    #[inline]
    pub unsafe fn __make_iter_const(this: *const Self, __p: *const Statistics) -> __wrap_iter_const_Statistics_ptr {
        __wrap_iter_const_Statistics_ptr::new(__p)
    }
}

impl vector_isize {
    #[inline]
    pub unsafe fn __make_iter_const(this: *const Self, __p: *const isize) -> __wrap_iter_const_isize_ptr {
        __wrap_iter_const_isize_ptr::new(__p)
    }
}

impl vector_vector_isize {
    #[inline]
    pub unsafe fn __make_iter_const(this: *const Self, __p: *const vector_isize) -> __wrap_iter_const_vector_isize_ptr {
        __wrap_iter_const_vector_isize_ptr::new(__p)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Run__ConstructTransaction {
    pub __v_: *mut vector_Run,
    pub __pos_: *mut BenchmarkReporter_Run,
    pub __new_end_: *const BenchmarkReporter_Run,
}

impl rt::Destroy for vector_Run__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Run__ConstructTransaction) { vector_Run__ConstructTransaction::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_BigO__ConstructTransaction {
    pub __v_: *mut vector_BigO,
    pub __pos_: *mut BigO,
    pub __new_end_: *const BigO,
}

impl rt::Destroy for vector_BigO__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_BigO__ConstructTransaction) { vector_BigO__ConstructTransaction::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_CacheInfo__ConstructTransaction {
    pub __v_: *mut vector_CacheInfo,
    pub __pos_: *mut CPUInfo_CacheInfo,
    pub __new_end_: *const CPUInfo_CacheInfo,
}

impl rt::Destroy for vector_CacheInfo__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_CacheInfo__ConstructTransaction) {
        vector_CacheInfo__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_BenchmarkInstance__ConstructTransaction {
    pub __v_: *mut vector_BenchmarkInstance,
    pub __pos_: *mut BenchmarkInstance,
    pub __new_end_: *const BenchmarkInstance,
}

impl rt::Destroy for vector_BenchmarkInstance__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_BenchmarkInstance__ConstructTransaction) {
        vector_BenchmarkInstance__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_BenchmarkRunner__ConstructTransaction {
    pub __v_: *mut vector_BenchmarkRunner,
    pub __pos_: *mut BenchmarkRunner,
    pub __new_end_: *const BenchmarkRunner,
}

impl rt::Destroy for vector_BenchmarkRunner__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_BenchmarkRunner__ConstructTransaction) {
        vector_BenchmarkRunner__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Statistics__ConstructTransaction {
    pub __v_: *mut vector_Statistics,
    pub __pos_: *mut Statistics,
    pub __new_end_: *const Statistics,
}

impl rt::Destroy for vector_Statistics__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Statistics__ConstructTransaction) {
        vector_Statistics__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_Benchmark__ConstructTransaction {
    pub __v_: *mut vector_unique_ptr_Benchmark,
    pub __pos_: *mut unique_ptr_Benchmark,
    pub __new_end_: *const unique_ptr_Benchmark,
}

impl rt::Destroy for vector_unique_ptr_Benchmark__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_Benchmark__ConstructTransaction) {
        vector_unique_ptr_Benchmark__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_vector_isize__ConstructTransaction {
    pub __v_: *mut vector_vector_isize,
    pub __pos_: *mut vector_isize,
    pub __new_end_: *const vector_isize,
}

impl rt::Destroy for vector_vector_isize__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_isize__ConstructTransaction) {
        vector_vector_isize__ConstructTransaction::dtor(this)
    }
}

impl vector_Run__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_Run, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_Run_allocator_Run::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<BenchmarkReporter_Run>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_BigO__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_BigO, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_BigO_allocator_BigO::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<BigO>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_CacheInfo__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_CacheInfo, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_CacheInfo_allocator_CacheInfo::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<CPUInfo_CacheInfo>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_BenchmarkInstance__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_BenchmarkInstance, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_3d6f::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<BenchmarkInstance>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_BenchmarkRunner__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_BenchmarkRunner, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_BenchmarkRunner_13a6::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<BenchmarkRunner>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_Statistics__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_Statistics, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_Statistics_allocator_Statistics::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<Statistics>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_unique_ptr_Benchmark__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_unique_ptr_Benchmark, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_f05f::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<unique_ptr_Benchmark>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_vector_isize__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_vector_isize, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_vector_isize_11af::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<vector_isize>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_Run__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_Run_allocator_Run::__set_bound_using_pointer(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
        if (*this).__pos_ as *const BenchmarkReporter_Run != (*this).__new_end_ {}
    }
}

impl vector_BigO__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_BigO_allocator_BigO::__set_bound_using_pointer(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
        if (*this).__pos_ as *const BigO != (*this).__new_end_ {}
    }
}

impl vector_CacheInfo__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_CacheInfo_allocator_CacheInfo::__set_bound_using_pointer(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
        if (*this).__pos_ as *const CPUInfo_CacheInfo != (*this).__new_end_ {}
    }
}

impl vector_BenchmarkInstance__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_3d6f::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const BenchmarkInstance != (*this).__new_end_ {}
    }
}

impl vector_BenchmarkRunner__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_BenchmarkRunner_13a6::__set_bound_using_pointer(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
        if (*this).__pos_ as *const BenchmarkRunner != (*this).__new_end_ {}
    }
}

impl vector_Statistics__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_Statistics_allocator_Statistics::__set_bound_using_pointer(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
        if (*this).__pos_ as *const Statistics != (*this).__new_end_ {}
    }
}

impl vector_unique_ptr_Benchmark__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_f05f::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const unique_ptr_Benchmark != (*this).__new_end_ {}
    }
}

impl vector_vector_isize__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_vector_isize_11af::__set_bound_using_pointer(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
        if (*this).__pos_ as *const vector_isize != (*this).__new_end_ {}
    }
}

impl vector_Run {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut BenchmarkReporter_Run) {
        let mut soon_to_be_end = __vector_layout_Run_allocator_Run::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_Run::destroy_Run_0(
                *__vector_layout_Run_allocator_Run::__alloc(&raw mut (*this).__layout_),
                __to_address_Run(soon_to_be_end),
            );
        }
        __vector_layout_Run_allocator_Run::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_BigO {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut BigO) {
        let mut soon_to_be_end = __vector_layout_BigO_allocator_BigO::__end_ptr(&raw mut (*this).__layout_);
        soon_to_be_end = __new_last;
        __vector_layout_BigO_allocator_BigO::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_CacheInfo {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut CPUInfo_CacheInfo) {
        let mut soon_to_be_end = __vector_layout_CacheInfo_allocator_CacheInfo::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_CacheInfo::destroy_CacheInfo_0(
                *__vector_layout_CacheInfo_allocator_CacheInfo::__alloc(&raw mut (*this).__layout_),
                __to_address_CacheInfo(soon_to_be_end),
            );
        }
        __vector_layout_CacheInfo_allocator_CacheInfo::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }
}

impl vector_BenchmarkInstance {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut BenchmarkInstance) {
        let mut soon_to_be_end = __vector_layout_3d6f::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_BenchmarkInstance::destroy_BenchmarkInstance_0(
                *__vector_layout_3d6f::__alloc(&raw mut (*this).__layout_),
                __to_address_BenchmarkInstance(soon_to_be_end),
            );
        }
        __vector_layout_3d6f::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_BenchmarkRunner {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut BenchmarkRunner) {
        let mut soon_to_be_end = __vector_layout_BenchmarkRunner_13a6::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_BenchmarkRunner::destroy_BenchmarkRunner_0(
                *__vector_layout_BenchmarkRunner_13a6::__alloc(&raw mut (*this).__layout_),
                __to_address_BenchmarkRunner(soon_to_be_end),
            );
        }
        __vector_layout_BenchmarkRunner_13a6::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_Statistics {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut Statistics) {
        let mut soon_to_be_end = __vector_layout_Statistics_allocator_Statistics::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_Statistics::destroy_Statistics_0(
                *__vector_layout_Statistics_allocator_Statistics::__alloc(&raw mut (*this).__layout_),
                __to_address_Statistics(soon_to_be_end),
            );
        }
        __vector_layout_Statistics_allocator_Statistics::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }
}

impl vector_unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_Benchmark) {
        let mut soon_to_be_end = __vector_layout_f05f::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_unique_ptr_Benchmark::destroy_unique_ptr_Benchmark_0(
                *__vector_layout_f05f::__alloc(&raw mut (*this).__layout_),
                __to_address_unique_ptr_Benchmark(soon_to_be_end),
            );
        }
        __vector_layout_f05f::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_vector_isize {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut vector_isize) {
        let mut soon_to_be_end = __vector_layout_vector_isize_11af::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_vector_isize::destroy_vector_isize_0(
                *__vector_layout_vector_isize_11af::__alloc(&raw mut (*this).__layout_),
                __to_address_vector_isize(soon_to_be_end),
            );
        }
        __vector_layout_vector_isize_11af::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_Run {
    #[inline]
    pub unsafe fn __move_assign_alloc(this: *mut Self, __c: *mut Self) {
        Self::__move_assign_alloc_true_type(this, __c, rt::zeroed!(true_type));
    }

    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_BigO {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_CacheInfo {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_BenchmarkInstance {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_BenchmarkRunner {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_Statistics {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_vector_isize {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_Run {
    #[inline]
    pub unsafe fn __move_assign_alloc_true_type(this: *mut Self, __c: *mut Self, p2: true_type) {}

    #[inline]
    pub unsafe fn __add_alignment_assumption_Run_ptr_0(__p: *mut BenchmarkReporter_Run) -> *mut BenchmarkReporter_Run {
        __p
    }

    #[inline]
    pub unsafe fn __add_alignment_assumption_const_Run_ptr_0(
        __p: *const BenchmarkReporter_Run,
    ) -> *const BenchmarkReporter_Run {
        __p
    }
}

impl vector_BigO {
    #[inline]
    pub unsafe fn __add_alignment_assumption_BigO_ptr_0(__p: *mut BigO) -> *mut BigO { __p }
}

impl vector_CacheInfo {
    #[inline]
    pub unsafe fn __add_alignment_assumption_CacheInfo_ptr_0(__p: *mut CPUInfo_CacheInfo) -> *mut CPUInfo_CacheInfo {
        __p
    }

    #[inline]
    pub unsafe fn __add_alignment_assumption_const_CacheInfo_ptr_0(
        __p: *const CPUInfo_CacheInfo,
    ) -> *const CPUInfo_CacheInfo {
        __p
    }
}

impl vector_BenchmarkInstance {
    #[inline]
    pub unsafe fn __add_alignment_assumption_BenchmarkInstance_ptr_0(
        __p: *mut BenchmarkInstance,
    ) -> *mut BenchmarkInstance {
        __p
    }

    #[inline]
    pub unsafe fn __add_alignment_assumption_const_BenchmarkInstance_ptr_0(
        __p: *const BenchmarkInstance,
    ) -> *const BenchmarkInstance {
        __p
    }
}

impl vector_BenchmarkRunner {
    #[inline]
    pub unsafe fn __add_alignment_assumption_BenchmarkRunner_ptr_0(__p: *mut BenchmarkRunner) -> *mut BenchmarkRunner {
        __p
    }
}

impl vector_Statistics {
    #[inline]
    pub unsafe fn __add_alignment_assumption_Statistics_ptr_0(__p: *mut Statistics) -> *mut Statistics { __p }

    #[inline]
    pub unsafe fn __add_alignment_assumption_const_Statistics_ptr_0(__p: *const Statistics) -> *const Statistics { __p }
}

impl vector_isize {
    #[inline]
    pub unsafe fn __add_alignment_assumption_const_isize_ptr_0(__p: *const isize) -> *const isize { __p }
}

impl vector_unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn __add_alignment_assumption_unique_ptr_Benchmark_ptr_0(
        __p: *mut unique_ptr_Benchmark,
    ) -> *mut unique_ptr_Benchmark {
        __p
    }
}

impl vector_vector_isize {
    #[inline]
    pub unsafe fn __add_alignment_assumption_const_vector_isize_ptr_0(__p: *const vector_isize) -> *const vector_isize {
        __p
    }

    #[inline]
    pub unsafe fn __add_alignment_assumption_vector_isize_ptr_0(__p: *mut vector_isize) -> *mut vector_isize { __p }
}

impl vector_Run {
    #[inline]
    pub unsafe fn __vdeallocate(this: *mut Self) {
        if !__vector_layout_Run_allocator_Run::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::clear(this);
            allocator_traits_allocator_Run::deallocate(
                __vector_layout_Run_allocator_Run::__alloc(&raw mut (*this).__layout_),
                __vector_layout_Run_allocator_Run::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_Run_allocator_Run::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }

    //  Precondition:  __new_size > capacity()
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_CacheInfo {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_BenchmarkInstance {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_BenchmarkRunner {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_Statistics {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_vector_isize {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_thread {
    //  Default constructs __n objects starting at __layout_.__end_ptr()
    //  throws if construction throws
    //  Precondition:  __n > 0
    //  Precondition:  size() + __n <= capacity()
    //  Postcondition:  size() == size() + __n
    #[inline]
    pub unsafe fn __construct_at_end(this: *mut Self, __n: usize) {
        let mut tx = vector_thread__ConstructTransaction::new(this, __n);
        let ___tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const thread != new_end {
            allocator_traits_allocator_thread::construct_thread_0(
                *__vector_layout_thread_allocator_thread::__alloc(&raw mut (*this).__layout_),
                __to_address_thread(pos),
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl vector_vector_isize {
    #[inline]
    pub unsafe fn __construct_at_end(this: *mut Self, __n: usize) {
        let mut tx = vector_vector_isize__ConstructTransaction::new(this, __n);
        let ___tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const vector_isize != new_end {
            allocator_traits_allocator_vector_isize::construct_vector_isize_0(
                *__vector_layout_vector_isize_11af::__alloc(&raw mut (*this).__layout_),
                __to_address_vector_isize(pos),
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl vector_Run {
    #[inline]
    pub unsafe fn __construct_at_end_9365(
        this: *mut Self,
        __first: __wrap_iter_Run_ptr,
        __last: __wrap_iter_Run_ptr,
        __n: usize,
    ) {
        let mut tx = vector_Run__ConstructTransaction::new(this, __n);
        let ___tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_allocator_Run_0434(
            __vector_layout_Run_allocator_Run::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl vector_BigO {
    #[inline]
    pub unsafe fn __construct_at_end_const_BigO_ptr_const_BigO_ptr(
        this: *mut Self,
        __first: *const BigO,
        __last: *const BigO,
        __n: usize,
    ) {
        let mut tx = vector_BigO__ConstructTransaction::new(this, __n);
        let ___tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_allocator_BigO_74a4(
            *__vector_layout_BigO_allocator_BigO::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl vector_isize {
    #[inline]
    pub unsafe fn __construct_at_end_const_isize_ptr_const_isize_ptr(
        this: *mut Self,
        __first: *const isize,
        __last: *const isize,
        __n: usize,
    ) {
        let mut tx = vector_isize__ConstructTransaction::new(this, __n);
        let ___tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_allocator_isize_7af5(
            *__vector_layout_isize_allocator_isize::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl vector_Run {
    #[inline]
    pub unsafe fn new_vector_Run_ref(__x: *mut Self) -> Self {
        Self {
            __layout_: __vector_layout_Run_allocator_Run::new___vector_layout_Run_allocator_Run_ref(
                &raw mut (*__x).__layout_,
            ),
        }
    }
}

impl vector_isize {
    #[inline]
    pub unsafe fn new_vector_isize_ref(__x: *mut Self) -> Self {
        Self {
            __layout_: __vector_layout_isize_allocator_isize::new___vector_layout_isize_allocator_isize_ref(
                &raw mut (*__x).__layout_,
            ),
        }
    }
}

impl vector_Run {
    #[inline]
    pub unsafe fn __move_assign(this: *mut Self, __c: *mut Self, p2: true_type) {
        Self::__vdeallocate(this);
        Self::__move_assign_alloc(this, __c);
        __vector_layout_Run_allocator_Run::__move_assign_without_allocator(
            &raw mut (*this).__layout_,
            &raw mut (*__c).__layout_,
        );
    }
}

impl vector_BenchmarkInstance {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            let mut v = rt::room!(__split_buffer_4c01);
            __split_buffer_4c01::ctor(
                &raw mut v,
                __n,
                Self::size(this),
                *__vector_layout_3d6f::__alloc(&raw mut (*this).__layout_),
            );
            let ___v = rt::guard(&raw mut v);
            __vector_layout_3d6f::__relocate(&raw mut (*this).__layout_, &raw mut v);
        }
    }
}

impl vector_BenchmarkRunner {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            let mut v = rt::room!(__split_buffer_BenchmarkRunner_10a1);
            __split_buffer_BenchmarkRunner_10a1::ctor(
                &raw mut v,
                __n,
                Self::size(this),
                *__vector_layout_BenchmarkRunner_13a6::__alloc(&raw mut (*this).__layout_),
            );
            let ___v = rt::guard(&raw mut v);
            __vector_layout_BenchmarkRunner_13a6::__relocate(&raw mut (*this).__layout_, &raw mut v);
        }
    }
}

impl vector_isize {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            let mut v = rt::room!(__split_buffer_isize_35d5);
            __split_buffer_isize_35d5::ctor(
                &raw mut v,
                __n,
                Self::size(this),
                *__vector_layout_isize_allocator_isize::__alloc(&raw mut (*this).__layout_),
            );
            let ___v = rt::guard(&raw mut v);
            __vector_layout_isize_allocator_isize::__relocate(&raw mut (*this).__layout_, &raw mut v);
        }
    }
}

impl vector_unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn shrink_to_fit(this: *mut Self) {
        if Self::capacity(this) > Self::size(this) {
            let mut v = rt::room!(__split_buffer_e035);
            __split_buffer_e035::ctor(
                &raw mut v,
                Self::size(this),
                Self::size(this),
                *__vector_layout_f05f::__alloc(&raw mut (*this).__layout_),
            );
            let ___v = rt::guard(&raw mut v);
            // The Standard mandates shrink_to_fit() does not increase the capacity.
            // With equal capacity keep the existing buffer. This avoids extra work
            // due to swapping the elements.
            if __split_buffer_size_layout_8809::capacity(&raw const v.base) < Self::capacity(this) {
                __vector_layout_f05f::__relocate(&raw mut (*this).__layout_, &raw mut v);
            }
        }
    }
}

impl vector_Run {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_Run_ref(
        this: *mut Self,
        __args: *const BenchmarkReporter_Run,
    ) -> *mut BenchmarkReporter_Run {
        let mut v = rt::room!(__split_buffer_Run_1acd);
        __split_buffer_Run_1acd::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Run_allocator_Run::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_e946::end(&raw mut v.base);
        allocator_traits_allocator_Run::__Cr_construct_Run_Run_ref_0_allocator_Run_ref_Run_ptr_Run_ref_361_28caf(
            *__vector_layout_Run_allocator_Run::__alloc(&raw mut (*this).__layout_),
            __to_address_Run(end),
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_e946::__set_sentinel(&raw mut v.base, end);
        __vector_layout_Run_allocator_Run::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_CacheInfo {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_CacheInfo_ref(
        this: *mut Self,
        __args: *const CPUInfo_CacheInfo,
    ) -> *mut CPUInfo_CacheInfo {
        let mut v = rt::room!(__split_buffer_CacheInfo_6125);
        __split_buffer_CacheInfo_6125::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_CacheInfo_allocator_CacheInfo::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_3c49::end(&raw mut v.base);
        allocator_traits_allocator_CacheInfo::construct_CacheInfo_CacheInfo_ref_0(
            *__vector_layout_CacheInfo_allocator_CacheInfo::__alloc(&raw mut (*this).__layout_),
            __to_address_CacheInfo(end),
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_3c49::__set_sentinel(&raw mut v.base, end);
        __vector_layout_CacheInfo_allocator_CacheInfo::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_BenchmarkInstance {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_BenchmarkInstance(
        this: *mut Self,
        __args: *mut BenchmarkInstance,
    ) -> *mut BenchmarkInstance {
        let mut v = rt::room!(__split_buffer_4c01);
        __split_buffer_4c01::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_3d6f::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_ba6f::end(&raw mut v.base);
        allocator_traits_allocator_BenchmarkInstance::construct_8abe(
            *__vector_layout_3d6f::__alloc(&raw mut (*this).__layout_),
            __to_address_BenchmarkInstance(end),
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_ba6f::__set_sentinel(&raw mut v.base, end);
        __vector_layout_3d6f::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_BenchmarkRunner {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_ba03(
        this: *mut Self,
        __args: *const BenchmarkInstance,
        __args_2: *mut *mut PerfCountersMeasurement,
        __args_3: *mut *mut BenchmarkReporter_PerFamilyRunReports,
    ) -> *mut BenchmarkRunner {
        let mut v = rt::room!(__split_buffer_BenchmarkRunner_10a1);
        __split_buffer_BenchmarkRunner_10a1::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_BenchmarkRunner_13a6::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_76f2::end(&raw mut v.base);
        allocator_traits_allocator_BenchmarkRunner::construct_BenchmarkRunner_a841(
            *__vector_layout_BenchmarkRunner_13a6::__alloc(&raw mut (*this).__layout_),
            __to_address_BenchmarkRunner(end),
            __args,
            *__args_2,
            *__args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout_76f2::__set_sentinel(&raw mut v.base, end);
        __vector_layout_BenchmarkRunner_13a6::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_Statistics {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_string_ref_017c(
        this: *mut Self,
        __args: *const string,
        __args_2: *mut Option<unsafe fn(*const vector_f64) -> f64>,
        __args_3: *mut StatisticUnit,
    ) -> *mut Statistics {
        let mut v = rt::room!(__split_buffer_Statistics_6bb6);
        __split_buffer_Statistics_6bb6::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Statistics_allocator_Statistics::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_47fd::end(&raw mut v.base);
        allocator_traits_allocator_Statistics::construct_Statistics_fa1b(
            *__vector_layout_Statistics_allocator_Statistics::__alloc(&raw mut (*this).__layout_),
            __to_address_Statistics(end),
            __args,
            *__args_2,
            *__args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout_47fd::__set_sentinel(&raw mut v.base, end);
        __vector_layout_Statistics_allocator_Statistics::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_f64 {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_Counter_ref(this: *mut Self, __args: *const Counter) -> *mut f64 {
        let mut v = rt::room!(__split_buffer_f64_6d1d);
        __split_buffer_f64_6d1d::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_f64_allocator_f64::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_67a5::end(&raw mut v.base);
        allocator_traits_allocator_f64::construct_f64_Counter_ref_0(
            *__vector_layout_f64_allocator_f64::__alloc(&raw mut (*this).__layout_),
            __to_address_f64(end),
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_67a5::__set_sentinel(&raw mut v.base, end);
        __vector_layout_f64_allocator_f64::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_pair_string_f64 {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_pair_string_f64(
        this: *mut Self,
        __args: *mut pair_string_f64,
    ) -> *mut pair_string_f64 {
        let mut v = rt::room!(__split_buffer_pair_string_f64_6436);
        __split_buffer_pair_string_f64_6436::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_pair_string_f64_63a3::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_3bb9::end(&raw mut v.base);
        allocator_traits_allocator_pair_string_f64::construct_pair_string_f64_f0a8(
            *__vector_layout_pair_string_f64_63a3::__alloc(&raw mut (*this).__layout_),
            __to_address_pair_string_f64(end),
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_3bb9::__set_sentinel(&raw mut v.base, end);
        __vector_layout_pair_string_f64_63a3::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_unique_ptr_Benchmark(
        this: *mut Self,
        __args: *mut unique_ptr_Benchmark,
    ) -> *mut unique_ptr_Benchmark {
        let mut v = rt::room!(__split_buffer_e035);
        __split_buffer_e035::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_f05f::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_8809::end(&raw mut v.base);
        allocator_traits_allocator_unique_ptr_Benchmark::construct_c07e(
            *__vector_layout_f05f::__alloc(&raw mut (*this).__layout_),
            __to_address_unique_ptr_Benchmark(end),
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_8809::__set_sentinel(&raw mut v.base, end);
        __vector_layout_f05f::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_vector_isize {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_vector_isize_ref(
        this: *mut Self,
        __args: *const vector_isize,
    ) -> *mut vector_isize {
        let mut v = rt::room!(__split_buffer_vector_isize_8556);
        __split_buffer_vector_isize_8556::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_vector_isize_11af::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_a31b::end(&raw mut v.base);
        allocator_traits_allocator_vector_isize::construct_vector_isize_vector_isize_ref_0(
            *__vector_layout_vector_isize_11af::__alloc(&raw mut (*this).__layout_),
            __to_address_vector_isize(end),
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_a31b::__set_sentinel(&raw mut v.base, end);
        __vector_layout_vector_isize_11af::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn __emplace_back_slow_path_vector_isize(
        this: *mut Self,
        __args: *mut vector_isize,
    ) -> *mut vector_isize {
        let mut v = rt::room!(__split_buffer_vector_isize_8556);
        __split_buffer_vector_isize_8556::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_vector_isize_11af::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_a31b::end(&raw mut v.base);
        allocator_traits_allocator_vector_isize::construct_vector_isize_vector_isize_0(
            *__vector_layout_vector_isize_11af::__alloc(&raw mut (*this).__layout_),
            __to_address_vector_isize(end),
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_a31b::__set_sentinel(&raw mut v.base, end);
        __vector_layout_vector_isize_11af::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

// This makes the compiler inline `__else()` if `__cond` is known to be false. Currently LLVM doesn't do that without
// the `__builtin_constant_p`, since it considers `__else` unlikely even through it's known to be run.
// See https://llvm.org/PR154292
#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_b57a8(
    __cond: bool,
    __if: vector_BenchmarkRunner_emplace_back_cbae_Lambda_1088,
    __else: vector_BenchmarkRunner_emplace_back_cbae_Lambda_1092,
) {
    if __cond {
        vector_BenchmarkRunner_emplace_back_cbae_Lambda_1088::call(&raw const __if);
    } else {
        vector_BenchmarkRunner_emplace_back_cbae_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_14a73(
    __cond: bool,
    __if: vector_BenchmarkInstance_emplace_back_BenchmarkInstance_Lambda_1088,
    __else: vector_BenchmarkInstance_emplace_back_BenchmarkInstance_Lambda_1092,
) {
    if __cond {
        vector_BenchmarkInstance_emplace_back_BenchmarkInstance_Lambda_1088::call(&raw const __if);
    } else {
        vector_BenchmarkInstance_emplace_back_BenchmarkInstance_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_5af1b(
    __cond: bool,
    __if: vector_vector_isize_emplace_back_vector_isize_ref_Lambda_1088,
    __else: vector_vector_isize_emplace_back_vector_isize_ref_Lambda_1092,
) {
    if __cond {
        vector_vector_isize_emplace_back_vector_isize_ref_Lambda_1088::call(&raw const __if);
    } else {
        vector_vector_isize_emplace_back_vector_isize_ref_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_92017(
    __cond: bool,
    __if: vector_pair_string_f64_emplace_back_pair_string_f64_Lambda_1088,
    __else: vector_pair_string_f64_emplace_back_pair_string_f64_Lambda_1092,
) {
    if __cond {
        vector_pair_string_f64_emplace_back_pair_string_f64_Lambda_1088::call(&raw const __if);
    } else {
        vector_pair_string_f64_emplace_back_pair_string_f64_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_54758(
    __cond: bool,
    __if: vector_CacheInfo_emplace_back_CacheInfo_ref_Lambda_1088,
    __else: vector_CacheInfo_emplace_back_CacheInfo_ref_Lambda_1092,
) {
    if __cond {
        vector_CacheInfo_emplace_back_CacheInfo_ref_Lambda_1088::call(&raw const __if);
    } else {
        vector_CacheInfo_emplace_back_CacheInfo_ref_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_238c3(
    __cond: bool,
    __if: vector_vector_isize_emplace_back_vector_isize_Lambda_1088,
    __else: vector_vector_isize_emplace_back_vector_isize_Lambda_1092,
) {
    if __cond {
        vector_vector_isize_emplace_back_vector_isize_Lambda_1088::call(&raw const __if);
    } else {
        vector_vector_isize_emplace_back_vector_isize_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_805e6(
    __cond: bool,
    __if: vector_f64_emplace_back_Counter_ref_Lambda_1088,
    __else: vector_f64_emplace_back_Counter_ref_Lambda_1092,
) {
    if __cond {
        vector_f64_emplace_back_Counter_ref_Lambda_1088::call(&raw const __if);
    } else {
        vector_f64_emplace_back_Counter_ref_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_88bdd(
    __cond: bool,
    __if: vector_Statistics_emplace_back_string_ref_7d0a_Lambda_1088,
    __else: vector_Statistics_emplace_back_string_ref_7d0a_Lambda_1092,
) {
    if __cond {
        vector_Statistics_emplace_back_string_ref_7d0a_Lambda_1088::call(&raw const __if);
    } else {
        vector_Statistics_emplace_back_string_ref_7d0a_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_b32f9(
    __cond: bool,
    __if: vector_Run_emplace_back_Run_ref_Lambda_1088,
    __else: vector_Run_emplace_back_Run_ref_Lambda_1092,
) {
    if __cond {
        vector_Run_emplace_back_Run_ref_Lambda_1088::call(&raw const __if);
    } else {
        vector_Run_emplace_back_Run_ref_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_e1f67(
    __cond: bool,
    __if: vector_unique_ptr_Benchmark_emplace_back_unique_ptr_Benchmark_Lambda_1088,
    __else: vector_unique_ptr_Benchmark_emplace_back_unique_ptr_Benchmark_Lambda_1092,
) {
    if __cond {
        vector_unique_ptr_Benchmark_emplace_back_unique_ptr_Benchmark_Lambda_1088::call(&raw const __if);
    } else {
        vector_unique_ptr_Benchmark_emplace_back_unique_ptr_Benchmark_Lambda_1092::call(&raw const __else);
    }
}

impl vector_Run {
    #[inline]
    pub unsafe fn emplace_back_Run_ref(
        this: *mut Self,
        __args: *const BenchmarkReporter_Run,
    ) -> *mut BenchmarkReporter_Run {
        let mut end = __vector_layout_Run_allocator_Run::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_b32f9(
            Self::size(this) != Self::capacity(this),
            vector_Run_emplace_back_Run_ref_Lambda_1088 { __args, this_: this, __end: &raw mut end },
            vector_Run_emplace_back_Run_ref_Lambda_1092 { __end: &raw mut end, __args, this_: this },
        );
        __vector_layout_Run_allocator_Run::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_CacheInfo {
    #[inline]
    pub unsafe fn emplace_back_CacheInfo_ref(
        this: *mut Self,
        __args: *const CPUInfo_CacheInfo,
    ) -> *mut CPUInfo_CacheInfo {
        let mut end = __vector_layout_CacheInfo_allocator_CacheInfo::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_54758(
            Self::size(this) != Self::capacity(this),
            vector_CacheInfo_emplace_back_CacheInfo_ref_Lambda_1088 { __args, this_: this, __end: &raw mut end },
            vector_CacheInfo_emplace_back_CacheInfo_ref_Lambda_1092 { __end: &raw mut end, __args, this_: this },
        );
        __vector_layout_CacheInfo_allocator_CacheInfo::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_BenchmarkInstance {
    #[inline]
    pub unsafe fn emplace_back_BenchmarkInstance(
        this: *mut Self,
        __args: *mut BenchmarkInstance,
    ) -> *mut BenchmarkInstance {
        let mut end = __vector_layout_3d6f::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_14a73(
            Self::size(this) != Self::capacity(this),
            vector_BenchmarkInstance_emplace_back_BenchmarkInstance_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_BenchmarkInstance_emplace_back_BenchmarkInstance_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_3d6f::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_BenchmarkRunner {
    #[inline]
    pub unsafe fn emplace_back_cbae(
        this: *mut Self,
        __args: *const BenchmarkInstance,
        __args_2: *mut *mut PerfCountersMeasurement,
        __args_3: *mut *mut BenchmarkReporter_PerFamilyRunReports,
    ) -> *mut BenchmarkRunner {
        let mut end = __vector_layout_BenchmarkRunner_13a6::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_b57a8(
            Self::size(this) != Self::capacity(this),
            vector_BenchmarkRunner_emplace_back_cbae_Lambda_1088 {
                __args_0: __args,
                __args_1: __args_2,
                __args_2: __args_3,
                this_: this,
                __end: &raw mut end,
            },
            vector_BenchmarkRunner_emplace_back_cbae_Lambda_1092 {
                __end: &raw mut end,
                __args_1: __args,
                __args_2,
                __args_3,
                this_: this,
            },
        );
        __vector_layout_BenchmarkRunner_13a6::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_Statistics {
    #[inline]
    pub unsafe fn emplace_back_string_ref_7d0a(
        this: *mut Self,
        __args: *const string,
        __args_2: *mut Option<unsafe fn(*const vector_f64) -> f64>,
        __args_3: *mut StatisticUnit,
    ) -> *mut Statistics {
        let mut end = __vector_layout_Statistics_allocator_Statistics::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_88bdd(
            Self::size(this) != Self::capacity(this),
            vector_Statistics_emplace_back_string_ref_7d0a_Lambda_1088 {
                __args_0: __args,
                __args_1: __args_2,
                __args_2: __args_3,
                this_: this,
                __end: &raw mut end,
            },
            vector_Statistics_emplace_back_string_ref_7d0a_Lambda_1092 {
                __end: &raw mut end,
                __args_1: __args,
                __args_2,
                __args_3,
                this_: this,
            },
        );
        __vector_layout_Statistics_allocator_Statistics::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_f64 {
    #[inline]
    pub unsafe fn emplace_back_Counter_ref(this: *mut Self, __args: *const Counter) -> *mut f64 {
        let mut end = __vector_layout_f64_allocator_f64::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_805e6(
            Self::size(this) != Self::capacity(this),
            vector_f64_emplace_back_Counter_ref_Lambda_1088 { __args, this_: this, __end: &raw mut end },
            vector_f64_emplace_back_Counter_ref_Lambda_1092 { __end: &raw mut end, __args, this_: this },
        );
        __vector_layout_f64_allocator_f64::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_pair_string_f64 {
    #[inline]
    pub unsafe fn emplace_back_pair_string_f64(this: *mut Self, __args: *mut pair_string_f64) -> *mut pair_string_f64 {
        let mut end = __vector_layout_pair_string_f64_63a3::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_92017(
            Self::size(this) != Self::capacity(this),
            vector_pair_string_f64_emplace_back_pair_string_f64_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_pair_string_f64_emplace_back_pair_string_f64_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_pair_string_f64_63a3::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn emplace_back_unique_ptr_Benchmark(
        this: *mut Self,
        __args: *mut unique_ptr_Benchmark,
    ) -> *mut unique_ptr_Benchmark {
        let mut end = __vector_layout_f05f::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_e1f67(
            Self::size(this) != Self::capacity(this),
            vector_unique_ptr_Benchmark_emplace_back_unique_ptr_Benchmark_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_unique_ptr_Benchmark_emplace_back_unique_ptr_Benchmark_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_f05f::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_vector_isize {
    #[inline]
    pub unsafe fn emplace_back_vector_isize_ref(this: *mut Self, __args: *const vector_isize) -> *mut vector_isize {
        let mut end = __vector_layout_vector_isize_11af::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_5af1b(
            Self::size(this) != Self::capacity(this),
            vector_vector_isize_emplace_back_vector_isize_ref_Lambda_1088 { __args, this_: this, __end: &raw mut end },
            vector_vector_isize_emplace_back_vector_isize_ref_Lambda_1092 { __end: &raw mut end, __args, this_: this },
        );
        __vector_layout_vector_isize_11af::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }

    #[inline]
    pub unsafe fn emplace_back_vector_isize(this: *mut Self, __args: *mut vector_isize) -> *mut vector_isize {
        let mut end = __vector_layout_vector_isize_11af::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_238c3(
            Self::size(this) != Self::capacity(this),
            vector_vector_isize_emplace_back_vector_isize_Lambda_1088 { __args, this_: this, __end: &raw mut end },
            vector_vector_isize_emplace_back_vector_isize_Lambda_1092 { __end: &raw mut end, __args, this_: this },
        );
        __vector_layout_vector_isize_11af::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_f64_emplace_back_Counter_ref_Lambda_1088 {
    pub __args: *const Counter,
    pub this_: *mut vector_f64,
    pub __end: *mut *mut f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_vector_isize_emplace_back_vector_isize_ref_Lambda_1088 {
    pub __args: *const vector_isize,
    pub this_: *mut vector_vector_isize,
    pub __end: *mut *mut vector_isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Run_emplace_back_Run_ref_Lambda_1088 {
    pub __args: *const BenchmarkReporter_Run,
    pub this_: *mut vector_Run,
    pub __end: *mut *mut BenchmarkReporter_Run,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_CacheInfo_emplace_back_CacheInfo_ref_Lambda_1088 {
    pub __args: *const CPUInfo_CacheInfo,
    pub this_: *mut vector_CacheInfo,
    pub __end: *mut *mut CPUInfo_CacheInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_vector_isize_emplace_back_vector_isize_Lambda_1088 {
    pub __args: *mut vector_isize,
    pub this_: *mut vector_vector_isize,
    pub __end: *mut *mut vector_isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_BenchmarkInstance_emplace_back_BenchmarkInstance_Lambda_1088 {
    pub __args: *mut BenchmarkInstance,
    pub this_: *mut vector_BenchmarkInstance,
    pub __end: *mut *mut BenchmarkInstance,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_Benchmark_emplace_back_unique_ptr_Benchmark_Lambda_1088 {
    pub __args: *mut unique_ptr_Benchmark,
    pub this_: *mut vector_unique_ptr_Benchmark,
    pub __end: *mut *mut unique_ptr_Benchmark,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_pair_string_f64_emplace_back_pair_string_f64_Lambda_1088 {
    pub __args: *mut pair_string_f64,
    pub this_: *mut vector_pair_string_f64,
    pub __end: *mut *mut pair_string_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_BenchmarkRunner_emplace_back_cbae_Lambda_1088 {
    pub __args_0: *const BenchmarkInstance,
    pub __args_1: *mut *mut PerfCountersMeasurement,
    pub __args_2: *mut *mut BenchmarkReporter_PerFamilyRunReports,
    pub this_: *mut vector_BenchmarkRunner,
    pub __end: *mut *mut BenchmarkRunner,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Statistics_emplace_back_string_ref_7d0a_Lambda_1088 {
    pub __args_0: *const string,
    pub __args_1: *mut Option<unsafe fn(*const vector_f64) -> f64>,
    pub __args_2: *mut StatisticUnit,
    pub this_: *mut vector_Statistics,
    pub __end: *mut *mut Statistics,
}

impl vector_Run_emplace_back_Run_ref_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_Run::__emplace_back_assume_capacity_Run_ref((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_CacheInfo_emplace_back_CacheInfo_ref_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_CacheInfo::__emplace_back_assume_capacity_CacheInfo_ref((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_BenchmarkInstance_emplace_back_BenchmarkInstance_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_BenchmarkInstance::__emplace_back_assume_capacity_BenchmarkInstance((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_BenchmarkRunner_emplace_back_cbae_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_BenchmarkRunner::__emplace_back_assume_capacity_76a6(
            (*this).this_,
            (*this).__args_0,
            (*this).__args_1,
            (*this).__args_2,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_Statistics_emplace_back_string_ref_7d0a_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_Statistics::__emplace_back_assume_capacity_string_ref_8ebd(
            (*this).this_,
            (*this).__args_0,
            (*this).__args_1,
            (*this).__args_2,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_f64_emplace_back_Counter_ref_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_f64::__emplace_back_assume_capacity_Counter_ref((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_pair_string_f64_emplace_back_pair_string_f64_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_pair_string_f64::__emplace_back_assume_capacity_pair_string_f64((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_unique_ptr_Benchmark_emplace_back_unique_ptr_Benchmark_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_unique_ptr_Benchmark::__emplace_back_assume_capacity_unique_ptr_Benchmark((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_vector_isize_emplace_back_vector_isize_ref_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_vector_isize::__emplace_back_assume_capacity_vector_isize_ref((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_vector_isize_emplace_back_vector_isize_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_vector_isize::__emplace_back_assume_capacity_vector_isize((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Statistics_emplace_back_string_ref_7d0a_Lambda_1092 {
    pub __end: *mut *mut Statistics,
    pub __args_1: *const string,
    pub __args_2: *mut Option<unsafe fn(*const vector_f64) -> f64>,
    pub __args_3: *mut StatisticUnit,
    pub this_: *mut vector_Statistics,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_vector_isize_emplace_back_vector_isize_ref_Lambda_1092 {
    pub __end: *mut *mut vector_isize,
    pub __args: *const vector_isize,
    pub this_: *mut vector_vector_isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_vector_isize_emplace_back_vector_isize_Lambda_1092 {
    pub __end: *mut *mut vector_isize,
    pub __args: *mut vector_isize,
    pub this_: *mut vector_vector_isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Run_emplace_back_Run_ref_Lambda_1092 {
    pub __end: *mut *mut BenchmarkReporter_Run,
    pub __args: *const BenchmarkReporter_Run,
    pub this_: *mut vector_Run,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_BenchmarkInstance_emplace_back_BenchmarkInstance_Lambda_1092 {
    pub __end: *mut *mut BenchmarkInstance,
    pub __args: *mut BenchmarkInstance,
    pub this_: *mut vector_BenchmarkInstance,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_BenchmarkRunner_emplace_back_cbae_Lambda_1092 {
    pub __end: *mut *mut BenchmarkRunner,
    pub __args_1: *const BenchmarkInstance,
    pub __args_2: *mut *mut PerfCountersMeasurement,
    pub __args_3: *mut *mut BenchmarkReporter_PerFamilyRunReports,
    pub this_: *mut vector_BenchmarkRunner,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_CacheInfo_emplace_back_CacheInfo_ref_Lambda_1092 {
    pub __end: *mut *mut CPUInfo_CacheInfo,
    pub __args: *const CPUInfo_CacheInfo,
    pub this_: *mut vector_CacheInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_Benchmark_emplace_back_unique_ptr_Benchmark_Lambda_1092 {
    pub __end: *mut *mut unique_ptr_Benchmark,
    pub __args: *mut unique_ptr_Benchmark,
    pub this_: *mut vector_unique_ptr_Benchmark,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_pair_string_f64_emplace_back_pair_string_f64_Lambda_1092 {
    pub __end: *mut *mut pair_string_f64,
    pub __args: *mut pair_string_f64,
    pub this_: *mut vector_pair_string_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_f64_emplace_back_Counter_ref_Lambda_1092 {
    pub __end: *mut *mut f64,
    pub __args: *const Counter,
    pub this_: *mut vector_f64,
}

impl vector_Run_emplace_back_Run_ref_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_Run::__emplace_back_slow_path_Run_ref((*this).this_, (*this).__args);
    }
}

impl vector_CacheInfo_emplace_back_CacheInfo_ref_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_CacheInfo::__emplace_back_slow_path_CacheInfo_ref((*this).this_, (*this).__args);
    }
}

impl vector_BenchmarkInstance_emplace_back_BenchmarkInstance_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end =
            vector_BenchmarkInstance::__emplace_back_slow_path_BenchmarkInstance((*this).this_, (*this).__args);
    }
}

impl vector_BenchmarkRunner_emplace_back_cbae_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_BenchmarkRunner::__emplace_back_slow_path_ba03(
            (*this).this_,
            (*this).__args_1,
            (*this).__args_2,
            (*this).__args_3,
        );
    }
}

impl vector_Statistics_emplace_back_string_ref_7d0a_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_Statistics::__emplace_back_slow_path_string_ref_017c(
            (*this).this_,
            (*this).__args_1,
            (*this).__args_2,
            (*this).__args_3,
        );
    }
}

impl vector_f64_emplace_back_Counter_ref_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_f64::__emplace_back_slow_path_Counter_ref((*this).this_, (*this).__args);
    }
}

impl vector_pair_string_f64_emplace_back_pair_string_f64_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end =
            vector_pair_string_f64::__emplace_back_slow_path_pair_string_f64((*this).this_, (*this).__args);
    }
}

impl vector_unique_ptr_Benchmark_emplace_back_unique_ptr_Benchmark_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end =
            vector_unique_ptr_Benchmark::__emplace_back_slow_path_unique_ptr_Benchmark((*this).this_, (*this).__args);
    }
}

impl vector_vector_isize_emplace_back_vector_isize_ref_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_vector_isize::__emplace_back_slow_path_vector_isize_ref((*this).this_, (*this).__args);
    }
}

impl vector_vector_isize_emplace_back_vector_isize_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_vector_isize::__emplace_back_slow_path_vector_isize((*this).this_, (*this).__args);
    }
}

impl vector_Run {
    #[inline]
    pub unsafe fn __move_range(
        this: *mut Self,
        __from_s: *mut BenchmarkReporter_Run,
        __from_e: *mut BenchmarkReporter_Run,
        __to: *mut BenchmarkReporter_Run,
    ) {
        let old_last = __vector_layout_Run_allocator_Run::__end_ptr(&raw mut (*this).__layout_);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i: *mut BenchmarkReporter_Run = __from_s.offset(n);
            let mut tx = vector_Run__ConstructTransaction::new(this, rt::ptr_diff(__from_e, i) as usize);
            let ___tx = rt::guard(&raw mut tx);
            let mut pos = tx.__pos_;
            while i < __from_e {
                allocator_traits_allocator_Run::construct_Run_Run_0(
                    *__vector_layout_Run_allocator_Run::__alloc(&raw mut (*this).__layout_),
                    __to_address_Run(pos),
                    i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos_ = pos;
            }
        }
        move_backward_Run_ptr_Run_ptr(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn __insert_with_size_c915(
        this: *mut Self,
        __position: __wrap_iter_const_Run_ptr,
        __first: __wrap_iter_Run_ptr,
        __last: __wrap_iter_Run_ptr,
        __n: isize,
    ) -> __wrap_iter_Run_ptr {
        let mut p: *mut BenchmarkReporter_Run =
            __vector_layout_Run_allocator_Run::__begin_ptr(&raw mut (*this).__layout_).offset({
                let a_2 = Self::begin(this);
                op_sub_Run_ptr___wrap_iter_const_Run_ptr_ref(__position, a_2)
            });
        if __n > 0 {
            if __n <= __vector_layout_Run_allocator_Run::__remaining_capacity(&raw const (*this).__layout_) as isize {
                let end = __vector_layout_Run_allocator_Run::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next___wrap_iter_Run_ptr_0(__first, dx);
                    Self::__construct_at_end_9365(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_b0eb(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_b0eb(this, __first, __n, p);
                }
            } else {
                let mut v = rt::room!(__split_buffer_Run_1acd);
                __split_buffer_Run_1acd::ctor(
                    &raw mut v,
                    Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, __vector_layout_Run_allocator_Run::__begin_ptr(&raw mut (*this).__layout_))
                        as usize,
                    *__vector_layout_Run_allocator_Run::__alloc(&raw mut (*this).__layout_),
                );
                let ___v = rt::guard(&raw mut v);
                __split_buffer_Run_1acd::__construct_at_end_with_size___wrap_iter_Run_ptr(
                    &raw mut v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout_Run_allocator_Run::__relocate_with_pivot(&raw mut (*this).__layout_, &raw mut v, p);
            }
        }
        Self::__make_iter(this, p)
    }
}

impl vector_f64 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__construct_at_end(this, __new_size.wrapping_sub(current_size));
            } else {
                let mut v = rt::room!(__split_buffer_f64_6d1d);
                __split_buffer_f64_6d1d::ctor(
                    &raw mut v,
                    Self::__recommend(this, __new_size),
                    current_size,
                    *__vector_layout_f64_allocator_f64::__alloc(&raw mut (*this).__layout_),
                );
                let ___v = rt::guard(&raw mut v);
                __split_buffer_f64_6d1d::__construct_at_end(&raw mut v, __new_size.wrapping_sub(current_size));
                __vector_layout_f64_allocator_f64::__relocate(&raw mut (*this).__layout_, &raw mut v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(
                this,
                __vector_layout_f64_allocator_f64::__begin_ptr(&raw mut (*this).__layout_).add(__new_size),
            );
        }
    }
}
