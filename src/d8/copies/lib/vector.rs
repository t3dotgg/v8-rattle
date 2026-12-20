//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/layout.h, third_party/libc++/src/include/__vector/vector.h, third_party/libc++/src/include/__vector/vector_bool.h

use crate::imports::__libcpp_verbose_abort;
use crate::include::v8_context::Context;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_message::Message;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_primitive::String;
use crate::include::v8_promise::Promise;
use crate::include::v8_script::Module;
use crate::include::v8_value::Value;
use crate::lib::algorithm::{fill_n, move__2};
use crate::lib::bit_reference::__bit_reference;
use crate::lib::hash_table::{HashNodeCounter, __hash_iterator};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_ptr, sub_wrap_iter};
use crate::lib::memory::{AllocatorStringGlobal, allocator, allocator_traits};
use crate::lib::split_buffer::{
    SplitBufferSizeLayoutStringPairGlobal, SplitBufferStringGlobal, __split_buffer, __split_buffer_size_layout,
};
use crate::lib::stdexcept::__throw_out_of_range_2;
use crate::lib::string::string;
use crate::lib::tuple::TuplePromise;
use crate::lib::unordered_map::__hash_map_iterator;
use crate::lib::utility::pair;
use crate::lib::vector::{
    VectorConstructTransactionBackingStore, VectorConstructTransactionStringPairCounter, VectorLayoutStringPairCounter,
    VectorLayoutStringPairGlobal, VectorStringPairCounter, VectorStringPairGlobal, __vector_layout, vector,
};
use crate::src::copies::lib::vector::VectorBool;
use crate::src::d8::copies::lib::iterator::distance;
use crate::src::d8::d8::{BundlePart, ExecutionItem, Realm};

