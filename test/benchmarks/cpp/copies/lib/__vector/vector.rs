//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector.h

use crate::lib::__iterator::distance::__Cr_distance_T_T_73_d2a2d;
use crate::lib::__iterator::next::__Cr_next_T_isize_28_989f9;
use crate::lib::__iterator::wrap_iter::{__Cr_op_sub_T_T_218_e6543, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::unique_ptr::unique_ptr_Benchmark;
use crate::lib::__split_buffer::{
    __Cr___split_buffer_03b59, __split_buffer_size_layout_3bb9, __split_buffer_size_layout_3c49,
    __split_buffer_size_layout_47fd, __split_buffer_size_layout_67a5, __split_buffer_size_layout_76f2,
    __split_buffer_size_layout_ba6f, __split_buffer_size_layout_e946,
};
use crate::lib::__thread::thread::thread;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::exception_guard::{__Cr___make_exception_guard_T_135_366b1, __exception_guard_noexceptions};
use crate::lib::__utility::pair::pair_const_string_f64;
use crate::lib::__vector::layout::{
    __vector_layout_3d6f, __vector_layout_BenchmarkRunner_13a6, __vector_layout_CacheInfo_allocator_CacheInfo,
    __vector_layout_Run_allocator_Run, __vector_layout_Statistics_allocator_Statistics, __vector_layout_f05f,
    __vector_layout_f64_allocator_f64, __vector_layout_pair_string_f64_63a3, __vector_layout_thread_allocator_thread,
};
use crate::lib::__vector::vector::{
    vector_BenchmarkInstance, vector_BenchmarkInstance___destroy_vector, vector_BenchmarkRunner,
    vector_BenchmarkRunner___destroy_vector, vector_CacheInfo, vector_CacheInfo___destroy_vector, vector_Run,
    vector_Run__ConstructTransaction, vector_Run___destroy_vector, vector_Statistics,
    vector_Statistics___destroy_vector, vector_f64, vector_pair_string_f64, vector_thread,
    vector_thread__ConstructTransaction, vector_thread___destroy_vector, vector_unique_ptr_Benchmark,
    vector_unique_ptr_Benchmark___destroy_vector, vector_vector_isize, vector_vector_isize__ConstructTransaction,
};
use crate::lib::string::basic_string;
use crate::test_::benchmarks::cpp::copies::lib::__algorithm::copy_n::__copy_n_3ccb;
use crate::test_::benchmarks::cpp::copies::lib::__algorithm::move_backward::move_backward_Run_ptr_Run_ptr;
use crate::test_::benchmarks::cpp::copies::lib::__memory::uninitialized_algorithms::__uninitialized_allocator_copy_allocator_Run_0434;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::{
    BenchmarkReporter_PerFamilyRunReports, BenchmarkReporter_Run,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{StatisticUnit, Statistics};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::CPUInfo_CacheInfo;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::BenchmarkRunner;
use crate::third_party::google_benchmark_chrome::src::src::perf_counters::PerfCountersMeasurement;

impl rt::Destroy for vector_Run {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Run) { vector_Run::__Cr_dtor_8672e(this) }
}

impl rt::Destroy for vector_CacheInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_CacheInfo) { vector_CacheInfo::__Cr_dtor_f775d(this) }
}

impl rt::Destroy for vector_BenchmarkInstance {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_BenchmarkInstance) { vector_BenchmarkInstance::__Cr_dtor_b8e45(this) }
}

impl rt::Destroy for vector_BenchmarkRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_BenchmarkRunner) { vector_BenchmarkRunner::__Cr_dtor_450bd(this) }
}

impl rt::Destroy for vector_vector_isize {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_isize) { vector_vector_isize::__Cr_dtor_ac359(this) }
}

