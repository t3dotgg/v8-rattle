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

use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::unique_ptr::unique_ptr_Benchmark;
use crate::lib::__split_buffer::{
    __Cr___split_buffer_03b59, __split_buffer_Run_1acd__ConstructTransaction,
    __split_buffer_f64_6d1d__ConstructTransaction, __split_buffer_size_layout_3c49, __split_buffer_size_layout_47fd,
    __split_buffer_size_layout_67a5, __split_buffer_size_layout_76f2, __split_buffer_size_layout_8809,
    __split_buffer_size_layout_ba6f, __split_buffer_size_layout_e946,
};
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__vector::vector::vector_isize;
use crate::test_::benchmarks::cpp::copies::lib::__memory::uninitialized_algorithms::{
    __uninitialized_allocator_relocate_3bd2, __uninitialized_allocator_relocate_4d6a,
    __uninitialized_allocator_relocate_5c1d, __uninitialized_allocator_relocate_a0e2,
    __uninitialized_allocator_relocate_allocator_Run_Run_ptr,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_Run;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::Statistics;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::CPUInfo_CacheInfo;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::BenchmarkRunner;

impl __split_buffer_size_layout_e946 {
    /// Relocates the objects in the range `[__first, __first + __n)` to the front of the buffer, then
    /// swaps `__first`, `__n`, and `__capacity` with `__begin_`, `__size_`, and `__capacity_`,
    /// respectively.
    ///
    /// Precondition: `__front_spare() == __n`.
    /// Exceptions: This function has a strong exception guarantee.
    #[inline]
    pub unsafe fn __relocate_Run_ptr_ref(
        this: *mut Self,
        __first: *mut *mut BenchmarkReporter_Run,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_Run_Run_ptr(
            &raw mut (*this).__front_cap_ as *mut allocator<BenchmarkReporter_Run>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }

    /// Relocates the objects in the range `[__first, __pivot)` to the front of the buffer, the
    /// objects in `[__pivot, __first + __n)` to the back of the buffer, then swaps `__first`, `__n`,
    /// and `__capacity` with `__begin_`, `__size_`, and `__capacity_`, respectively.
    ///
    /// Preconditions:
    ///   * `__front_spare() == __pivot - __first`
    ///   * `__back_spare() == __last - __pivot`
    /// Exceptions: This function has a strong exception guarantee if `__first == __pivot` or
    /// `__first + __n == __pivot`.
    #[inline]
    pub unsafe fn __relocate_with_pivot_Run_ptr(
        this: *mut Self,
        __pivot: *mut BenchmarkReporter_Run,
        __first: *mut *mut BenchmarkReporter_Run,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut BenchmarkReporter_Run {
        let result = (*this).__begin_;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_allocator_Run_Run_ptr(
            &raw mut (*this).__front_cap_ as *mut allocator<BenchmarkReporter_Run>,
            __pivot,
            last,
            Self::end(this),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_allocator_Run_Run_ptr(
            &raw mut (*this).__front_cap_ as *mut allocator<BenchmarkReporter_Run>,
            *__first,
            __pivot,
            new_begin,
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0; // All the objects have been destroyed by relocating them.
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

impl __split_buffer_size_layout_3c49 {
    #[inline]
    pub unsafe fn __relocate_CacheInfo_ptr_ref(
        this: *mut Self,
        __first: *mut *mut CPUInfo_CacheInfo,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_3bd2(
            &raw mut (*this).__front_cap_ as *mut allocator<CPUInfo_CacheInfo>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_ba6f {
    #[inline]
    pub unsafe fn __relocate_BenchmarkInstance_ptr_ref(
        this: *mut Self,
        __first: *mut *mut BenchmarkInstance,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_5c1d(
            &raw mut (*this).__front_cap_ as *mut allocator<BenchmarkInstance>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_76f2 {
    #[inline]
    pub unsafe fn __relocate_BenchmarkRunner_ptr_ref(
        this: *mut Self,
        __first: *mut *mut BenchmarkRunner,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_a0e2(
            &raw mut (*this).__front_cap_ as *mut allocator<BenchmarkRunner>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_47fd {
    #[inline]
    pub unsafe fn __relocate_Statistics_ptr_ref(
        this: *mut Self,
        __first: *mut *mut Statistics,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_4d6a(
            &raw mut (*this).__front_cap_ as *mut allocator<Statistics>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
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
///
impl rt::Destroy for __Cr___split_buffer_03b59<BenchmarkReporter_Run> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<BenchmarkReporter_Run>) {
        __Cr___split_buffer_03b59::<BenchmarkReporter_Run>::__Cr_dtor_49028(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<CPUInfo_CacheInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<CPUInfo_CacheInfo>) {
        __Cr___split_buffer_03b59::<CPUInfo_CacheInfo>::__Cr_dtor_ab8d7(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<BenchmarkInstance> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<BenchmarkInstance>) {
        __Cr___split_buffer_03b59::<BenchmarkInstance>::__Cr_dtor_95e0f(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<BenchmarkRunner> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<BenchmarkRunner>) {
        __Cr___split_buffer_03b59::<BenchmarkRunner>::__Cr_dtor_3b225(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Statistics> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Statistics>) {
        __Cr___split_buffer_03b59::<Statistics>::__Cr_dtor_962db(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_Benchmark> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_Benchmark>) {
        __Cr___split_buffer_03b59::<unique_ptr_Benchmark>::__Cr_dtor_8e675(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<vector_isize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<vector_isize>) {
        __Cr___split_buffer_03b59::<vector_isize>::__Cr_dtor_625b7(this)
    }
}

impl __Cr___split_buffer_03b59<BenchmarkReporter_Run> {
    #[inline]
    pub unsafe fn __Cr_clear_d948b(this: *mut Self) {
        Self::__destruct_at_end_Run_ptr(
            this,
            __split_buffer_size_layout_e946::begin(this as *mut __split_buffer_size_layout_e946),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Run_ptr(this: *mut Self, __new_last: *mut BenchmarkReporter_Run) {
        Self::__destruct_at_end_Run_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size___wrap_iter_Run_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*mut BenchmarkReporter_Run>,
        __n: usize,
    ) {
        let mut tx = __split_buffer_Run_1acd__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_e946::end(this as *mut __split_buffer_size_layout_e946),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<BenchmarkReporter_Run>>::__Cr_construct_Run_Run_ref_0_allocator_Run_ref_Run_ptr_Run_ref_361_66bf0(*__split_buffer_size_layout_e946::__get_allocator(this as *mut __split_buffer_size_layout_e946), tx.__pos_, __first.op_deref());
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter::<*mut BenchmarkReporter_Run>::__Cr_op_inc_0be8d(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Run_ptr_false_type(
        this: *mut Self,
        __new_last: *mut BenchmarkReporter_Run,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_e946::end(this as *mut __split_buffer_size_layout_e946);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<BenchmarkReporter_Run>>::destroy_Run_0(
                *__split_buffer_size_layout_e946::__get_allocator(this as *mut __split_buffer_size_layout_e946),
                end,
            );
        }
        __split_buffer_size_layout_e946::__set_sentinel(this as *mut __split_buffer_size_layout_e946, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_49028(this: *mut Self) {
        Self::__Cr_clear_d948b(this);
        if !__split_buffer_size_layout_e946::__front_cap(this as *mut __split_buffer_size_layout_e946).is_null() {
            allocator_traits::<allocator<BenchmarkReporter_Run>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_e946::__get_allocator(this as *mut __split_buffer_size_layout_e946),
                __split_buffer_size_layout_e946::__front_cap(this as *mut __split_buffer_size_layout_e946),
                __split_buffer_size_layout_e946::capacity(this as *const __split_buffer_size_layout_e946),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<CPUInfo_CacheInfo> {
    #[inline]
    pub unsafe fn __Cr_clear_e50e5(this: *mut Self) {
        Self::__destruct_at_end_CacheInfo_ptr(
            this,
            __split_buffer_size_layout_3c49::begin(this as *mut __split_buffer_size_layout_3c49),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_CacheInfo_ptr(this: *mut Self, __new_last: *mut CPUInfo_CacheInfo) {
        Self::__destruct_at_end_CacheInfo_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_CacheInfo_ptr_false_type(
        this: *mut Self,
        __new_last: *mut CPUInfo_CacheInfo,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_3c49::end(this as *mut __split_buffer_size_layout_3c49);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<CPUInfo_CacheInfo>>::destroy_CacheInfo_0(
                *__split_buffer_size_layout_3c49::__get_allocator(this as *mut __split_buffer_size_layout_3c49),
                end,
            );
        }
        __split_buffer_size_layout_3c49::__set_sentinel(this as *mut __split_buffer_size_layout_3c49, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ab8d7(this: *mut Self) {
        Self::__Cr_clear_e50e5(this);
        if !__split_buffer_size_layout_3c49::__front_cap(this as *mut __split_buffer_size_layout_3c49).is_null() {
            allocator_traits::<allocator<CPUInfo_CacheInfo>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_3c49::__get_allocator(this as *mut __split_buffer_size_layout_3c49),
                __split_buffer_size_layout_3c49::__front_cap(this as *mut __split_buffer_size_layout_3c49),
                __split_buffer_size_layout_3c49::capacity(this as *const __split_buffer_size_layout_3c49),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<BenchmarkInstance> {
    #[inline]
    pub unsafe fn __Cr_clear_36af3(this: *mut Self) {
        Self::__destruct_at_end_BenchmarkInstance_ptr(
            this,
            __split_buffer_size_layout_ba6f::begin(this as *mut __split_buffer_size_layout_ba6f),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_BenchmarkInstance_ptr(this: *mut Self, __new_last: *mut BenchmarkInstance) {
        Self::__destruct_at_end_BenchmarkInstance_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_BenchmarkInstance_ptr_false_type(
        this: *mut Self,
        __new_last: *mut BenchmarkInstance,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_ba6f::end(this as *mut __split_buffer_size_layout_ba6f);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<BenchmarkInstance>>::destroy_BenchmarkInstance_0(
                *__split_buffer_size_layout_ba6f::__get_allocator(this as *mut __split_buffer_size_layout_ba6f),
                end,
            );
        }
        __split_buffer_size_layout_ba6f::__set_sentinel(this as *mut __split_buffer_size_layout_ba6f, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_95e0f(this: *mut Self) {
        Self::__Cr_clear_36af3(this);
        if !__split_buffer_size_layout_ba6f::__front_cap(this as *mut __split_buffer_size_layout_ba6f).is_null() {
            allocator_traits::<allocator<BenchmarkInstance>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_ba6f::__get_allocator(this as *mut __split_buffer_size_layout_ba6f),
                __split_buffer_size_layout_ba6f::__front_cap(this as *mut __split_buffer_size_layout_ba6f),
                __split_buffer_size_layout_ba6f::capacity(this as *const __split_buffer_size_layout_ba6f),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<BenchmarkRunner> {
    #[inline]
    pub unsafe fn __Cr_clear_ab712(this: *mut Self) {
        Self::__destruct_at_end_BenchmarkRunner_ptr(
            this,
            __split_buffer_size_layout_76f2::begin(this as *mut __split_buffer_size_layout_76f2),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_BenchmarkRunner_ptr(this: *mut Self, __new_last: *mut BenchmarkRunner) {
        Self::__destruct_at_end_BenchmarkRunner_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_BenchmarkRunner_ptr_false_type(
        this: *mut Self,
        __new_last: *mut BenchmarkRunner,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_76f2::end(this as *mut __split_buffer_size_layout_76f2);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<BenchmarkRunner>>::destroy_BenchmarkRunner_0(
                *__split_buffer_size_layout_76f2::__get_allocator(this as *mut __split_buffer_size_layout_76f2),
                end,
            );
        }
        __split_buffer_size_layout_76f2::__set_sentinel(this as *mut __split_buffer_size_layout_76f2, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_3b225(this: *mut Self) {
        Self::__Cr_clear_ab712(this);
        if !__split_buffer_size_layout_76f2::__front_cap(this as *mut __split_buffer_size_layout_76f2).is_null() {
            allocator_traits::<allocator<BenchmarkRunner>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_76f2::__get_allocator(this as *mut __split_buffer_size_layout_76f2),
                __split_buffer_size_layout_76f2::__front_cap(this as *mut __split_buffer_size_layout_76f2),
                __split_buffer_size_layout_76f2::capacity(this as *const __split_buffer_size_layout_76f2),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<Statistics> {
    #[inline]
    pub unsafe fn __Cr_clear_e4e72(this: *mut Self) {
        Self::__destruct_at_end_Statistics_ptr(
            this,
            __split_buffer_size_layout_47fd::begin(this as *mut __split_buffer_size_layout_47fd),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Statistics_ptr(this: *mut Self, __new_last: *mut Statistics) {
        Self::__destruct_at_end_Statistics_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Statistics_ptr_false_type(
        this: *mut Self,
        __new_last: *mut Statistics,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_47fd::end(this as *mut __split_buffer_size_layout_47fd);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<Statistics>>::destroy_Statistics_0(
                *__split_buffer_size_layout_47fd::__get_allocator(this as *mut __split_buffer_size_layout_47fd),
                end,
            );
        }
        __split_buffer_size_layout_47fd::__set_sentinel(this as *mut __split_buffer_size_layout_47fd, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_962db(this: *mut Self) {
        Self::__Cr_clear_e4e72(this);
        if !__split_buffer_size_layout_47fd::__front_cap(this as *mut __split_buffer_size_layout_47fd).is_null() {
            allocator_traits::<allocator<Statistics>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_47fd::__get_allocator(this as *mut __split_buffer_size_layout_47fd),
                __split_buffer_size_layout_47fd::__front_cap(this as *mut __split_buffer_size_layout_47fd),
                __split_buffer_size_layout_47fd::capacity(this as *const __split_buffer_size_layout_47fd),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_Benchmark> {
    #[inline]
    pub unsafe fn __Cr_clear_694cd(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_Benchmark_ptr(
            this,
            __split_buffer_size_layout_8809::begin(this as *mut __split_buffer_size_layout_8809),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Benchmark_ptr(this: *mut Self, __new_last: *mut unique_ptr_Benchmark) {
        Self::__destruct_at_end_unique_ptr_Benchmark_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Benchmark_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_Benchmark,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_8809::end(this as *mut __split_buffer_size_layout_8809);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_Benchmark>>::destroy_unique_ptr_Benchmark_0(
                *__split_buffer_size_layout_8809::__get_allocator(this as *mut __split_buffer_size_layout_8809),
                end,
            );
        }
        __split_buffer_size_layout_8809::__set_sentinel(this as *mut __split_buffer_size_layout_8809, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_8e675(this: *mut Self) {
        Self::__Cr_clear_694cd(this);
        if !__split_buffer_size_layout_8809::__front_cap(this as *mut __split_buffer_size_layout_8809).is_null() {
            allocator_traits::<allocator<unique_ptr_Benchmark>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_8809::__get_allocator(this as *mut __split_buffer_size_layout_8809),
                __split_buffer_size_layout_8809::__front_cap(this as *mut __split_buffer_size_layout_8809),
                __split_buffer_size_layout_8809::capacity(this as *const __split_buffer_size_layout_8809),
            );
        }
    }
}

impl rt::Destroy for __split_buffer_Run_1acd__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Run_1acd__ConstructTransaction) {
        __split_buffer_Run_1acd__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_f64_6d1d__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_f64_6d1d__ConstructTransaction) {
        __split_buffer_f64_6d1d__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl __Cr___split_buffer_03b59<f64> {
    ///  Default constructs __n objects starting at `end()`
    ///  throws if construction throws
    ///  Precondition:  __n > 0
    ///  Precondition:  size() + __n <= capacity()
    ///  Postcondition:  size() == size() + __n
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_27c26(this: *mut Self, __n: usize) {
        let mut tx = __split_buffer_f64_6d1d__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_67a5::end(this as *mut __split_buffer_size_layout_67a5),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<f64>>::construct_f64_0(
                *__split_buffer_size_layout_67a5::__get_allocator(this as *mut __split_buffer_size_layout_67a5),
                tx.__pos_,
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }
}
