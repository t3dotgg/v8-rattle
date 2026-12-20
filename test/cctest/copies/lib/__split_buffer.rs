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

use crate::include::v8_local_handle::LocalUnchecked;
use crate::include::v8_metrics::Recorder_ContextId;
use crate::include::v8_object::Object;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::unique_ptr::{unique_ptr_ApiTestFuzzer, unique_ptr_MockTraceObject};
use crate::lib::__split_buffer::{
    __Cr___split_buffer_03b59, __split_buffer_Node_ptr_9a6d__ConstructTransaction, __split_buffer_size_layout_04b5,
    __split_buffer_size_layout_71aa, __split_buffer_size_layout_9ff2, __split_buffer_size_layout_c3e0,
    __split_buffer_size_layout_ccc5,
};
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::src::handles::handles::DirectHandleUnchecked;
use crate::src::objects::fixed_array::FixedArray;
use crate::test_::cctest::cctest::RegisterThreadedTest;
use crate::test_::cctest::copies::lib::__memory::uninitialized_algorithms::{
    __uninitialized_allocator_relocate_318b, __uninitialized_allocator_relocate_c296,
    __uninitialized_allocator_relocate_c3f0,
};
use crate::test_::cctest::test_api_stack_traces::{DynamicScriptCompiledEvent, PersistentScriptData};
use crate::test_::cctest::test_disasm_regex_helper::RegexParser_SymbolVectorElem;
use crate::test_::cctest::test_lockers::JoinableThread;