impl vector_thread {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_b1d51(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_thread_allocator_thread::new();
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_thread___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_thread___destroy_vector>(
            &raw mut guard,
            vector_thread___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_b2ecd(this, __n);
        }
        __exception_guard_noexceptions::<vector_thread___destroy_vector>::__complete(&raw mut guard);
    }

    ///  Default constructs __n objects starting at __layout_.__end_ptr()
    ///  throws if construction throws
    ///  Precondition:  __n > 0
    ///  Precondition:  size() + __n <= capacity()
    ///  Postcondition:  size() == size() + __n
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_b2ecd(this: *mut Self, __n: usize) {
        let mut tx = vector_thread__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const thread != new_end {
            allocator_traits::<allocator<thread>>::construct_thread_0(
                *__vector_layout_thread_allocator_thread::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl vector_Run___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_0abe6(this: *mut Self) {
        if !__vector_layout_Run_allocator_Run::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_Run::__Cr_clear_0e228((*this).__vec_);
            allocator_traits::<allocator<BenchmarkReporter_Run>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_Run_allocator_Run::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_Run_allocator_Run::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_Run::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_CacheInfo___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_e799b(this: *mut Self) {
        if !__vector_layout_CacheInfo_allocator_CacheInfo::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_CacheInfo::__Cr_clear_fdb66((*this).__vec_);
            allocator_traits::<allocator<CPUInfo_CacheInfo>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_CacheInfo_allocator_CacheInfo::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_CacheInfo_allocator_CacheInfo::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_CacheInfo::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_BenchmarkInstance___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_29a66(this: *mut Self) {
        if !__vector_layout_3d6f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_BenchmarkInstance::__Cr_clear_74e94((*this).__vec_);
            allocator_traits::<allocator<BenchmarkInstance>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_3d6f::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_3d6f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_BenchmarkInstance::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_BenchmarkRunner___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_78abe(this: *mut Self) {
        if !__vector_layout_BenchmarkRunner_13a6::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_BenchmarkRunner::__Cr_clear_69890((*this).__vec_);
            allocator_traits::<allocator<BenchmarkRunner>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_BenchmarkRunner_13a6::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_BenchmarkRunner_13a6::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_BenchmarkRunner::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_Statistics___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_361b0(this: *mut Self) {
        if !__vector_layout_Statistics_allocator_Statistics::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null()
        {
            vector_Statistics::__Cr_clear_a8e44((*this).__vec_);
            allocator_traits::<allocator<Statistics>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_Statistics_allocator_Statistics::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_Statistics_allocator_Statistics::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_Statistics::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_Benchmark___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_4009e(this: *mut Self) {
        if !__vector_layout_f05f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_Benchmark::__Cr_clear_8fa75((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_Benchmark>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_f05f::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_f05f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_Benchmark::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_Run {
    #[inline]
    pub unsafe fn __Cr_dtor_8672e(this: *mut Self) {
        vector_Run___destroy_vector::__Cr_call_0abe6(&mut vector_Run___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn op_assign_vector_Run_ref(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__move_assign_vector_Run_ref(this, __x, rt::zeroed!(integral_constant<bool>));
        this
    }

    ///
    /// [vector.modifiers], modifiers
    ///
    #[inline]
    pub unsafe fn push_back_Run_ref(this: *mut Self, __x: *const BenchmarkReporter_Run) {
        Self::emplace_back_Run_ref(this, __x);
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_Run_ptr_0(
        this: *mut Self,
        __position: __wrap_iter<*const BenchmarkReporter_Run>,
        __first: __wrap_iter<*mut BenchmarkReporter_Run>,
        __last: __wrap_iter<*mut BenchmarkReporter_Run>,
    ) -> __wrap_iter<*mut BenchmarkReporter_Run> {
        Self::__insert_with_size_c915(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_d2a2d::<BenchmarkReporter_Run>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __Cr_clear_0e228(this: *mut Self) {
        Self::__base_destruct_at_end_Run_ptr(
            this,
            __vector_layout_Run_allocator_Run::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_b0eb(
        this: *mut Self,
        __first: __wrap_iter<*mut BenchmarkReporter_Run>,
        __n: isize,
        __position: *mut BenchmarkReporter_Run,
    ) {
        __copy_n_3ccb(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_Run_ptr(this: *mut Self, __new_last: *mut BenchmarkReporter_Run) {
        let mut soon_to_be_end = __vector_layout_Run_allocator_Run::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<BenchmarkReporter_Run>>::destroy_Run_0(
                *__vector_layout_Run_allocator_Run::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_Run_allocator_Run::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___vdeallocate_5abaf(this: *mut Self) {
        if !__vector_layout_Run_allocator_Run::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::__Cr_clear_0e228(this);
            allocator_traits::<allocator<BenchmarkReporter_Run>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_Run_allocator_Run::__alloc(&raw mut (*this).__layout_),
                __vector_layout_Run_allocator_Run::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_Run_allocator_Run::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_9365(
        this: *mut Self,
        __first: __wrap_iter<*mut BenchmarkReporter_Run>,
        __last: __wrap_iter<*mut BenchmarkReporter_Run>,
        __n: usize,
    ) {
        let mut tx = vector_Run__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_allocator_Run_0434(
            __vector_layout_Run_allocator_Run::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __move_assign_vector_Run_ref(this: *mut Self, __c: *mut Self, p2: integral_constant<bool>) {
        Self::__Cr___vdeallocate_5abaf(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        __vector_layout_Run_allocator_Run::__move_assign_without_allocator(
            &raw mut (*this).__layout_,
            &raw mut (*__c).__layout_,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Run_ref(
        this: *mut Self,
        __args: *const BenchmarkReporter_Run,
    ) -> *mut BenchmarkReporter_Run {
        rt::local!(v, __Cr___split_buffer_03b59<BenchmarkReporter_Run>);
        __Cr___split_buffer_03b59::<BenchmarkReporter_Run>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Run_allocator_Run::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_e946::end(v as *mut __split_buffer_size_layout_e946);
        allocator_traits::<allocator<BenchmarkReporter_Run>>::__Cr_construct_Run_Run_ref_0_allocator_Run_ref_Run_ptr_Run_ref_361_28caf(*__vector_layout_Run_allocator_Run::__alloc(&raw mut (*this).__layout_), end, __args);
        end = end.add(1);
        __split_buffer_size_layout_e946::__set_sentinel(v as *mut __split_buffer_size_layout_e946, end);
        __vector_layout_Run_allocator_Run::__relocate___split_buffer_Run_1acd_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Run_ref(
        this: *mut Self,
        __args: *const BenchmarkReporter_Run,
    ) -> *mut BenchmarkReporter_Run {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<BenchmarkReporter_Run>>::__Cr_construct_Run_Run_ref_0_allocator_Run_ref_Run_ptr_Run_ref_361_28caf(*__vector_layout_Run_allocator_Run::__alloc(&raw mut (*this).__layout_), __vector_layout_Run_allocator_Run::__end_ptr(&raw mut (*this).__layout_), __args);
            __vector_layout_Run_allocator_Run::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Run_ref(this, __args);
        }
        __vector_layout_Run_allocator_Run::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn __move_range_Run_ptr(
        this: *mut Self,
        __from_s: *mut BenchmarkReporter_Run,
        __from_e: *mut BenchmarkReporter_Run,
        __to: *mut BenchmarkReporter_Run,
    ) {
        let old_last = __vector_layout_Run_allocator_Run::__end_ptr(&raw mut (*this).__layout_);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            let mut tx =
                vector_Run__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, rt::ptr_diff(__from_e, i) as usize);
            let _tx = rt::guard(&raw mut tx);
            let mut pos = tx.__pos_;
            while i < __from_e {
                allocator_traits::<allocator<BenchmarkReporter_Run>>::construct_Run_Run_0(
                    *__vector_layout_Run_allocator_Run::__alloc(&raw mut (*this).__layout_),
                    pos,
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
        __position: __wrap_iter<*const BenchmarkReporter_Run>,
        __first: __wrap_iter<*mut BenchmarkReporter_Run>,
        __last: __wrap_iter<*mut BenchmarkReporter_Run>,
        __n: isize,
    ) -> __wrap_iter<*mut BenchmarkReporter_Run> {
        let mut p = __vector_layout_Run_allocator_Run::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<BenchmarkReporter_Run>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= __vector_layout_Run_allocator_Run::__remaining_capacity(&raw const (*this).__layout_) as isize {
                let end = __vector_layout_Run_allocator_Run::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = __Cr_next_T_isize_28_989f9::<BenchmarkReporter_Run>(__first, dx);
                    Self::__construct_at_end_9365(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_Run_ptr(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_b0eb(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_Run_ptr(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_b0eb(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<BenchmarkReporter_Run>);
                __Cr___split_buffer_03b59::<BenchmarkReporter_Run>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, __vector_layout_Run_allocator_Run::__begin_ptr(&raw mut (*this).__layout_))
                        as usize,
                    *__vector_layout_Run_allocator_Run::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<BenchmarkReporter_Run>::__construct_at_end_with_size___wrap_iter_Run_ptr(
                    v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout_Run_allocator_Run::__relocate_with_pivot___split_buffer_Run_1acd_ref(
                    &raw mut (*this).__layout_,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }
}

impl vector_CacheInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_f775d(this: *mut Self) {
        vector_CacheInfo___destroy_vector::__Cr_call_e799b(&mut vector_CacheInfo___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn push_back_CacheInfo_ref(this: *mut Self, __x: *const CPUInfo_CacheInfo) {
        Self::emplace_back_CacheInfo_ref(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_fdb66(this: *mut Self) {
        Self::__base_destruct_at_end_CacheInfo_ptr(
            this,
            __vector_layout_CacheInfo_allocator_CacheInfo::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_CacheInfo_ptr(this: *mut Self, __new_last: *mut CPUInfo_CacheInfo) {
        let mut soon_to_be_end = __vector_layout_CacheInfo_allocator_CacheInfo::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<CPUInfo_CacheInfo>>::destroy_CacheInfo_0(
                *__vector_layout_CacheInfo_allocator_CacheInfo::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_CacheInfo_allocator_CacheInfo::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_CacheInfo_ref(
        this: *mut Self,
        __args: *const CPUInfo_CacheInfo,
    ) -> *mut CPUInfo_CacheInfo {
        rt::local!(v, __Cr___split_buffer_03b59<CPUInfo_CacheInfo>);
        __Cr___split_buffer_03b59::<CPUInfo_CacheInfo>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_CacheInfo_allocator_CacheInfo::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_3c49::end(v as *mut __split_buffer_size_layout_3c49);
        allocator_traits::<allocator<CPUInfo_CacheInfo>>::construct_CacheInfo_CacheInfo_ref_0(
            *__vector_layout_CacheInfo_allocator_CacheInfo::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_3c49::__set_sentinel(v as *mut __split_buffer_size_layout_3c49, end);
        __vector_layout_CacheInfo_allocator_CacheInfo::__relocate___split_buffer_CacheInfo_6125_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_CacheInfo_ref(
        this: *mut Self,
        __args: *const CPUInfo_CacheInfo,
    ) -> *mut CPUInfo_CacheInfo {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<CPUInfo_CacheInfo>>::construct_CacheInfo_CacheInfo_ref_0(
                *__vector_layout_CacheInfo_allocator_CacheInfo::__alloc(&raw mut (*this).__layout_),
                __vector_layout_CacheInfo_allocator_CacheInfo::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_CacheInfo_allocator_CacheInfo::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_CacheInfo_ref(this, __args);
        }
        __vector_layout_CacheInfo_allocator_CacheInfo::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_BenchmarkInstance {
    #[inline]
    pub unsafe fn __Cr_dtor_b8e45(this: *mut Self) {
        vector_BenchmarkInstance___destroy_vector::__Cr_call_29a66(
            &mut vector_BenchmarkInstance___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn push_back_BenchmarkInstance_ref(this: *mut Self, __x: *mut BenchmarkInstance) {
        Self::emplace_back_BenchmarkInstance(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_74e94(this: *mut Self) {
        Self::__base_destruct_at_end_BenchmarkInstance_ptr(
            this,
            __vector_layout_3d6f::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_BenchmarkInstance_ptr(this: *mut Self, __new_last: *mut BenchmarkInstance) {
        let mut soon_to_be_end = __vector_layout_3d6f::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<BenchmarkInstance>>::destroy_BenchmarkInstance_0(
                *__vector_layout_3d6f::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_3d6f::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_07c51(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<BenchmarkInstance>);
            __Cr___split_buffer_03b59::<BenchmarkInstance>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_3d6f::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_3d6f::__relocate___split_buffer_4c01_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_BenchmarkInstance(
        this: *mut Self,
        __args: *mut BenchmarkInstance,
    ) -> *mut BenchmarkInstance {
        rt::local!(v, __Cr___split_buffer_03b59<BenchmarkInstance>);
        __Cr___split_buffer_03b59::<BenchmarkInstance>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_3d6f::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_ba6f::end(v as *mut __split_buffer_size_layout_ba6f);
        allocator_traits::<allocator<BenchmarkInstance>>::construct_8abe(
            *__vector_layout_3d6f::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_ba6f::__set_sentinel(v as *mut __split_buffer_size_layout_ba6f, end);
        __vector_layout_3d6f::__relocate___split_buffer_4c01_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_BenchmarkInstance(
        this: *mut Self,
        __args: *mut BenchmarkInstance,
    ) -> *mut BenchmarkInstance {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<BenchmarkInstance>>::construct_8abe(
                *__vector_layout_3d6f::__alloc(&raw mut (*this).__layout_),
                __vector_layout_3d6f::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_3d6f::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_BenchmarkInstance(this, __args);
        }
        __vector_layout_3d6f::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_BenchmarkRunner {
    #[inline]
    pub unsafe fn __Cr_dtor_450bd(this: *mut Self) {
        vector_BenchmarkRunner___destroy_vector::__Cr_call_78abe(&mut vector_BenchmarkRunner___destroy_vector::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn __Cr_clear_69890(this: *mut Self) {
        Self::__base_destruct_at_end_BenchmarkRunner_ptr(
            this,
            __vector_layout_BenchmarkRunner_13a6::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_BenchmarkRunner_ptr(this: *mut Self, __new_last: *mut BenchmarkRunner) {
        let mut soon_to_be_end = __vector_layout_BenchmarkRunner_13a6::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<BenchmarkRunner>>::destroy_BenchmarkRunner_0(
                *__vector_layout_BenchmarkRunner_13a6::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_BenchmarkRunner_13a6::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_8ba92(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<BenchmarkRunner>);
            __Cr___split_buffer_03b59::<BenchmarkRunner>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_BenchmarkRunner_13a6::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_BenchmarkRunner_13a6::__relocate___split_buffer_BenchmarkRunner_10a1_ref(
                &raw mut (*this).__layout_,
                v,
            );
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ba03(
        this: *mut Self,
        __args: *const BenchmarkInstance,
        __args_2: *mut *mut PerfCountersMeasurement,
        __args_3: *mut *mut BenchmarkReporter_PerFamilyRunReports,
    ) -> *mut BenchmarkRunner {
        rt::local!(v, __Cr___split_buffer_03b59<BenchmarkRunner>);
        __Cr___split_buffer_03b59::<BenchmarkRunner>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_BenchmarkRunner_13a6::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_76f2::end(v as *mut __split_buffer_size_layout_76f2);
        allocator_traits::<allocator<BenchmarkRunner>>::construct_BenchmarkRunner_a841(
            *__vector_layout_BenchmarkRunner_13a6::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            *__args_2,
            *__args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout_76f2::__set_sentinel(v as *mut __split_buffer_size_layout_76f2, end);
        __vector_layout_BenchmarkRunner_13a6::__relocate___split_buffer_BenchmarkRunner_10a1_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_cbae(
        this: *mut Self,
        __args: *const BenchmarkInstance,
        __args_2: *mut *mut PerfCountersMeasurement,
        __args_3: *mut *mut BenchmarkReporter_PerFamilyRunReports,
    ) -> *mut BenchmarkRunner {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<BenchmarkRunner>>::construct_BenchmarkRunner_a841(
                *__vector_layout_BenchmarkRunner_13a6::__alloc(&raw mut (*this).__layout_),
                __vector_layout_BenchmarkRunner_13a6::__end_ptr(&raw mut (*this).__layout_),
                __args,
                *__args_2,
                *__args_3,
            );
            __vector_layout_BenchmarkRunner_13a6::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_ba03(this, __args, __args_2, __args_3);
        }
        __vector_layout_BenchmarkRunner_13a6::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_Statistics {
    #[inline]
    pub unsafe fn __Cr_dtor_9f6f9(this: *mut Self) {
        vector_Statistics___destroy_vector::__Cr_call_361b0(&mut vector_Statistics___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_a8e44(this: *mut Self) {
        Self::__base_destruct_at_end_Statistics_ptr(
            this,
            __vector_layout_Statistics_allocator_Statistics::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_Statistics_ptr(this: *mut Self, __new_last: *mut Statistics) {
        let mut soon_to_be_end = __vector_layout_Statistics_allocator_Statistics::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<Statistics>>::destroy_Statistics_0(
                *__vector_layout_Statistics_allocator_Statistics::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_Statistics_allocator_Statistics::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_ref_017c(
        this: *mut Self,
        __args: *const basic_string<i8>,
        __args_2: *mut Option<unsafe fn(*const vector_f64) -> f64>,
        __args_3: *mut StatisticUnit,
    ) -> *mut Statistics {
        rt::local!(v, __Cr___split_buffer_03b59<Statistics>);
        __Cr___split_buffer_03b59::<Statistics>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Statistics_allocator_Statistics::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_47fd::end(v as *mut __split_buffer_size_layout_47fd);
        allocator_traits::<allocator<Statistics>>::construct_Statistics_fa1b(
            *__vector_layout_Statistics_allocator_Statistics::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            *__args_2,
            *__args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout_47fd::__set_sentinel(v as *mut __split_buffer_size_layout_47fd, end);
        __vector_layout_Statistics_allocator_Statistics::__relocate___split_buffer_Statistics_6bb6_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_string_ref_7d0a(
        this: *mut Self,
        __args: *const basic_string<i8>,
        __args_2: *mut Option<unsafe fn(*const vector_f64) -> f64>,
        __args_3: *mut StatisticUnit,
    ) -> *mut Statistics {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Statistics>>::construct_Statistics_fa1b(
                *__vector_layout_Statistics_allocator_Statistics::__alloc(&raw mut (*this).__layout_),
                __vector_layout_Statistics_allocator_Statistics::__end_ptr(&raw mut (*this).__layout_),
                __args,
                *__args_2,
                *__args_3,
            );
            __vector_layout_Statistics_allocator_Statistics::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_string_ref_017c(this, __args, __args_2, __args_3);
        }
        __vector_layout_Statistics_allocator_Statistics::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_unique_ptr_Benchmark {
    #[inline]
    pub unsafe fn __Cr_dtor_e14ba(this: *mut Self) {
        vector_unique_ptr_Benchmark___destroy_vector::__Cr_call_4009e(
            &mut vector_unique_ptr_Benchmark___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_8fa75(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_Benchmark_ptr(
            this,
            __vector_layout_f05f::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_Benchmark_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_Benchmark,
    ) {
        let mut soon_to_be_end = __vector_layout_f05f::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_Benchmark>>::destroy_unique_ptr_Benchmark_0(
                *__vector_layout_f05f::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_f05f::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_pair_string_f64 {
    #[inline]
    pub unsafe fn push_back_pair_string_f64_ref(this: *mut Self, __x: *mut pair_const_string_f64) {
        Self::emplace_back_pair_string_f64(this, __x);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_pair_string_f64(
        this: *mut Self,
        __args: *mut pair_const_string_f64,
    ) -> *mut pair_const_string_f64 {
        rt::local!(v, __Cr___split_buffer_03b59<pair_const_string_f64>);
        __Cr___split_buffer_03b59::<pair_const_string_f64>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_pair_string_f64_63a3::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_3bb9::end(v as *mut __split_buffer_size_layout_3bb9);
        allocator_traits::<allocator<pair_const_string_f64>>::__Cr_construct_T_T_T_361_995b3(
            *__vector_layout_pair_string_f64_63a3::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_3bb9::__set_sentinel(v as *mut __split_buffer_size_layout_3bb9, end);
        __vector_layout_pair_string_f64_63a3::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<pair_const_string_f64>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_pair_string_f64(
        this: *mut Self,
        __args: *mut pair_const_string_f64,
    ) -> *mut pair_const_string_f64 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<pair_const_string_f64>>::__Cr_construct_T_T_T_361_995b3(
                *__vector_layout_pair_string_f64_63a3::__alloc(&raw mut (*this).__layout_),
                __vector_layout_pair_string_f64_63a3::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_pair_string_f64_63a3::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_pair_string_f64(this, __args);
        }
        __vector_layout_pair_string_f64_63a3::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl rt::Destroy for vector_Run__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Run__ConstructTransaction) {
        vector_Run__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_thread__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_thread__ConstructTransaction) {
        vector_thread__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_vector_isize__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_isize__ConstructTransaction) {
        vector_vector_isize__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl vector_f64 {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Counter_ref(this: *mut Self, __args: *const Counter) -> *mut f64 {
        rt::local!(v, __Cr___split_buffer_03b59<f64>);
        __Cr___split_buffer_03b59::<f64>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_f64_allocator_f64::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_67a5::end(v as *mut __split_buffer_size_layout_67a5);
        allocator_traits::<allocator<f64>>::construct_f64_Counter_ref_0(
            *__vector_layout_f64_allocator_f64::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_67a5::__set_sentinel(v as *mut __split_buffer_size_layout_67a5, end);
        __vector_layout_f64_allocator_f64::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<f64>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Counter_ref(this: *mut Self, __args: *const Counter) -> *mut f64 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<f64>>::construct_f64_Counter_ref_0(
                *__vector_layout_f64_allocator_f64::__alloc(&raw mut (*this).__layout_),
                __vector_layout_f64_allocator_f64::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_f64_allocator_f64::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Counter_ref(this, __args);
        }
        __vector_layout_f64_allocator_f64::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn __Cr_resize_usize_88d18(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__Cr___construct_at_end_usize_4cd42(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<f64>);
                __Cr___split_buffer_03b59::<f64>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, __new_size),
                    current_size,
                    *__vector_layout_f64_allocator_f64::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<f64>::__Cr___construct_at_end_usize_27c26(
                    v,
                    __new_size.wrapping_sub(current_size),
                );
                __vector_layout_f64_allocator_f64::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<f64>>(
                    &raw mut (*this).__layout_,
                    v,
                );
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(
                this,
                __vector_layout_f64_allocator_f64::__begin_ptr(&raw mut (*this).__layout_).add(__new_size),
            );
        }
    }
}
