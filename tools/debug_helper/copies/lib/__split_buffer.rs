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

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::unique_ptr::{unique_ptr_ObjectProperty, unique_ptr_StructProperty};
use crate::lib::__split_buffer::{
    __Cr___split_buffer_03b59, __split_buffer_size_layout_1534, __split_buffer_size_layout_95c8,
    __split_buffer_size_layout_ecee,
};
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::tools::debug_helper::copies::lib::__memory::uninitialized_algorithms::__uninitialized_allocator_relocate_7d4e;
use crate::tools::debug_helper::debug_helper::{ObjectProperty, StructProperty};
use crate::tools::debug_helper::get_object_properties::TypedObject;

impl __split_buffer_size_layout_95c8 {
    /// Relocates the objects in the range `[__first, __first + __n)` to the front of the buffer, then
    /// swaps `__first`, `__n`, and `__capacity` with `__begin_`, `__size_`, and `__capacity_`,
    /// respectively.
    ///
    /// Precondition: `__front_spare() == __n`.
    /// Exceptions: This function has a strong exception guarantee.
    #[inline]
    pub unsafe fn __relocate_TypedObject_ptr_ref(
        this: *mut Self,
        __first: *mut *mut TypedObject,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_7d4e(
            &raw mut (*this).__front_cap_ as *mut allocator<TypedObject>,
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
impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_ObjectProperty> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_ObjectProperty>) {
        __Cr___split_buffer_03b59::<unique_ptr_ObjectProperty>::__Cr_dtor_a1dfa(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_StructProperty> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_StructProperty>) {
        __Cr___split_buffer_03b59::<unique_ptr_StructProperty>::__Cr_dtor_bb3cd(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut ObjectProperty> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut ObjectProperty>) {
        __Cr___split_buffer_03b59::<*mut ObjectProperty>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut StructProperty> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut StructProperty>) {
        __Cr___split_buffer_03b59::<*mut StructProperty>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<TypedObject> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<TypedObject>) {
        __Cr___split_buffer_03b59::<TypedObject>::__Cr_dtor_9f4f4(this)
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_ObjectProperty> {
    #[inline]
    pub unsafe fn __Cr_clear_d3d8c(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_ObjectProperty_ptr(
            this,
            __split_buffer_size_layout_1534::begin(this as *mut __split_buffer_size_layout_1534),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_ObjectProperty_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_ObjectProperty,
    ) {
        Self::__destruct_at_end_unique_ptr_ObjectProperty_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_ObjectProperty_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_ObjectProperty,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_1534::end(this as *mut __split_buffer_size_layout_1534);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_ObjectProperty>>::destroy_unique_ptr_ObjectProperty_0(
                *__split_buffer_size_layout_1534::__get_allocator(this as *mut __split_buffer_size_layout_1534),
                end,
            );
        }
        __split_buffer_size_layout_1534::__set_sentinel(this as *mut __split_buffer_size_layout_1534, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a1dfa(this: *mut Self) {
        Self::__Cr_clear_d3d8c(this);
        if !__split_buffer_size_layout_1534::__front_cap(this as *mut __split_buffer_size_layout_1534).is_null() {
            allocator_traits::<allocator<unique_ptr_ObjectProperty>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_1534::__get_allocator(this as *mut __split_buffer_size_layout_1534),
                __split_buffer_size_layout_1534::__front_cap(this as *mut __split_buffer_size_layout_1534),
                __split_buffer_size_layout_1534::capacity(this as *const __split_buffer_size_layout_1534),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_StructProperty> {
    #[inline]
    pub unsafe fn __Cr_clear_f9cac(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_StructProperty_ptr(
            this,
            __split_buffer_size_layout_ecee::begin(this as *mut __split_buffer_size_layout_ecee),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_StructProperty_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_StructProperty,
    ) {
        Self::__destruct_at_end_unique_ptr_StructProperty_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_StructProperty_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_StructProperty,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_ecee::end(this as *mut __split_buffer_size_layout_ecee);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_StructProperty>>::destroy_unique_ptr_StructProperty_0(
                *__split_buffer_size_layout_ecee::__get_allocator(this as *mut __split_buffer_size_layout_ecee),
                end,
            );
        }
        __split_buffer_size_layout_ecee::__set_sentinel(this as *mut __split_buffer_size_layout_ecee, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_bb3cd(this: *mut Self) {
        Self::__Cr_clear_f9cac(this);
        if !__split_buffer_size_layout_ecee::__front_cap(this as *mut __split_buffer_size_layout_ecee).is_null() {
            allocator_traits::<allocator<unique_ptr_StructProperty>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_ecee::__get_allocator(this as *mut __split_buffer_size_layout_ecee),
                __split_buffer_size_layout_ecee::__front_cap(this as *mut __split_buffer_size_layout_ecee),
                __split_buffer_size_layout_ecee::capacity(this as *const __split_buffer_size_layout_ecee),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<TypedObject> {
    #[inline]
    pub unsafe fn __Cr_clear_1ab5a(this: *mut Self) {
        Self::__destruct_at_end_TypedObject_ptr(
            this,
            __split_buffer_size_layout_95c8::begin(this as *mut __split_buffer_size_layout_95c8),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_TypedObject_ptr(this: *mut Self, __new_last: *mut TypedObject) {
        Self::__destruct_at_end_TypedObject_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_TypedObject_ptr_false_type(
        this: *mut Self,
        __new_last: *mut TypedObject,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_95c8::end(this as *mut __split_buffer_size_layout_95c8);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<TypedObject>>::destroy_TypedObject_0(
                *__split_buffer_size_layout_95c8::__get_allocator(this as *mut __split_buffer_size_layout_95c8),
                end,
            );
        }
        __split_buffer_size_layout_95c8::__set_sentinel(this as *mut __split_buffer_size_layout_95c8, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_9f4f4(this: *mut Self) {
        Self::__Cr_clear_1ab5a(this);
        if !__split_buffer_size_layout_95c8::__front_cap(this as *mut __split_buffer_size_layout_95c8).is_null() {
            allocator_traits::<allocator<TypedObject>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_95c8::__get_allocator(this as *mut __split_buffer_size_layout_95c8),
                __split_buffer_size_layout_95c8::__front_cap(this as *mut __split_buffer_size_layout_95c8),
                __split_buffer_size_layout_95c8::capacity(this as *const __split_buffer_size_layout_95c8),
            );
        }
    }
}