impl __split_buffer_size_layout_71aa {
    /// Relocates the objects in the range `[__first, __first + __n)` to the front of the buffer, then
    /// swaps `__first`, `__n`, and `__capacity` with `__begin_`, `__size_`, and `__capacity_`,
    /// respectively.
    ///
    /// Precondition: `__front_spare() == __n`.
    /// Exceptions: This function has a strong exception guarantee.
    #[inline]
    pub unsafe fn __relocate_DynamicScriptCompiledEvent_ptr_ref(
        this: *mut Self,
        __first: *mut *mut DynamicScriptCompiledEvent,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_c296(
            &raw mut (*this).__front_cap_ as *mut allocator<DynamicScriptCompiledEvent>,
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

impl __split_buffer_size_layout_ccc5 {
    #[inline]
    pub unsafe fn __relocate_PersistentScriptData_ptr_ref(
        this: *mut Self,
        __first: *mut *mut PersistentScriptData,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_c3f0(
            &raw mut (*this).__front_cap_ as *mut allocator<PersistentScriptData>,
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

impl __split_buffer_size_layout_9ff2 {
    #[inline]
    pub unsafe fn __relocate_SymbolVectorElem_ptr_ref(
        this: *mut Self,
        __first: *mut *mut RegexParser_SymbolVectorElem,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_318b(
            &raw mut (*this).__front_cap_ as *mut allocator<RegexParser_SymbolVectorElem>,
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
impl rt::Destroy for __Cr___split_buffer_03b59<DynamicScriptCompiledEvent> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DynamicScriptCompiledEvent>) {
        __Cr___split_buffer_03b59::<DynamicScriptCompiledEvent>::__Cr_dtor_2ce2c(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<PersistentScriptData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<PersistentScriptData>) {
        __Cr___split_buffer_03b59::<PersistentScriptData>::__Cr_dtor_bbfdb(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*const RegisterThreadedTest> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*const RegisterThreadedTest>) {
        __Cr___split_buffer_03b59::<*const RegisterThreadedTest>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_MockTraceObject> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_MockTraceObject>) {
        __Cr___split_buffer_03b59::<unique_ptr_MockTraceObject>::__Cr_dtor_4e660(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_ApiTestFuzzer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_ApiTestFuzzer>) {
        __Cr___split_buffer_03b59::<unique_ptr_ApiTestFuzzer>::__Cr_dtor_cb2fb(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DirectHandleUnchecked<FixedArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DirectHandleUnchecked<FixedArray>>) {
        __Cr___split_buffer_03b59::<DirectHandleUnchecked<FixedArray>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<LocalUnchecked<Object>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<LocalUnchecked<Object>>) {
        __Cr___split_buffer_03b59::<LocalUnchecked<Object>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<RegexParser_SymbolVectorElem> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<RegexParser_SymbolVectorElem>) {
        __Cr___split_buffer_03b59::<RegexParser_SymbolVectorElem>::__Cr_dtor_73d36(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut JoinableThread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut JoinableThread>) {
        __Cr___split_buffer_03b59::<*mut JoinableThread>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Recorder_ContextId> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Recorder_ContextId>) {
        __Cr___split_buffer_03b59::<Recorder_ContextId>::__Cr_dtor_ac4b1(this)
    }
}

impl __Cr___split_buffer_03b59<DynamicScriptCompiledEvent> {
    #[inline]
    pub unsafe fn __Cr_clear_12825(this: *mut Self) {
        Self::__destruct_at_end_DynamicScriptCompiledEvent_ptr(
            this,
            __split_buffer_size_layout_71aa::begin(this as *mut __split_buffer_size_layout_71aa),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_DynamicScriptCompiledEvent_ptr(
        this: *mut Self,
        __new_last: *mut DynamicScriptCompiledEvent,
    ) {
        Self::__destruct_at_end_DynamicScriptCompiledEvent_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_DynamicScriptCompiledEvent_ptr_false_type(
        this: *mut Self,
        __new_last: *mut DynamicScriptCompiledEvent,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_71aa::end(this as *mut __split_buffer_size_layout_71aa);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<DynamicScriptCompiledEvent>>::destroy_DynamicScriptCompiledEvent_0(
                *__split_buffer_size_layout_71aa::__get_allocator(this as *mut __split_buffer_size_layout_71aa),
                end,
            );
        }
        __split_buffer_size_layout_71aa::__set_sentinel(this as *mut __split_buffer_size_layout_71aa, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2ce2c(this: *mut Self) {
        Self::__Cr_clear_12825(this);
        if !__split_buffer_size_layout_71aa::__front_cap(this as *mut __split_buffer_size_layout_71aa).is_null() {
            allocator_traits::<allocator<DynamicScriptCompiledEvent>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_71aa::__get_allocator(this as *mut __split_buffer_size_layout_71aa),
                __split_buffer_size_layout_71aa::__front_cap(this as *mut __split_buffer_size_layout_71aa),
                __split_buffer_size_layout_71aa::capacity(this as *const __split_buffer_size_layout_71aa),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<PersistentScriptData> {
    #[inline]
    pub unsafe fn __Cr_clear_bbed1(this: *mut Self) {
        Self::__destruct_at_end_PersistentScriptData_ptr(
            this,
            __split_buffer_size_layout_ccc5::begin(this as *mut __split_buffer_size_layout_ccc5),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_PersistentScriptData_ptr(this: *mut Self, __new_last: *mut PersistentScriptData) {
        Self::__destruct_at_end_PersistentScriptData_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_PersistentScriptData_ptr_false_type(
        this: *mut Self,
        __new_last: *mut PersistentScriptData,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_ccc5::end(this as *mut __split_buffer_size_layout_ccc5);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<PersistentScriptData>>::destroy_PersistentScriptData_0(
                *__split_buffer_size_layout_ccc5::__get_allocator(this as *mut __split_buffer_size_layout_ccc5),
                end,
            );
        }
        __split_buffer_size_layout_ccc5::__set_sentinel(this as *mut __split_buffer_size_layout_ccc5, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_bbfdb(this: *mut Self) {
        Self::__Cr_clear_bbed1(this);
        if !__split_buffer_size_layout_ccc5::__front_cap(this as *mut __split_buffer_size_layout_ccc5).is_null() {
            allocator_traits::<allocator<PersistentScriptData>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_ccc5::__get_allocator(this as *mut __split_buffer_size_layout_ccc5),
                __split_buffer_size_layout_ccc5::__front_cap(this as *mut __split_buffer_size_layout_ccc5),
                __split_buffer_size_layout_ccc5::capacity(this as *const __split_buffer_size_layout_ccc5),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_MockTraceObject> {
    #[inline]
    pub unsafe fn __Cr_clear_d12df(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_MockTraceObject_ptr(
            this,
            __split_buffer_size_layout_04b5::begin(this as *mut __split_buffer_size_layout_04b5),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_MockTraceObject_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_MockTraceObject,
    ) {
        Self::__destruct_at_end_unique_ptr_MockTraceObject_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_MockTraceObject_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_MockTraceObject,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_04b5::end(this as *mut __split_buffer_size_layout_04b5);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_MockTraceObject>>::destroy_unique_ptr_MockTraceObject_0(
                *__split_buffer_size_layout_04b5::__get_allocator(this as *mut __split_buffer_size_layout_04b5),
                end,
            );
        }
        __split_buffer_size_layout_04b5::__set_sentinel(this as *mut __split_buffer_size_layout_04b5, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4e660(this: *mut Self) {
        Self::__Cr_clear_d12df(this);
        if !__split_buffer_size_layout_04b5::__front_cap(this as *mut __split_buffer_size_layout_04b5).is_null() {
            allocator_traits::<allocator<unique_ptr_MockTraceObject>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_04b5::__get_allocator(this as *mut __split_buffer_size_layout_04b5),
                __split_buffer_size_layout_04b5::__front_cap(this as *mut __split_buffer_size_layout_04b5),
                __split_buffer_size_layout_04b5::capacity(this as *const __split_buffer_size_layout_04b5),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_ApiTestFuzzer> {
    #[inline]
    pub unsafe fn __Cr_clear_470a7(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_ApiTestFuzzer_ptr(
            this,
            __split_buffer_size_layout_c3e0::begin(this as *mut __split_buffer_size_layout_c3e0),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_ApiTestFuzzer_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_ApiTestFuzzer,
    ) {
        Self::__destruct_at_end_unique_ptr_ApiTestFuzzer_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_ApiTestFuzzer_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_ApiTestFuzzer,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_c3e0::end(this as *mut __split_buffer_size_layout_c3e0);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_ApiTestFuzzer>>::destroy_unique_ptr_ApiTestFuzzer_0(
                *__split_buffer_size_layout_c3e0::__get_allocator(this as *mut __split_buffer_size_layout_c3e0),
                end,
            );
        }
        __split_buffer_size_layout_c3e0::__set_sentinel(this as *mut __split_buffer_size_layout_c3e0, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_cb2fb(this: *mut Self) {
        Self::__Cr_clear_470a7(this);
        if !__split_buffer_size_layout_c3e0::__front_cap(this as *mut __split_buffer_size_layout_c3e0).is_null() {
            allocator_traits::<allocator<unique_ptr_ApiTestFuzzer>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_c3e0::__get_allocator(this as *mut __split_buffer_size_layout_c3e0),
                __split_buffer_size_layout_c3e0::__front_cap(this as *mut __split_buffer_size_layout_c3e0),
                __split_buffer_size_layout_c3e0::capacity(this as *const __split_buffer_size_layout_c3e0),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<RegexParser_SymbolVectorElem> {
    #[inline]
    pub unsafe fn __Cr_clear_5d644(this: *mut Self) {
        Self::__destruct_at_end_SymbolVectorElem_ptr(
            this,
            __split_buffer_size_layout_9ff2::begin(this as *mut __split_buffer_size_layout_9ff2),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_SymbolVectorElem_ptr(
        this: *mut Self,
        __new_last: *mut RegexParser_SymbolVectorElem,
    ) {
        Self::__destruct_at_end_SymbolVectorElem_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_SymbolVectorElem_ptr_false_type(
        this: *mut Self,
        __new_last: *mut RegexParser_SymbolVectorElem,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_9ff2::end(this as *mut __split_buffer_size_layout_9ff2);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<RegexParser_SymbolVectorElem>>::destroy_SymbolVectorElem_0(
                *__split_buffer_size_layout_9ff2::__get_allocator(this as *mut __split_buffer_size_layout_9ff2),
                end,
            );
        }
        __split_buffer_size_layout_9ff2::__set_sentinel(this as *mut __split_buffer_size_layout_9ff2, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_73d36(this: *mut Self) {
        Self::__Cr_clear_5d644(this);
        if !__split_buffer_size_layout_9ff2::__front_cap(this as *mut __split_buffer_size_layout_9ff2).is_null() {
            allocator_traits::<allocator<RegexParser_SymbolVectorElem>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_9ff2::__get_allocator(this as *mut __split_buffer_size_layout_9ff2),
                __split_buffer_size_layout_9ff2::__front_cap(this as *mut __split_buffer_size_layout_9ff2),
                __split_buffer_size_layout_9ff2::capacity(this as *const __split_buffer_size_layout_9ff2),
            );
        }
    }
}

impl rt::Destroy for __split_buffer_Node_ptr_9a6d__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Node_ptr_9a6d__ConstructTransaction) {
        __split_buffer_Node_ptr_9a6d__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}
