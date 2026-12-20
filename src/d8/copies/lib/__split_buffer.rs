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

use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_wasm::WasmModuleObject;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::unique_ptr_SerializationData;
use crate::lib::__split_buffer::{
    __Cr___split_buffer_03b59, __Cr___split_buffer_1b0b7, __split_buffer_AsyncContext_ptr_ba26__ConstructTransaction,
    __split_buffer_size_layout_03ac, __split_buffer_size_layout_5f7f, __split_buffer_size_layout_7a5a,
    __split_buffer_size_layout_89b6, __split_buffer_size_layout_a3cf, __split_buffer_size_layout_d764,
};
use crate::lib::__tree::__tree_iterator_c53f;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::pair::pair_Global_String__Global_Module;
use crate::lib::map::__map_iterator;
use crate::lib::tuple::tuple_Global_Promise_67ea;
use crate::src::d8::async_hooks_wrapper::{AsyncContext, AsyncHooksWrap};
use crate::src::d8::copies::lib::__memory::uninitialized_algorithms::{
    __uninitialized_allocator_relocate_3945, __uninitialized_allocator_relocate_5264,
    __uninitialized_allocator_relocate_7cd9, __uninitialized_allocator_relocate_allocator_Realm_Realm_ptr,
    __uninitialized_allocator_relocate_d7f3,
};
use crate::src::d8::d8::{BundlePart, Realm, TryExecuteBundle_ExecutionItem};

