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
use crate::include::v8_primitive::String;
use crate::include::v8_script::Module;
use crate::include::v8_wasm::WasmModuleObject;
use crate::lib::map::MapIteratorModule;
use crate::lib::memory::{AllocatorStringGlobal, allocator, default_delete, shared_ptr, unique_ptr};
use crate::lib::split_buffer::{
    SplitBufferAllocator, SplitBufferConstructTransactionAsyncContext, SplitBufferSizeLayoutStringPairGlobal,
    SplitBufferStringGlobal, __split_buffer, __split_buffer_pointer_layout, __split_buffer_size_layout,
};
use crate::lib::tuple::TuplePromise;
use crate::lib::utility::pair;
use crate::src::d8::async_hooks_wrapper::{AsyncContext, AsyncHooksWrap};
use crate::src::d8::copies::lib::memory::{
    __uninitialized_allocator_relocate_promise, __uninitialized_allocator_relocate_string,
};
use crate::src::d8::d8::{BundlePart, ExecutionItem, Realm, SerializationData};

impl SplitBufferSizeLayoutStringPairGlobal {
    /// Relocates the objects in the range `[__first, __first + __n)` to the front of the buffer, then
    /// swaps `__first`, `__n`, and `__capacity` with `__begin_`, `__size_`, and `__capacity_`,
    /// respectively.
    ///
    /// Precondition: `__front_spare() == __n`.
    /// Exceptions: This function has a strong exception guarantee.
    #[inline]
    pub unsafe fn __relocate_string(
        this: *mut Self,
        __first: *mut *mut pair<Global<String>, Global<Module>>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_string(
            &raw mut (*this).__front_cap as *mut AllocatorStringGlobal,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }
}

impl __split_buffer_size_layout<__split_buffer<TuplePromise>, TuplePromise> {
    #[inline]
    pub unsafe fn __relocate_promise(
        this: *mut Self,
        __first: *mut *mut TuplePromise,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_promise(
            &raw mut (*this).__front_cap as *mut allocator<TuplePromise>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }
}

impl rt::Destroy for SplitBufferConstructTransactionAsyncContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionAsyncContext) {
        SplitBufferConstructTransactionAsyncContext::destroy::<__split_buffer_pointer_layout<*mut AsyncContext>>(this)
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
impl rt::Destroy for __split_buffer<ExecutionItem> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ExecutionItem>) {
        __split_buffer::<ExecutionItem>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<MapIteratorModule> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<MapIteratorModule>) {
        __split_buffer::<MapIteratorModule>::destroy(this)
    }
}

impl rt::Destroy for SplitBufferStringGlobal {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferStringGlobal) { SplitBufferStringGlobal::destroy_5(this) }
}

impl rt::Destroy for __split_buffer<shared_ptr<AsyncHooksWrap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<shared_ptr<AsyncHooksWrap>>) {
        __split_buffer::<shared_ptr<AsyncHooksWrap>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<TuplePromise> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TuplePromise>) { __split_buffer::<TuplePromise>::destroy_5(this) }
}

impl rt::Destroy for __split_buffer<unique_ptr<SerializationData, default_delete<SerializationData>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<SerializationData, default_delete<SerializationData>>>) {
        __split_buffer::<unique_ptr<SerializationData, default_delete<SerializationData>>>::destroy_5(this)
    }
}

impl rt::Destroy for SplitBufferAllocator<*mut AsyncContext> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<*mut AsyncContext>) {
        SplitBufferAllocator::<*mut AsyncContext>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<BundlePart> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BundlePart>) { __split_buffer::<BundlePart>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<Global<SharedArrayBuffer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Global<SharedArrayBuffer>>) {
        __split_buffer::<Global<SharedArrayBuffer>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<Global<WasmModuleObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Global<WasmModuleObject>>) {
        __split_buffer::<Global<WasmModuleObject>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<Realm> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Realm>) { __split_buffer::<Realm>::destroy_2::<()>(this) }
}
