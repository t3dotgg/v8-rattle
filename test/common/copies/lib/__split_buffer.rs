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

use crate::include::v8_context::Context;
use crate::include::v8_inspector::V8URLBreakpoint;
use crate::include::v8_persistent_handle::Global;
use crate::lib::__filesystem::path::path;
use crate::lib::__iterator::distance::__Cr_distance_T_T_73_400bf;
use crate::lib::__iterator::move_iterator::move_iterator;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::{allocator_traits, allocator_traits_allocator_string};
use crate::lib::__memory::unique_ptr::unique_ptr_SetupGlobalTask;
use crate::lib::__split_buffer::{
    __Cr___split_buffer_03b59, __split_buffer_TestSuite_ptr_357c__ConstructTransaction, __split_buffer_b02f,
    __split_buffer_size_layout_1cef, __split_buffer_size_layout_61b9, __split_buffer_size_layout_8155,
    __split_buffer_size_layout_b65a, __split_buffer_size_layout_d2d1, __split_buffer_size_layout_fe78,
    __split_buffer_string_a8b6__ConstructTransaction,
};
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::string::basic_string;
use crate::lib::variant::variant_WasmValue_PrintSymbol;
use crate::src::copies::lib::__algorithm::move_::move__string_ptr_string_ptr;
use crate::test_::common::copies::lib::__memory::uninitialized_algorithms::{
    __uninitialized_allocator_relocate_2d9d, __uninitialized_allocator_relocate_3af3,
    __uninitialized_allocator_relocate_ab21, __uninitialized_allocator_relocate_allocator_path_path_ptr,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::ExpectationBase;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Environment, TestEventListener, TestInfo, TestProperty, TestSuite,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::src::gtest_internal::TraceInfo;
use crate::tools::wasm::module_inspector::InstructionStatistics_Entry;

impl __split_buffer_size_layout_61b9 {
    /// Relocates the objects in the range `[__first, __first + __n)` to the front of the buffer, then
    /// swaps `__first`, `__n`, and `__capacity` with `__begin_`, `__size_`, and `__capacity_`,
    /// respectively.
    ///
    /// Precondition: `__front_spare() == __n`.
    /// Exceptions: This function has a strong exception guarantee.
    #[inline]
    pub unsafe fn __relocate_path_ptr_ref(
        this: *mut Self,
        __first: *mut *mut path,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_path_path_ptr(
            &raw mut (*this).__front_cap_ as *mut allocator<path>,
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

impl __split_buffer_size_layout_b65a {
    #[inline]
    pub unsafe fn __relocate_TestPartResult_ptr_ref(
        this: *mut Self,
        __first: *mut *mut TestPartResult,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_ab21(
            &raw mut (*this).__front_cap_ as *mut allocator<TestPartResult>,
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

impl __split_buffer_size_layout_8155 {
    #[inline]
    pub unsafe fn __relocate_TestProperty_ptr_ref(
        this: *mut Self,
        __first: *mut *mut TestProperty,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_3af3(
            &raw mut (*this).__front_cap_ as *mut allocator<TestProperty>,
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

impl __split_buffer_size_layout_d2d1 {
    #[inline]
    pub unsafe fn __relocate_TraceInfo_ptr_ref(
        this: *mut Self,
        __first: *mut *mut TraceInfo,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_2d9d(
            &raw mut (*this).__front_cap_ as *mut allocator<TraceInfo>,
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
impl rt::Destroy for __Cr___split_buffer_03b59<*const ExpectationBase> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*const ExpectationBase>) {
        __Cr___split_buffer_03b59::<*const ExpectationBase>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<path> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<path>) {
        __Cr___split_buffer_03b59::<path>::__Cr_dtor_20a22(this)
    }
}

impl rt::Destroy for __split_buffer_b02f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_b02f) { __split_buffer_b02f::__Cr_dtor_ac4b1(this) }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_SetupGlobalTask> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_SetupGlobalTask>) {
        __Cr___split_buffer_03b59::<unique_ptr_SetupGlobalTask>::__Cr_dtor_129b7(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<variant_WasmValue_PrintSymbol> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<variant_WasmValue_PrintSymbol>) {
        __Cr___split_buffer_03b59::<variant_WasmValue_PrintSymbol>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Environment> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Environment>) {
        __Cr___split_buffer_03b59::<*mut Environment>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut TestEventListener> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut TestEventListener>) {
        __Cr___split_buffer_03b59::<*mut TestEventListener>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut TestInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut TestInfo>) {
        __Cr___split_buffer_03b59::<*mut TestInfo>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<TestPartResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<TestPartResult>) {
        __Cr___split_buffer_03b59::<TestPartResult>::__Cr_dtor_25cf1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<TestProperty> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<TestProperty>) {
        __Cr___split_buffer_03b59::<TestProperty>::__Cr_dtor_7311a(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut TestSuite> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut TestSuite>) {
        __Cr___split_buffer_03b59::<*mut TestSuite>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut ExpectationBase> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut ExpectationBase>) {
        __Cr___split_buffer_03b59::<*mut ExpectationBase>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<TraceInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<TraceInfo>) {
        __Cr___split_buffer_03b59::<TraceInfo>::__Cr_dtor_ab1cd(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Global<Context>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Global<Context>>) {
        __Cr___split_buffer_03b59::<Global<Context>>::__Cr_dtor_79863(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<InstructionStatistics_Entry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<InstructionStatistics_Entry>) {
        __Cr___split_buffer_03b59::<InstructionStatistics_Entry>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<V8URLBreakpoint> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<V8URLBreakpoint>) {
        __Cr___split_buffer_03b59::<V8URLBreakpoint>::__Cr_dtor_ac4b1(this)
    }
}

impl __Cr___split_buffer_03b59<path> {
    #[inline]
    pub unsafe fn __Cr_clear_b9b66(this: *mut Self) {
        Self::__destruct_at_end_path_ptr(
            this,
            __split_buffer_size_layout_61b9::begin(this as *mut __split_buffer_size_layout_61b9),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_path_ptr(this: *mut Self, __new_last: *mut path) {
        Self::__destruct_at_end_path_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_path_ptr_false_type(
        this: *mut Self,
        __new_last: *mut path,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_61b9::end(this as *mut __split_buffer_size_layout_61b9);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<path>>::destroy_path_0(
                *__split_buffer_size_layout_61b9::__get_allocator(this as *mut __split_buffer_size_layout_61b9),
                end,
            );
        }
        __split_buffer_size_layout_61b9::__set_sentinel(this as *mut __split_buffer_size_layout_61b9, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_20a22(this: *mut Self) {
        Self::__Cr_clear_b9b66(this);
        if !__split_buffer_size_layout_61b9::__front_cap(this as *mut __split_buffer_size_layout_61b9).is_null() {
            allocator_traits::<allocator<path>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_61b9::__get_allocator(this as *mut __split_buffer_size_layout_61b9),
                __split_buffer_size_layout_61b9::__front_cap(this as *mut __split_buffer_size_layout_61b9),
                __split_buffer_size_layout_61b9::capacity(this as *const __split_buffer_size_layout_61b9),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_SetupGlobalTask> {
    #[inline]
    pub unsafe fn __Cr_clear_a19cd(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_SetupGlobalTask_ptr(
            this,
            __split_buffer_size_layout_1cef::begin(this as *mut __split_buffer_size_layout_1cef),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_SetupGlobalTask_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_SetupGlobalTask,
    ) {
        Self::__destruct_at_end_unique_ptr_SetupGlobalTask_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_SetupGlobalTask_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_SetupGlobalTask,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_1cef::end(this as *mut __split_buffer_size_layout_1cef);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_SetupGlobalTask>>::destroy_unique_ptr_SetupGlobalTask_0(
                *__split_buffer_size_layout_1cef::__get_allocator(this as *mut __split_buffer_size_layout_1cef),
                end,
            );
        }
        __split_buffer_size_layout_1cef::__set_sentinel(this as *mut __split_buffer_size_layout_1cef, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_129b7(this: *mut Self) {
        Self::__Cr_clear_a19cd(this);
        if !__split_buffer_size_layout_1cef::__front_cap(this as *mut __split_buffer_size_layout_1cef).is_null() {
            allocator_traits::<allocator<unique_ptr_SetupGlobalTask>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_1cef::__get_allocator(this as *mut __split_buffer_size_layout_1cef),
                __split_buffer_size_layout_1cef::__front_cap(this as *mut __split_buffer_size_layout_1cef),
                __split_buffer_size_layout_1cef::capacity(this as *const __split_buffer_size_layout_1cef),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<TestPartResult> {
    #[inline]
    pub unsafe fn __Cr_clear_220af(this: *mut Self) {
        Self::__destruct_at_end_TestPartResult_ptr(
            this,
            __split_buffer_size_layout_b65a::begin(this as *mut __split_buffer_size_layout_b65a),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_TestPartResult_ptr(this: *mut Self, __new_last: *mut TestPartResult) {
        Self::__destruct_at_end_TestPartResult_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_TestPartResult_ptr_false_type(
        this: *mut Self,
        __new_last: *mut TestPartResult,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_b65a::end(this as *mut __split_buffer_size_layout_b65a);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<TestPartResult>>::destroy_TestPartResult_0(
                *__split_buffer_size_layout_b65a::__get_allocator(this as *mut __split_buffer_size_layout_b65a),
                end,
            );
        }
        __split_buffer_size_layout_b65a::__set_sentinel(this as *mut __split_buffer_size_layout_b65a, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_25cf1(this: *mut Self) {
        Self::__Cr_clear_220af(this);
        if !__split_buffer_size_layout_b65a::__front_cap(this as *mut __split_buffer_size_layout_b65a).is_null() {
            allocator_traits::<allocator<TestPartResult>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_b65a::__get_allocator(this as *mut __split_buffer_size_layout_b65a),
                __split_buffer_size_layout_b65a::__front_cap(this as *mut __split_buffer_size_layout_b65a),
                __split_buffer_size_layout_b65a::capacity(this as *const __split_buffer_size_layout_b65a),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<TestProperty> {
    #[inline]
    pub unsafe fn __Cr_clear_63bc6(this: *mut Self) {
        Self::__destruct_at_end_TestProperty_ptr(
            this,
            __split_buffer_size_layout_8155::begin(this as *mut __split_buffer_size_layout_8155),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_TestProperty_ptr(this: *mut Self, __new_last: *mut TestProperty) {
        Self::__destruct_at_end_TestProperty_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_TestProperty_ptr_false_type(
        this: *mut Self,
        __new_last: *mut TestProperty,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_8155::end(this as *mut __split_buffer_size_layout_8155);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<TestProperty>>::destroy_TestProperty_0(
                *__split_buffer_size_layout_8155::__get_allocator(this as *mut __split_buffer_size_layout_8155),
                end,
            );
        }
        __split_buffer_size_layout_8155::__set_sentinel(this as *mut __split_buffer_size_layout_8155, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_7311a(this: *mut Self) {
        Self::__Cr_clear_63bc6(this);
        if !__split_buffer_size_layout_8155::__front_cap(this as *mut __split_buffer_size_layout_8155).is_null() {
            allocator_traits::<allocator<TestProperty>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_8155::__get_allocator(this as *mut __split_buffer_size_layout_8155),
                __split_buffer_size_layout_8155::__front_cap(this as *mut __split_buffer_size_layout_8155),
                __split_buffer_size_layout_8155::capacity(this as *const __split_buffer_size_layout_8155),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<TraceInfo> {
    #[inline]
    pub unsafe fn __Cr_clear_2a865(this: *mut Self) {
        Self::__destruct_at_end_TraceInfo_ptr(
            this,
            __split_buffer_size_layout_d2d1::begin(this as *mut __split_buffer_size_layout_d2d1),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_TraceInfo_ptr(this: *mut Self, __new_last: *mut TraceInfo) {
        Self::__destruct_at_end_TraceInfo_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_TraceInfo_ptr_false_type(
        this: *mut Self,
        __new_last: *mut TraceInfo,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_d2d1::end(this as *mut __split_buffer_size_layout_d2d1);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<TraceInfo>>::destroy_TraceInfo_0(
                *__split_buffer_size_layout_d2d1::__get_allocator(this as *mut __split_buffer_size_layout_d2d1),
                end,
            );
        }
        __split_buffer_size_layout_d2d1::__set_sentinel(this as *mut __split_buffer_size_layout_d2d1, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ab1cd(this: *mut Self) {
        Self::__Cr_clear_2a865(this);
        if !__split_buffer_size_layout_d2d1::__front_cap(this as *mut __split_buffer_size_layout_d2d1).is_null() {
            allocator_traits::<allocator<TraceInfo>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_d2d1::__get_allocator(this as *mut __split_buffer_size_layout_d2d1),
                __split_buffer_size_layout_d2d1::__front_cap(this as *mut __split_buffer_size_layout_d2d1),
                __split_buffer_size_layout_d2d1::capacity(this as *const __split_buffer_size_layout_d2d1),
            );
        }
    }
}

impl rt::Destroy for __split_buffer_TestSuite_ptr_357c__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_TestSuite_ptr_357c__ConstructTransaction) {
        __split_buffer_TestSuite_ptr_357c__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl __Cr___split_buffer_03b59<basic_string<i8>> {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_move_iterator_string_ptr_0_move_iterator_string_ptr_move_iterator_string_p_f2f5c(
        this: *mut Self,
        __first: move_iterator<*mut basic_string<i8>>,
        __last: move_iterator<*mut basic_string<i8>>,
    ) {
        Self::__Cr___construct_at_end_with_size_move_iterator_string_ptr_move_iterator_string_ptr_usize_796_ec7c0(
            this,
            __first,
            __Cr_distance_T_T_73_400bf::<basic_string<i8>>(__first, __last) as usize,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_with_size_move_iterator_string_ptr_move_iterator_string_ptr_usize_796_ec7c0(
        this: *mut Self,
        mut __first: move_iterator<*mut basic_string<i8>>,
        __n: usize,
    ) {
        let mut tx = __split_buffer_string_a8b6__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_fe78::end(this as *mut __split_buffer_size_layout_fe78),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_string::__Cr_construct_T_string_ptr_string_ref_361_1effb(
                *__split_buffer_size_layout_fe78::__get_allocator(this as *mut __split_buffer_size_layout_fe78),
                tx.__pos_,
                move_iterator::<*mut basic_string<i8>>::__Cr_op_deref_const_990fd(&raw const __first),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator::<*mut basic_string<i8>>::__Cr_op_inc_4a153(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_string_string_ref_943_f1d06(this: *mut Self, __args: *mut basic_string<i8>) {
        let mut end = __split_buffer_size_layout_fe78::end(this as *mut __split_buffer_size_layout_fe78);
        if __split_buffer_size_layout_fe78::__back_spare(this as *const __split_buffer_size_layout_fe78) == 0 {
            if __split_buffer_size_layout_fe78::__front_spare(this as *const __split_buffer_size_layout_fe78) > 0 {
                let mut d =
                    __split_buffer_size_layout_fe78::__front_spare(this as *const __split_buffer_size_layout_fe78)
                        as isize;
                d = d.wrapping_add(1) / 2;
                end = move__string_ptr_string_ptr(
                    __split_buffer_size_layout_fe78::begin(this as *mut __split_buffer_size_layout_fe78),
                    end,
                    __split_buffer_size_layout_fe78::begin(this as *mut __split_buffer_size_layout_fe78)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout_fe78::__set_valid_range(
                    this as *mut __split_buffer_size_layout_fe78,
                    __split_buffer_size_layout_fe78::begin(this as *mut __split_buffer_size_layout_fe78)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout_fe78::capacity(
                        this as *const __split_buffer_size_layout_fe78,
                    ))
                    .max(1);
                rt::local!(t, Self);
                Self::__Cr_ctor_usize_usize_T_32af3(
                    t,
                    c,
                    c / 4,
                    *__split_buffer_size_layout_fe78::__get_allocator(this as *mut __split_buffer_size_layout_fe78),
                );
                let _t = rt::guard(t);
                Self::__Cr___construct_at_end_move_iterator_string_ptr_0_move_iterator_string_ptr_move_iterator_string_p_f2f5c(t, move_iterator::<*mut basic_string<i8>>::new(__split_buffer_size_layout_fe78::begin(this as *mut __split_buffer_size_layout_fe78)), move_iterator::<*mut basic_string<i8>>::new(end));
                __split_buffer_size_layout_fe78::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout_fe78,
                    t as *mut __split_buffer_size_layout_fe78,
                );
            }
        }
        allocator_traits_allocator_string::__Cr_construct_T_string_ptr_string_ref_361_1effb(
            *__split_buffer_size_layout_fe78::__get_allocator(this as *mut __split_buffer_size_layout_fe78),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_fe78::__set_sentinel(this as *mut __split_buffer_size_layout_fe78, end);
    }
}
