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
use crate::lib::filesystem::path;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::split_buffer::{
    SplitBufferConstructTransactionTestSuite, SplitBufferWasmValue, __split_buffer, __split_buffer_size_layout,
};
use crate::lib::utility::pair;
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::inspector::isolate_data::SetupGlobalTask;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::ExpectationBase;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Environment, TestEventListener, TestInfo, TestProperty, TestSuite,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::EditType;
use crate::third_party::googletest::src::googletest::src::gtest_internal::TraceInfo;
use crate::tools::wasm::module_inspector::InstructionStatisticsEntry;

impl rt::Destroy for SplitBufferConstructTransactionTestSuite {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionTestSuite) {
        SplitBufferConstructTransactionTestSuite::destroy::<
            __split_buffer_size_layout<__split_buffer<*mut TestSuite>, *mut TestSuite>,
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
impl rt::Destroy for __split_buffer<*const ExpectationBase> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*const ExpectationBase>) {
        __split_buffer::<*const ExpectationBase>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<path> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<path>) { __split_buffer::<path>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<pair<WasmValue, WasmValue>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<WasmValue, WasmValue>>) {
        __split_buffer::<pair<WasmValue, WasmValue>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<SetupGlobalTask, default_delete<SetupGlobalTask>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<SetupGlobalTask, default_delete<SetupGlobalTask>>>) {
        __split_buffer::<unique_ptr<SetupGlobalTask, default_delete<SetupGlobalTask>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferWasmValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferWasmValue) { SplitBufferWasmValue::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut Environment> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Environment>) { __split_buffer::<*mut Environment>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut TestEventListener> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut TestEventListener>) {
        __split_buffer::<*mut TestEventListener>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut TestInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut TestInfo>) { __split_buffer::<*mut TestInfo>::destroy(this) }
}

impl rt::Destroy for __split_buffer<TestPartResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TestPartResult>) {
        __split_buffer::<TestPartResult>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<TestProperty> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TestProperty>) { __split_buffer::<TestProperty>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<*mut TestSuite> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut TestSuite>) { __split_buffer::<*mut TestSuite>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut ExpectationBase> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut ExpectationBase>) {
        __split_buffer::<*mut ExpectationBase>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<TraceInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TraceInfo>) { __split_buffer::<TraceInfo>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<EditType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<EditType>) { __split_buffer::<EditType>::destroy(this) }
}

impl rt::Destroy for __split_buffer<Global<Context>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Global<Context>>) {
        __split_buffer::<Global<Context>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<InstructionStatisticsEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<InstructionStatisticsEntry>) {
        __split_buffer::<InstructionStatisticsEntry>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<V8URLBreakpoint> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<V8URLBreakpoint>) { __split_buffer::<V8URLBreakpoint>::destroy(this) }
}
