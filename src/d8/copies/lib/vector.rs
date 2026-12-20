//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector.h, third_party/libc++/src/include/__vector/vector_bool.h

use crate::include::v8_message::Message;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_promise::Promise;
use crate::include::v8_value::Value;
use crate::lib::algorithm::fill_n;
use crate::lib::bit_reference::__bit_reference;
use crate::lib::hash_table::HashIteratorString_13;
use crate::lib::memory::{AllocatorTraitsStringBasicString, allocator, allocator_traits};
use crate::lib::split_buffer::{SplitBufferSizeLayoutPromise, SplitBufferSizeLayoutStringAllocator, __split_buffer};
use crate::lib::stdexcept::__throw_out_of_range_2;
use crate::lib::string::basic_string;
use crate::lib::tuple::TupleMessage;
use crate::lib::unordered_map::__hash_map_iterator;
use crate::lib::vector::{
    VectorBundlePart, VectorConstructTransactionBackingStore, VectorConstructTransactionStringPairAllocatorCounter,
    VectorExecutionItem, VectorLayoutPromise, VectorLayoutStringAllocator, VectorLayoutStringPairAllocatorCounter,
    VectorPromise, VectorStringAllocator, VectorStringPairAllocatorCounter,
};
use crate::src::copies::lib::vector::VectorBoolAllocator;
use crate::src::d8::copies::lib::iterator::distance;

impl rt::Destroy for VectorConstructTransactionStringPairAllocatorCounter {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringPairAllocatorCounter) {
        VectorConstructTransactionStringPairAllocatorCounter::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionBackingStore {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBackingStore) {
        VectorConstructTransactionBackingStore::destroy(this)
    }
}

impl VectorStringPairAllocatorCounter {
    #[inline]
    pub unsafe fn construct_with_first_first_string___hash_value_type___hash_node_ptr___hash_iterator___hash_map_iterator(
        this: *mut Self,
        __first: __hash_map_iterator<HashIteratorString_13>,
        __last: __hash_map_iterator<HashIteratorString_13>,
    ) {
        (*this).__layout = VectorLayoutStringPairAllocatorCounter::new();
        let n = distance(__first, __last) as usize;
        Self::__init_with_size::<
            __hash_map_iterator<HashIteratorString_13>,
            __hash_map_iterator<HashIteratorString_13>,
            (),
        >(this, __first, __last, n);
    }
}

impl rt::Destroy for VectorExecutionItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorExecutionItem) { VectorExecutionItem::destroy_2(this) }
}

impl rt::Destroy for VectorStringPairAllocatorCounter {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringPairAllocatorCounter) { VectorStringPairAllocatorCounter::destroy_6(this) }
}

impl rt::Destroy for VectorBundlePart {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBundlePart) { VectorBundlePart::destroy_2(this) }
}

impl VectorStringAllocator {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_ref(
        this: *mut Self,
        __args: *mut basic_string<i8>,
    ) -> *mut basic_string<i8> {
        rt::object!(
            v = __split_buffer::<basic_string<i8>>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutStringAllocator::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutStringAllocator::end(v as *mut SplitBufferSizeLayoutStringAllocator);
        AllocatorTraitsStringBasicString::construct_string_basic_string_string(
            *VectorLayoutStringAllocator::__alloc(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutStringAllocator::__set_sentinel(v as *mut SplitBufferSizeLayoutStringAllocator, end);
        VectorLayoutStringAllocator::__relocate(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_string_ref(this: *mut Self, __args: *mut basic_string<i8>) -> *mut basic_string<i8> {
        if Self::size(this) != Self::capacity(this) {
            AllocatorTraitsStringBasicString::construct_string_basic_string_string(
                *VectorLayoutStringAllocator::__alloc(&raw mut (*this).__layout),
                VectorLayoutStringAllocator::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutStringAllocator::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_string_ref(this, __args);
        }
        VectorLayoutStringAllocator::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorPromise {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_promise(
        this: *mut Self,
        __args: *mut Global<Promise>,
        __args_2: *mut Global<Message>,
        __args_3: *mut Global<Value>,
    ) -> *mut TupleMessage {
        rt::object!(
            v = __split_buffer::<TupleMessage>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutPromise::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutPromise::end(v as *mut SplitBufferSizeLayoutPromise);
        allocator_traits::<allocator<TupleMessage>>::construct_ref_8::<
            allocator<TupleMessage>,
            TupleMessage,
            *mut Global<Promise>,
            *mut Global<Message>,
            *mut Global<Value>,
            Global<Promise>,
            Global<Message>,
            Global<Value>,
        >(*VectorLayoutPromise::__alloc(&raw mut (*this).__layout), end, __args, __args_2, __args_3);
        end = end.add(1);
        SplitBufferSizeLayoutPromise::__set_sentinel(v as *mut SplitBufferSizeLayoutPromise, end);
        VectorLayoutPromise::__relocate_split_buffer_ref(&raw mut (*this).__layout, v);
        end
    }
}

impl VectorBoolAllocator {
    #[inline]
    pub unsafe fn __throw_out_of_range() -> ! { __throw_out_of_range_2(c"vector".as_ptr()) }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __n: usize) {
        (*this).__begin = std::ptr::null_mut::<usize>();
        (*this).__size = 0;
        (*this).__cap = 0;
        if __n > 0 {
            Self::__vallocate(this, __n);
            fill_n::<*mut usize, usize, usize>((*this).__begin, Self::__external_cap_to_internal(__n), &0);
            (*this).__size = __n;
        }
    }

    #[inline]
    pub unsafe fn at(this: *mut Self, __n: usize) -> __bit_reference<Self> {
        if __n >= Self::size(this) {
            Self::__throw_out_of_range();
        }
        Self::index(this, __n)
    }
}
