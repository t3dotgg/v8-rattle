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
use crate::lib::memory::{allocator, allocator_traits};
use crate::lib::split_buffer::__split_buffer;
use crate::lib::stdexcept::__throw_out_of_range_2;
use crate::lib::tuple::TuplePromise;
use crate::lib::vector::{
    VectorConstructTransactionBackingStore, VectorConstructTransactionStringPairCounter, VectorStringPairCounter,
    vector,
};
use crate::src::copies::lib::vector::VectorBool;
use crate::src::d8::d8::{BundlePart, ExecutionItem};
use rt::{Place as _, Ptr, Text as _};

impl rt::Destroy for VectorConstructTransactionStringPairCounter {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringPairCounter) {
        VectorConstructTransactionStringPairCounter::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionBackingStore {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBackingStore) {
        VectorConstructTransactionBackingStore::destroy(&*this)
    }
}

impl rt::Destroy for vector<ExecutionItem, allocator<ExecutionItem>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ExecutionItem, allocator<ExecutionItem>>) {
        vector::<ExecutionItem, allocator<ExecutionItem>>::destroy_2(&*this)
    }
}

impl rt::Destroy for VectorStringPairCounter {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringPairCounter) { VectorStringPairCounter::destroy_2(&*this) }
}

impl rt::Destroy for vector<BundlePart, allocator<BundlePart>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<BundlePart, allocator<BundlePart>>) {
        vector::<BundlePart, allocator<BundlePart>>::destroy_2(&*this)
    }
}

impl vector<TuplePromise, allocator<TuplePromise>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_value(
        &self,
        __args: Ptr<Global<Promise>>,
        __args_2: Ptr<Global<Message>>,
        __args_3: Ptr<Global<Value>>,
    ) -> Ptr<TuplePromise> {
        rt::scoped!(
            __split_buffer<TuplePromise>,
            v = __split_buffer::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::construct_with_3_args_allocator_ref(
            *self.__layout.__alloc_mut(),
            end,
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate_split_buffer_ref(v.p());
        end
    }

    #[inline]
    pub unsafe fn emplace_back_value(
        &self,
        __args: Ptr<Global<Promise>>,
        __args_2: Ptr<Global<Message>>,
        __args_3: Ptr<Global<Value>>,
    ) -> Ptr<TuplePromise> {
        if self.size() != self.capacity() {
            allocator_traits::construct_with_3_args_allocator_ref(
                *self.__layout.__alloc_mut(),
                self.__layout.__end_ptr_mut(),
                __args,
                __args_2,
                __args_3,
            );
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_value(__args, __args_2, __args_3);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }
}

impl VectorBool {
    #[inline]
    pub unsafe fn __throw_out_of_range() -> ! { __throw_out_of_range_2(c"vector".p()) }

    #[inline]
    pub unsafe fn construct(&self, __n: usize) {
        self.m().__begin = Ptr::null();
        self.m().__size = 0;
        self.m().__cap = 0;
        if __n > 0 {
            self.__vallocate(__n);
            fill_n(self.__begin, Self::__external_cap_to_internal(__n), Ptr::to(&mut 0));
            self.m().__size = __n;
        }
    }

    #[inline]
    pub unsafe fn at(&self, __n: usize) -> __bit_reference<Self> {
        if __n >= self.size() {
            Self::__throw_out_of_range();
        }
        self.index_mut(__n)
    }
}