impl __split_buffer_size_layout_5f7f {
    /// Relocates the objects in the range `[__first, __first + __n)` to the front of the buffer, then
    /// swaps `__first`, `__n`, and `__capacity` with `__begin_`, `__size_`, and `__capacity_`,
    /// respectively.
    ///
    /// Precondition: `__front_spare() == __n`.
    /// Exceptions: This function has a strong exception guarantee.
    #[inline]
    pub unsafe fn __relocate_ExecutionItem_ptr_ref(
        this: *mut Self,
        __first: *mut *mut TryExecuteBundle_ExecutionItem,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_5264(
            &raw mut (*this).__front_cap_ as *mut allocator<TryExecuteBundle_ExecutionItem>,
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

impl __split_buffer_size_layout_89b6 {
    #[inline]
    pub unsafe fn __relocate_pair_Global_String__Global_Module_ptr_ref(
        this: *mut Self,
        __first: *mut *mut pair_Global_String__Global_Module,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_7cd9(
            &raw mut (*this).__front_cap_ as *mut allocator<pair_Global_String__Global_Module>,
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

impl __split_buffer_size_layout_7a5a {
    #[inline]
    pub unsafe fn __relocate_tuple_Global_Promise_67ea_ptr_ref(
        this: *mut Self,
        __first: *mut *mut tuple_Global_Promise_67ea,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_3945(
            &raw mut (*this).__front_cap_ as *mut allocator<tuple_Global_Promise_67ea>,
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

impl __split_buffer_size_layout_a3cf {
    #[inline]
    pub unsafe fn __relocate_BundlePart_ptr_ref(
        this: *mut Self,
        __first: *mut *mut BundlePart,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_d7f3(
            &raw mut (*this).__front_cap_ as *mut allocator<BundlePart>,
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

impl __split_buffer_size_layout_d764 {
    #[inline]
    pub unsafe fn __relocate_Realm_ptr_ref(
        this: *mut Self,
        __first: *mut *mut Realm,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_Realm_Realm_ptr(
            &raw mut (*this).__front_cap_ as *mut allocator<Realm>,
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
impl rt::Destroy for __Cr___split_buffer_03b59<TryExecuteBundle_ExecutionItem> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<TryExecuteBundle_ExecutionItem>) {
        __Cr___split_buffer_03b59::<TryExecuteBundle_ExecutionItem>::__Cr_dtor_43a84(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__map_iterator<__tree_iterator_c53f>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__map_iterator<__tree_iterator_c53f>>) {
        __Cr___split_buffer_03b59::<__map_iterator<__tree_iterator_c53f>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<pair_Global_String__Global_Module> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<pair_Global_String__Global_Module>) {
        __Cr___split_buffer_03b59::<pair_Global_String__Global_Module>::__Cr_dtor_0f5b0(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<shared_ptr<AsyncHooksWrap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<shared_ptr<AsyncHooksWrap>>) {
        __Cr___split_buffer_03b59::<shared_ptr<AsyncHooksWrap>>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<tuple_Global_Promise_67ea> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<tuple_Global_Promise_67ea>) {
        __Cr___split_buffer_03b59::<tuple_Global_Promise_67ea>::__Cr_dtor_991e5(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_SerializationData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_SerializationData>) {
        __Cr___split_buffer_03b59::<unique_ptr_SerializationData>::__Cr_dtor_f68ea(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_1b0b7<*mut AsyncContext> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_1b0b7<*mut AsyncContext>) {
        __Cr___split_buffer_1b0b7::<*mut AsyncContext>::__Cr_dtor_2dbef(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<BundlePart> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<BundlePart>) {
        __Cr___split_buffer_03b59::<BundlePart>::__Cr_dtor_56afe(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Global<SharedArrayBuffer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Global<SharedArrayBuffer>>) {
        __Cr___split_buffer_03b59::<Global<SharedArrayBuffer>>::__Cr_dtor_79863(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Global<WasmModuleObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Global<WasmModuleObject>>) {
        __Cr___split_buffer_03b59::<Global<WasmModuleObject>>::__Cr_dtor_79863(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Realm> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Realm>) {
        __Cr___split_buffer_03b59::<Realm>::__Cr_dtor_c8da8(this)
    }
}

impl __Cr___split_buffer_03b59<TryExecuteBundle_ExecutionItem> {
    #[inline]
    pub unsafe fn __Cr_clear_f69a7(this: *mut Self) {
        Self::__destruct_at_end_ExecutionItem_ptr(
            this,
            __split_buffer_size_layout_5f7f::begin(this as *mut __split_buffer_size_layout_5f7f),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_ExecutionItem_ptr(
        this: *mut Self,
        __new_last: *mut TryExecuteBundle_ExecutionItem,
    ) {
        Self::__destruct_at_end_ExecutionItem_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_ExecutionItem_ptr_false_type(
        this: *mut Self,
        __new_last: *mut TryExecuteBundle_ExecutionItem,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_5f7f::end(this as *mut __split_buffer_size_layout_5f7f);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<TryExecuteBundle_ExecutionItem>>::destroy_ExecutionItem_0(
                *__split_buffer_size_layout_5f7f::__get_allocator(this as *mut __split_buffer_size_layout_5f7f),
                end,
            );
        }
        __split_buffer_size_layout_5f7f::__set_sentinel(this as *mut __split_buffer_size_layout_5f7f, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_43a84(this: *mut Self) {
        Self::__Cr_clear_f69a7(this);
        if !__split_buffer_size_layout_5f7f::__front_cap(this as *mut __split_buffer_size_layout_5f7f).is_null() {
            allocator_traits::<allocator<TryExecuteBundle_ExecutionItem>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_5f7f::__get_allocator(this as *mut __split_buffer_size_layout_5f7f),
                __split_buffer_size_layout_5f7f::__front_cap(this as *mut __split_buffer_size_layout_5f7f),
                __split_buffer_size_layout_5f7f::capacity(this as *const __split_buffer_size_layout_5f7f),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<pair_Global_String__Global_Module> {
    #[inline]
    pub unsafe fn __Cr_clear_83731(this: *mut Self) {
        Self::__destruct_at_end_pair_Global_String__Global_Module_ptr(
            this,
            __split_buffer_size_layout_89b6::begin(this as *mut __split_buffer_size_layout_89b6),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_pair_Global_String__Global_Module_ptr(
        this: *mut Self,
        __new_last: *mut pair_Global_String__Global_Module,
    ) {
        Self::__destruct_at_end_pair_Global_String__Global_Module_ptr_false_typ(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_pair_Global_String__Global_Module_ptr_false_typ(
        this: *mut Self,
        __new_last: *mut pair_Global_String__Global_Module,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_89b6::end(this as *mut __split_buffer_size_layout_89b6);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<pair_Global_String__Global_Module>>::destroy_f15a(
                *__split_buffer_size_layout_89b6::__get_allocator(this as *mut __split_buffer_size_layout_89b6),
                end,
            );
        }
        __split_buffer_size_layout_89b6::__set_sentinel(this as *mut __split_buffer_size_layout_89b6, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_0f5b0(this: *mut Self) {
        Self::__Cr_clear_83731(this);
        if !__split_buffer_size_layout_89b6::__front_cap(this as *mut __split_buffer_size_layout_89b6).is_null() {
            allocator_traits::<allocator<pair_Global_String__Global_Module>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_89b6::__get_allocator(this as *mut __split_buffer_size_layout_89b6),
                __split_buffer_size_layout_89b6::__front_cap(this as *mut __split_buffer_size_layout_89b6),
                __split_buffer_size_layout_89b6::capacity(this as *const __split_buffer_size_layout_89b6),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<tuple_Global_Promise_67ea> {
    #[inline]
    pub unsafe fn __Cr_clear_e9a09(this: *mut Self) {
        Self::__destruct_at_end_tuple_Global_Promise_67ea_ptr(
            this,
            __split_buffer_size_layout_7a5a::begin(this as *mut __split_buffer_size_layout_7a5a),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_Global_Promise_67ea_ptr(
        this: *mut Self,
        __new_last: *mut tuple_Global_Promise_67ea,
    ) {
        Self::__destruct_at_end_tuple_Global_Promise_67ea_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_Global_Promise_67ea_ptr_false_type(
        this: *mut Self,
        __new_last: *mut tuple_Global_Promise_67ea,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_7a5a::end(this as *mut __split_buffer_size_layout_7a5a);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<tuple_Global_Promise_67ea>>::destroy_02e5(
                *__split_buffer_size_layout_7a5a::__get_allocator(this as *mut __split_buffer_size_layout_7a5a),
                end,
            );
        }
        __split_buffer_size_layout_7a5a::__set_sentinel(this as *mut __split_buffer_size_layout_7a5a, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_991e5(this: *mut Self) {
        Self::__Cr_clear_e9a09(this);
        if !__split_buffer_size_layout_7a5a::__front_cap(this as *mut __split_buffer_size_layout_7a5a).is_null() {
            allocator_traits::<allocator<tuple_Global_Promise_67ea>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_7a5a::__get_allocator(this as *mut __split_buffer_size_layout_7a5a),
                __split_buffer_size_layout_7a5a::__front_cap(this as *mut __split_buffer_size_layout_7a5a),
                __split_buffer_size_layout_7a5a::capacity(this as *const __split_buffer_size_layout_7a5a),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_SerializationData> {
    #[inline]
    pub unsafe fn __Cr_clear_46531(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_SerializationData_ptr(
            this,
            __split_buffer_size_layout_03ac::begin(this as *mut __split_buffer_size_layout_03ac),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_SerializationData_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_SerializationData,
    ) {
        Self::__destruct_at_end_unique_ptr_SerializationData_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_SerializationData_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_SerializationData,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_03ac::end(this as *mut __split_buffer_size_layout_03ac);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_SerializationData>>::destroy_unique_ptr_SerializationData_0(
                *__split_buffer_size_layout_03ac::__get_allocator(this as *mut __split_buffer_size_layout_03ac),
                end,
            );
        }
        __split_buffer_size_layout_03ac::__set_sentinel(this as *mut __split_buffer_size_layout_03ac, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f68ea(this: *mut Self) {
        Self::__Cr_clear_46531(this);
        if !__split_buffer_size_layout_03ac::__front_cap(this as *mut __split_buffer_size_layout_03ac).is_null() {
            allocator_traits::<allocator<unique_ptr_SerializationData>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_03ac::__get_allocator(this as *mut __split_buffer_size_layout_03ac),
                __split_buffer_size_layout_03ac::__front_cap(this as *mut __split_buffer_size_layout_03ac),
                __split_buffer_size_layout_03ac::capacity(this as *const __split_buffer_size_layout_03ac),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<BundlePart> {
    #[inline]
    pub unsafe fn __Cr_clear_7f435(this: *mut Self) {
        Self::__destruct_at_end_BundlePart_ptr(
            this,
            __split_buffer_size_layout_a3cf::begin(this as *mut __split_buffer_size_layout_a3cf),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_BundlePart_ptr(this: *mut Self, __new_last: *mut BundlePart) {
        Self::__destruct_at_end_BundlePart_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_BundlePart_ptr_false_type(
        this: *mut Self,
        __new_last: *mut BundlePart,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_a3cf::end(this as *mut __split_buffer_size_layout_a3cf);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<BundlePart>>::destroy_BundlePart_0(
                *__split_buffer_size_layout_a3cf::__get_allocator(this as *mut __split_buffer_size_layout_a3cf),
                end,
            );
        }
        __split_buffer_size_layout_a3cf::__set_sentinel(this as *mut __split_buffer_size_layout_a3cf, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_56afe(this: *mut Self) {
        Self::__Cr_clear_7f435(this);
        if !__split_buffer_size_layout_a3cf::__front_cap(this as *mut __split_buffer_size_layout_a3cf).is_null() {
            allocator_traits::<allocator<BundlePart>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_a3cf::__get_allocator(this as *mut __split_buffer_size_layout_a3cf),
                __split_buffer_size_layout_a3cf::__front_cap(this as *mut __split_buffer_size_layout_a3cf),
                __split_buffer_size_layout_a3cf::capacity(this as *const __split_buffer_size_layout_a3cf),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<Realm> {
    #[inline]
    pub unsafe fn __Cr_clear_780b3(this: *mut Self) {
        Self::__destruct_at_end_Realm_ptr(
            this,
            __split_buffer_size_layout_d764::begin(this as *mut __split_buffer_size_layout_d764),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Realm_ptr(this: *mut Self, __new_last: *mut Realm) {
        Self::__destruct_at_end_Realm_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Realm_ptr_false_type(
        this: *mut Self,
        __new_last: *mut Realm,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_d764::end(this as *mut __split_buffer_size_layout_d764);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<Realm>>::destroy_Realm_0(
                *__split_buffer_size_layout_d764::__get_allocator(this as *mut __split_buffer_size_layout_d764),
                end,
            );
        }
        __split_buffer_size_layout_d764::__set_sentinel(this as *mut __split_buffer_size_layout_d764, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c8da8(this: *mut Self) {
        Self::__Cr_clear_780b3(this);
        if !__split_buffer_size_layout_d764::__front_cap(this as *mut __split_buffer_size_layout_d764).is_null() {
            allocator_traits::<allocator<Realm>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_d764::__get_allocator(this as *mut __split_buffer_size_layout_d764),
                __split_buffer_size_layout_d764::__front_cap(this as *mut __split_buffer_size_layout_d764),
                __split_buffer_size_layout_d764::capacity(this as *const __split_buffer_size_layout_d764),
            );
        }
    }
}

impl rt::Destroy for __split_buffer_AsyncContext_ptr_ba26__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_AsyncContext_ptr_ba26__ConstructTransaction) {
        __split_buffer_AsyncContext_ptr_ba26__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}
