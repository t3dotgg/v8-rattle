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
use crate::include::v8_metrics::RecorderContextId;
use crate::include::v8_object::Object;
use crate::include::v8_profiler::AllocationProfileNode;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::split_buffer::{
    SplitBufferConstructTransactionAllocationProfileNodeSplitBufferSizeLayout, __split_buffer,
    __split_buffer_size_layout,
};
use crate::src::handles::handles::DirectHandleUnchecked;
use crate::src::objects::fixed_array::FixedArray;
use crate::test_::cctest::cctest::{ApiTestFuzzer, RegisterThreadedTest};
use crate::test_::cctest::test_api_stack_traces::{DynamicScriptCompiledEvent, PersistentScriptData};
use crate::test_::cctest::test_disasm_regex_helper::SymbolVectorElem;
use crate::test_::cctest::test_lockers::JoinableThread;
use crate::test_::cctest::test_trace_event::MockTraceObject;

impl rt::Destroy for SplitBufferConstructTransactionAllocationProfileNodeSplitBufferSizeLayout {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionAllocationProfileNodeSplitBufferSizeLayout) {
        SplitBufferConstructTransactionAllocationProfileNodeSplitBufferSizeLayout::destroy::<
            __split_buffer_size_layout<__split_buffer<*mut AllocationProfileNode>, *mut AllocationProfileNode>,
        >(this)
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
impl rt::Destroy for __split_buffer<DynamicScriptCompiledEvent> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DynamicScriptCompiledEvent>) {
        __split_buffer::<DynamicScriptCompiledEvent>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<PersistentScriptData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PersistentScriptData>) {
        __split_buffer::<PersistentScriptData>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<*const RegisterThreadedTest> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*const RegisterThreadedTest>) {
        __split_buffer::<*const RegisterThreadedTest>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<MockTraceObject, default_delete<MockTraceObject>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<MockTraceObject, default_delete<MockTraceObject>>>) {
        __split_buffer::<unique_ptr<MockTraceObject, default_delete<MockTraceObject>>>::destroy_5(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<ApiTestFuzzer, default_delete<ApiTestFuzzer>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<ApiTestFuzzer, default_delete<ApiTestFuzzer>>>) {
        __split_buffer::<unique_ptr<ApiTestFuzzer, default_delete<ApiTestFuzzer>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<FixedArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<FixedArray>>) {
        __split_buffer::<DirectHandleUnchecked<FixedArray>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<LocalUnchecked<Object>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<LocalUnchecked<Object>>) {
        __split_buffer::<LocalUnchecked<Object>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<SymbolVectorElem> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SymbolVectorElem>) {
        __split_buffer::<SymbolVectorElem>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<*mut JoinableThread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut JoinableThread>) {
        __split_buffer::<*mut JoinableThread>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<RecorderContextId> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<RecorderContextId>) {
        __split_buffer::<RecorderContextId>::destroy(this)
    }
}