impl VectorLayoutStringPairGlobal {
    #[inline]
    pub unsafe fn __relocate_string(this: *mut Self, __buffer: *mut SplitBufferStringGlobal) {
        SplitBufferSizeLayoutStringPairGlobal::__relocate_string(
            __buffer as *mut SplitBufferSizeLayoutStringPairGlobal,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl __vector_layout<TuplePromise, allocator<TuplePromise>> {
    #[inline]
    pub unsafe fn __relocate_promise(this: *mut Self, __buffer: *mut __split_buffer<TuplePromise>) {
        __split_buffer_size_layout::<__split_buffer<TuplePromise>, TuplePromise>::__relocate_promise(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<TuplePromise>, TuplePromise>,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl rt::Destroy for VectorConstructTransactionStringPairCounter {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringPairCounter) {
        VectorConstructTransactionStringPairCounter::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionBackingStore {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBackingStore) {
        VectorConstructTransactionBackingStore::destroy(this)
    }
}

impl VectorStringPairCounter {
    #[inline]
    pub unsafe fn with_first_first_string_hash_value_type(
        __first: __hash_map_iterator<__hash_iterator<*mut HashNodeCounter>>,
        __last: __hash_map_iterator<__hash_iterator<*mut HashNodeCounter>>,
    ) -> Self {
        let mut this = Self { __layout: VectorLayoutStringPairCounter::new(), _of: std::marker::PhantomData };
        let n = distance(__first, __last) as usize;
        Self::__init_with_size::<
            __hash_map_iterator<__hash_iterator<*mut HashNodeCounter>>,
            __hash_map_iterator<__hash_iterator<*mut HashNodeCounter>>,
        >(&raw mut this, __first, __last, n);
        this
    }
}

impl vector<TuplePromise, allocator<TuplePromise>> {
    #[inline]
    pub unsafe fn __destruct_at_end_promise(this: *mut Self, __new_last: *mut TuplePromise) {
        Self::__base_destruct_at_end_tuple(this, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_promise(
        this: *mut Self,
        __args: *mut Global<Promise>,
        __args_2: *mut Global<Message>,
        __args_3: *mut Global<Value>,
    ) -> *mut TuplePromise {
        rt::scoped!(
            __split_buffer<TuplePromise>,
            v = __split_buffer::<TuplePromise>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<TuplePromise, allocator<TuplePromise>>::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::<__split_buffer<TuplePromise>, TuplePromise>::end(&raw mut v.base);
        allocator_traits::<allocator<TuplePromise>>::construct_ref_7::<
            allocator<TuplePromise>,
            TuplePromise,
            *mut Global<Promise>,
            *mut Global<Message>,
            *mut Global<Value>,
            Global<Promise>,
            Global<Message>,
            Global<Value>,
            (),
            0,
        >(
            *__vector_layout::<TuplePromise, allocator<TuplePromise>>::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<TuplePromise>, TuplePromise>::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<TuplePromise, allocator<TuplePromise>>::__relocate_promise(
            &raw mut (*this).__layout,
            &raw mut v,
        );
        end
    }

    #[inline]
    pub unsafe fn erase_promise(
        this: *mut Self,
        __position: __wrap_iter<*const TuplePromise>,
    ) -> __wrap_iter<*mut TuplePromise> {
        rt::check!(!eq_wrap_iter_ptr::<TuplePromise>(__position, Self::end_mut(this)), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:1104: libc++ Hardening assertion __position != end() failed: vector::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let ps = sub_wrap_iter::<TuplePromise>(__position, Self::cbegin(this));
        let p = __vector_layout::<TuplePromise, allocator<TuplePromise>>::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(ps);
        Self::__destruct_at_end_promise(
            this,
            move__2::<TuplePromise>(
                p.add(1),
                __vector_layout::<TuplePromise, allocator<TuplePromise>>::__end_ptr_mut(&raw mut (*this).__layout),
                p,
            ),
        );
        Self::__make_iter(this, p)
    }
}

impl rt::Destroy for vector<ExecutionItem, allocator<ExecutionItem>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ExecutionItem, allocator<ExecutionItem>>) {
        vector::<ExecutionItem, allocator<ExecutionItem>>::destroy_2(this)
    }
}

impl rt::Destroy for VectorStringPairCounter {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringPairCounter) { VectorStringPairCounter::destroy_5(this) }
}

impl rt::Destroy for vector<BundlePart, allocator<BundlePart>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<BundlePart, allocator<BundlePart>>) {
        vector::<BundlePart, allocator<BundlePart>>::destroy_2(this)
    }
}

impl VectorStringPairGlobal {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string(
        this: *mut Self,
        __args: *mut Global<String>,
        __args_2: *mut Global<Module>,
    ) -> *mut pair<Global<String>, Global<Module>> {
        rt::scoped!(
            SplitBufferStringGlobal,
            v = SplitBufferStringGlobal::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutStringPairGlobal::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutStringPairGlobal::end(&raw mut v.base);
        allocator_traits::<AllocatorStringGlobal>::construct_ptr_ref::<
            AllocatorStringGlobal,
            pair<Global<String>, Global<Module>>,
            *mut Global<String>,
            *mut Global<Module>,
            Global<String>,
            Global<Module>,
        >(*VectorLayoutStringPairGlobal::__alloc_mut(&raw mut (*this).__layout), end, __args, __args_2);
        end = end.add(1);
        SplitBufferSizeLayoutStringPairGlobal::__set_sentinel(&raw mut v.base, end);
        VectorLayoutStringPairGlobal::__relocate_string(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_string(
        this: *mut Self,
        __args: *mut Global<String>,
        __args_2: *mut Global<Module>,
    ) -> *mut pair<Global<String>, Global<Module>> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<AllocatorStringGlobal>::construct_ptr_ref::<
                AllocatorStringGlobal,
                pair<Global<String>, Global<Module>>,
                *mut Global<String>,
                *mut Global<Module>,
                Global<String>,
                Global<Module>,
            >(
                *VectorLayoutStringPairGlobal::__alloc_mut(&raw mut (*this).__layout),
                VectorLayoutStringPairGlobal::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
                __args_2,
            );
            VectorLayoutStringPairGlobal::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_string(this, __args, __args_2);
        }
        VectorLayoutStringPairGlobal::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl vector<string, allocator<string>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_ref(this: *mut Self, __args: *mut string) -> *mut string {
        rt::scoped!(
            __split_buffer<string>,
            v = __split_buffer::<string>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<string, allocator<string>>::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::<__split_buffer<string>, string>::end(&raw mut v.base);
        allocator_traits::<allocator<string>>::construct_allocator_8(
            *__vector_layout::<string, allocator<string>>::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<string>, string>::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<string, allocator<string>>::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_string_ref(this: *mut Self, __args: *mut string) -> *mut string {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<string>>::construct_allocator_8(
                *__vector_layout::<string, allocator<string>>::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::<string, allocator<string>>::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::<string, allocator<string>>::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_string_ref(this, __args);
        }
        __vector_layout::<string, allocator<string>>::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl vector<Realm, allocator<Realm>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_isolate_ref_context_global(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *const Global<Context>,
    ) -> *mut Realm {
        rt::scoped!(
            __split_buffer<Realm>,
            v = __split_buffer::<Realm>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<Realm, allocator<Realm>>::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::<__split_buffer<Realm>, Realm>::end(&raw mut v.base);
        allocator_traits::<allocator<Realm>>::construct_ptr_ref::<
            allocator<Realm>,
            Realm,
            *mut Isolate,
            *const Global<Context>,
            *mut *mut Isolate,
            *const Global<Context>,
        >(
            *__vector_layout::<Realm, allocator<Realm>>::__alloc_mut(&raw mut (*this).__layout), end, *__args, __args_2
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<Realm>, Realm>::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<Realm, allocator<Realm>>::__relocate_split_buffer_2(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_isolate_ref_context_local(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut Local<Context>,
    ) -> *mut Realm {
        rt::scoped!(
            __split_buffer<Realm>,
            v = __split_buffer::<Realm>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<Realm, allocator<Realm>>::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::<__split_buffer<Realm>, Realm>::end(&raw mut v.base);
        allocator_traits::<allocator<Realm>>::construct_ptr_ref::<
            allocator<Realm>,
            Realm,
            *mut Isolate,
            Local<Context>,
            *mut *mut Isolate,
            *mut Local<Context>,
        >(
            *__vector_layout::<Realm, allocator<Realm>>::__alloc_mut(&raw mut (*this).__layout), end, *__args, *__args_2
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<Realm>, Realm>::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<Realm, allocator<Realm>>::__relocate_split_buffer_2(&raw mut (*this).__layout, &raw mut v);
        end
    }
}

impl VectorBool {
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
        Self::index_mut(this, __n)
    }
}
