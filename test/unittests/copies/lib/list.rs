// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/list

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::include::v8_internal::StrongRootAllocator;
use crate::lib::__memory::allocation_guard::{
    __allocation_guard_0d25, __allocation_guard_165c, __allocation_guard_3035, __allocation_guard_3283,
    __allocation_guard_5bc4, __allocation_guard_7230, __allocation_guard_a7c7, __allocation_guard_acb5,
    __allocation_guard_dd9d, __allocation_guard_ea27, __allocation_guard_ec0e, __allocation_guard_f4ef,
    __allocation_guard_fd03,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::{
    allocator_traits, allocator_traits_02c3, allocator_traits_056b, allocator_traits_3b36, allocator_traits_442b,
    allocator_traits_5ed0, allocator_traits_6f41, allocator_traits_7d93, allocator_traits_8403, allocator_traits_d584,
    allocator_traits_ddd8, allocator_traits_edd2, allocator_traits_f1b3, allocator_traits_f7d1,
};
use crate::lib::__memory::construct_at::{
    __Cr___construct_at_T_T_T_43_20271, __Cr___construct_at_T_T_T_43_e1d4b, __Cr___destroy_at_T_58_6f259,
};
use crate::lib::__memory::pointer_traits::pointer_traits;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_Task_abff1, unique_ptr_BasicBlockProfilerData};
use crate::lib::__utility::pair::pair;
use crate::lib::list::{
    __Cr___list_imp_4eb0f, __Cr_list_f801f, __Cr_op_ne_T_T_7f2bb, __list_const_iterator, __list_const_iterator_ae61,
    __list_imp_0235, __list_imp_1810, __list_imp_3610, __list_imp_6d90, __list_imp_CopyableAny_6082,
    __list_imp_JumpTablePatcher_cbab, __list_imp_JumpTableRunner_d294, __list_imp_a91d, __list_imp_e803,
    __list_imp_i32_RecyclingZoneAllocator_i32, __list_imp_i32_ZoneIntAllocator, __list_imp_i32_allocator_i32,
    __list_iterator, __list_iterator_d5db, __list_node, __list_node_261e, __list_node_base, __list_node_base_d8c2,
    list_6dd3, list_98dd, list_CopyableAny, list_ElementOfImplCorpusType, list_JumpTablePatcher, list_JumpTableRunner,
    list_ThreadWithNewIsolate, list_c7b7, list_c801, list_d9b3, list_db77, list_ff33, list_i32,
    list_i32_RecyclingZoneAllocator_i32, list_i32_ZoneIntAllocator, list_pair_unique_ptr_Task_TimeTicks,
    list_tuple_ElementOfImplCorpusType_u8, list_tuple_i8, list_tuple_string_CopyableAny,
    list_tuple_u8_ElementOfImplCorpusType,
};
use crate::lib::tuple::{tuple_5bd2, tuple_d73d, tuple_string_CopyableAny};
use crate::lib::variant::variant_37e9;
use crate::src::base::platform::mutex::Mutex;
use crate::src::base::platform::time::TimeTicks;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap::StrongRootAllocator_usize;
use crate::src::zone::zone_allocator::{RecyclingZoneAllocator, ZoneAllocator};
use crate::test_::unittests::copies::lib::__memory::allocation_guard::__allocation_guard_700b;
use crate::test_::unittests::copies::lib::__memory::construct_at::__construct_at_2308;
use crate::test_::unittests::wasm::jump_table_assembler_unittest::{JumpTablePatcher, JumpTableRunner};
use crate::test_::unittests::wasm::wasm_shared_engine_unittest::{
    ThreadWithNewIsolate, WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_298,
    WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_308,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;

impl __list_node<i32> {
    #[inline]
    pub unsafe fn new___list_node_base_i32_void_ptr_ptr(
        __prev: *mut __list_node_base<i32>,
        __next: *mut __list_node_base<i32>,
    ) -> Self {
        Self { base: __list_node_base::<i32>::new(__prev, __next), __value_: 0 }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_66a8 {
    pub __end_: __list_node_base<variant_37e9>,
    pub __size_: usize,
}

impl __list_imp_66a8 {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base<variant_37e9> {
        pointer_traits::<*mut __list_node_base<variant_37e9>>::pointer_to(
            &raw const (*this).__end_ as *mut __list_node_base<variant_37e9>,
        )
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator<variant_37e9> {
        __list_iterator::<variant_37e9>::new((*this).__end_.__next_)
    }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __list_const_iterator<variant_37e9> {
        __list_const_iterator::<variant_37e9>::__Cr_new_T_93119((*this).__end_.__next_)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator<variant_37e9> {
        __list_iterator::<variant_37e9>::new(Self::__end_as_link(this))
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __list_const_iterator<variant_37e9> {
        __list_const_iterator::<variant_37e9>::__Cr_new_T_93119(Self::__end_as_link(this))
    }

    #[inline]
    pub unsafe fn __create_node_96eb(
        this: *mut Self,
        __prev: *mut __list_node_base<variant_37e9>,
        __next: *mut __list_node_base<variant_37e9>,
        __args: *const variant_37e9,
    ) -> *mut __list_node<variant_37e9> {
        rt::local!(guard, __allocation_guard_700b);
        __allocation_guard_700b::ctor_89de(
            guard,
            allocator::<__list_node<variant_37e9>> { _empty: 0, _of: std::marker::PhantomData },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __Cr___construct_at_T_T_T_43_e1d4b::<variant_37e9>(__allocation_guard_700b::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_8403::__Cr_construct_T_variant_37e9_ptr_variant_37e9_ref_361_9f0d5(
            allocator::<__list_node<variant_37e9>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<variant_37e9>::__get_value(__allocation_guard_700b::__get(guard)),
            __args,
        );
        __allocation_guard_700b::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __create_node_8f5f(
        this: *mut Self,
        __prev: *mut __list_node_base<variant_37e9>,
        __next: *mut __list_node_base<variant_37e9>,
        __args: *mut variant_37e9,
    ) -> *mut __list_node<variant_37e9> {
        rt::local!(guard, __allocation_guard_700b);
        __allocation_guard_700b::ctor_89de(
            guard,
            allocator::<__list_node<variant_37e9>> { _empty: 0, _of: std::marker::PhantomData },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __Cr___construct_at_T_T_T_43_e1d4b::<variant_37e9>(__allocation_guard_700b::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_8403::__Cr_construct_T_variant_37e9_ptr_variant_37e9_ref_361_579bd(
            allocator::<__list_node<variant_37e9>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<variant_37e9>::__get_value(__allocation_guard_700b::__get(guard)),
            __args,
        );
        __allocation_guard_700b::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node<variant_37e9>) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_8403::destroy_variant_37e9_ptr(
            allocator::<__list_node<variant_37e9>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<variant_37e9>::__get_value(__node),
        );
        __Cr___destroy_at_T_58_6f259::<variant_37e9>(__node);
        allocator_traits_8403::__Cr_deallocate_T_T_usize_3a201(
            &raw mut (*this).__end_ as *mut allocator<__list_node<variant_37e9>>,
            __node,
            1,
        );
    }

    /// Unlink nodes [__f, __l]
    #[inline]
    pub unsafe fn __unlink_nodes(__f: *mut __list_node_base<variant_37e9>, __l: *mut __list_node_base<variant_37e9>) {
        (*(*__f).__prev_).__next_ = (*__l).__next_;
        (*(*__l).__next_).__prev_ = (*__f).__prev_;
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __list_node_base::<variant_37e9>::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }

    #[inline]
    pub unsafe fn ctor_allocator_514c_ref(this: *mut Self, __a: allocator<__list_node<variant_37e9>>) {
        __list_node_base::<variant_37e9>::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }

    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }

    pub unsafe fn clear(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base::<variant_37e9>::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node(this, np);
            }
        }
    }
}

impl __list_imp_CopyableAny_6082 {
    #[inline]
    pub unsafe fn __create_node_CopyableAny_ref(
        this: *mut Self,
        __prev: *mut __list_node_base<CopyableAny>,
        __next: *mut __list_node_base<CopyableAny>,
        __args: *const CopyableAny,
    ) -> *mut __list_node<CopyableAny> {
        rt::local!(guard, __allocation_guard_7230);
        __allocation_guard_7230::__Cr_ctor_T_usize_52_5bc55(
            guard,
            allocator::<__list_node<CopyableAny>> { _empty: 0, _of: std::marker::PhantomData },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __Cr___construct_at_T_T_T_43_e1d4b::<CopyableAny>(__allocation_guard_7230::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_f7d1::__Cr_construct_T_CopyableAny_ptr_CopyableAny_ref_361_4cfc7(
            allocator::<__list_node<CopyableAny>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<CopyableAny>::__get_value(__allocation_guard_7230::__get(guard)),
            __args,
        );
        __allocation_guard_7230::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __create_node_CopyableAny(
        this: *mut Self,
        __prev: *mut __list_node_base<CopyableAny>,
        __next: *mut __list_node_base<CopyableAny>,
        __args: *mut CopyableAny,
    ) -> *mut __list_node<CopyableAny> {
        rt::local!(guard, __allocation_guard_7230);
        __allocation_guard_7230::__Cr_ctor_T_usize_52_5bc55(
            guard,
            allocator::<__list_node<CopyableAny>> { _empty: 0, _of: std::marker::PhantomData },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __Cr___construct_at_T_T_T_43_e1d4b::<CopyableAny>(__allocation_guard_7230::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_f7d1::__Cr_construct_T_CopyableAny_ptr_CopyableAny_ref_361_7eac5(
            allocator::<__list_node<CopyableAny>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<CopyableAny>::__get_value(__allocation_guard_7230::__get(guard)),
            __args,
        );
        __allocation_guard_7230::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __delete_node___list_node_CopyableAny_void_ptr_ptr(
        this: *mut Self,
        __node: *mut __list_node<CopyableAny>,
    ) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_f7d1::destroy_CopyableAny_ptr(
            allocator::<__list_node<CopyableAny>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<CopyableAny>::__get_value(__node),
        );
        __Cr___destroy_at_T_58_6f259::<CopyableAny>(__node);
        allocator_traits_f7d1::__Cr_deallocate_T_T_usize_3a201(
            &raw mut (*this).__end_ as *mut allocator<__list_node<CopyableAny>>,
            __node,
            1,
        );
    }

    pub unsafe fn __Cr_dtor_7d4fd(this: *mut Self) { Self::__Cr_clear_ac261(this); }

    pub unsafe fn __Cr_clear_ac261(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base::<CopyableAny>::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node___list_node_CopyableAny_void_ptr_ptr(this, np);
            }
        }
    }
}

impl __list_imp_e803 {
    #[inline]
    pub unsafe fn __create_node_ElementOfImplCorpusType_ref(
        this: *mut Self,
        __prev: *mut __list_node_base<usize>,
        __next: *mut __list_node_base<usize>,
        __args: *const ElementOfImplCorpusType,
    ) -> *mut __list_node<usize> {
        rt::local!(guard, __allocation_guard_a7c7);
        __allocation_guard_a7c7::__Cr_ctor_T_usize_52_5bc55(
            guard,
            allocator::<__list_node<usize>> { _empty: 0, _of: std::marker::PhantomData },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __Cr___construct_at_T_T_T_43_20271(__allocation_guard_a7c7::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_5ed0::__Cr_construct_T_T_T_361_17111::<allocator<__list_node<usize>>, ElementOfImplCorpusType>(
            allocator::<__list_node<usize>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<usize>::__get_value(__allocation_guard_a7c7::__get(guard)),
            *__args,
        );
        __allocation_guard_a7c7::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __create_node_ElementOfImplCorpusType(
        this: *mut Self,
        __prev: *mut __list_node_base<usize>,
        __next: *mut __list_node_base<usize>,
        __args: *mut ElementOfImplCorpusType,
    ) -> *mut __list_node<usize> {
        rt::local!(guard, __allocation_guard_a7c7);
        __allocation_guard_a7c7::__Cr_ctor_T_usize_52_5bc55(
            guard,
            allocator::<__list_node<usize>> { _empty: 0, _of: std::marker::PhantomData },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __Cr___construct_at_T_T_T_43_20271(__allocation_guard_a7c7::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_5ed0::__Cr_construct_T_T_T_361_17111::<allocator<__list_node<usize>>, ElementOfImplCorpusType>(
            allocator::<__list_node<usize>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<usize>::__get_value(__allocation_guard_a7c7::__get(guard)),
            *__args,
        );
        __allocation_guard_a7c7::__release_ptr(guard)
    }
}

impl __list_imp_i32_allocator_i32 {
    #[inline]
    pub unsafe fn __create_node_i32_ref(
        this: *mut Self,
        __prev: *mut __list_node_base<i32>,
        __next: *mut __list_node_base<i32>,
        __args: *const i32,
    ) -> *mut __list_node<i32> {
        rt::local!(guard, __allocation_guard_3283);
        __allocation_guard_3283::__Cr_ctor_T_usize_52_5bc55(
            guard,
            allocator::<__list_node<i32>> { _empty: 0, _of: std::marker::PhantomData },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_2308(__allocation_guard_3283::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_02c3::__Cr_construct_T_T_T_361_17111::<allocator<__list_node<i32>>, i32>(
            allocator::<__list_node<i32>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<i32>::__get_value(__allocation_guard_3283::__get(guard)),
            *__args,
        );
        __allocation_guard_3283::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __create_node_i32(
        this: *mut Self,
        __prev: *mut __list_node_base<i32>,
        __next: *mut __list_node_base<i32>,
        __args: *mut i32,
    ) -> *mut __list_node<i32> {
        rt::local!(guard, __allocation_guard_3283);
        __allocation_guard_3283::__Cr_ctor_T_usize_52_5bc55(
            guard,
            allocator::<__list_node<i32>> { _empty: 0, _of: std::marker::PhantomData },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_2308(__allocation_guard_3283::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_02c3::__Cr_construct_T_T_T_361_17111::<allocator<__list_node<i32>>, i32>(
            allocator::<__list_node<i32>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<i32>::__get_value(__allocation_guard_3283::__get(guard)),
            *__args,
        );
        __allocation_guard_3283::__release_ptr(guard)
    }
}

impl __list_imp_i32_RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn __Cr___create_node_i32_ref___list_node_base_i32_void_ptr_ptr___list_node_b_b3b56(
        this: *mut Self,
        __prev: *mut __list_node_base<i32>,
        __next: *mut __list_node_base<i32>,
        __args: *const i32,
    ) -> *mut __list_node<i32> {
        rt::local!(guard, __allocation_guard_ec0e);
        __allocation_guard_ec0e::ctor_91b8(guard, (*this).__node_alloc_, 1);
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_2308(__allocation_guard_ec0e::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_442b::__Cr_construct_T_T_T_361_17111::<*mut RecyclingZoneAllocator<__list_node<i32>>, i32>(
            &raw mut (*this).__node_alloc_,
            __list_node::<i32>::__get_value(__allocation_guard_ec0e::__get(guard)),
            *__args,
        );
        __allocation_guard_ec0e::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node<i32>) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_442b::__Cr_deallocate_T_T_usize_8f731(&raw mut (*this).__node_alloc_, __node, 1);
    }

    #[inline]
    pub unsafe fn ctor_RecyclingZoneAllocator_i32_ref(this: *mut Self, __a: RecyclingZoneAllocator<i32>) {
        __list_node_base::<i32>::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
        (*this).__node_alloc_ = RecyclingZoneAllocator::<__list_node<i32>>::new_T::<i32>(__a);
    }

    pub unsafe fn __Cr_dtor_88a9a(this: *mut Self) { Self::__Cr_clear_fda94(this); }

    pub unsafe fn __Cr_clear_fda94(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base::<i32>::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node(this, np);
            }
        }
    }
}

impl __list_imp_i32_ZoneIntAllocator {
    #[inline]
    pub unsafe fn __Cr___create_node_i32_ref___list_node_base_i32_void_ptr_ptr___list_node_b_6496a(
        this: *mut Self,
        __prev: *mut __list_node_base<i32>,
        __next: *mut __list_node_base<i32>,
        __args: *const i32,
    ) -> *mut __list_node<i32> {
        rt::local!(guard, __allocation_guard_ea27);
        __allocation_guard_ea27::__Cr_ctor_T_usize_52_ba70f(guard, (*this).__node_alloc_, 1);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_2308(__allocation_guard_ea27::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_7d93::__Cr_construct_T_T_T_361_17111::<*mut ZoneAllocator<__list_node<i32>>, i32>(
            &raw mut (*this).__node_alloc_,
            __list_node::<i32>::__get_value(__allocation_guard_ea27::__get(guard)),
            *__args,
        );
        __allocation_guard_ea27::__release_ptr(guard)
    }
}

impl __list_imp_3610 {
    #[inline]
    pub unsafe fn __create_node_unique_ptr_Task_TimeTicks(
        this: *mut Self,
        __prev: *mut __list_node_base_d8c2,
        __next: *mut __list_node_base_d8c2,
        __args: *mut __Cr_unique_ptr_Task_abff1,
        __args_4: *mut TimeTicks,
    ) -> *mut __list_node_261e {
        rt::local!(guard, __allocation_guard_165c);
        __allocation_guard_165c::__Cr_ctor_T_usize_52_5bc55(
            guard,
            allocator::<__list_node_261e> { _empty: 0, _of: std::marker::PhantomData },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __Cr___construct_at_T_T_T_43_e1d4b::<pair<__Cr_unique_ptr_Task_abff1, TimeTicks>>(
            __allocation_guard_165c::__get(guard),
            __prev,
            __next,
        );
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<allocator<__list_node_261e>>::construct_db86(
            allocator::<__list_node_261e> { _empty: 0, _of: std::marker::PhantomData },
            __list_node_261e::__get_value(__allocation_guard_165c::__get(guard)),
            __args,
            __args_4,
        );
        __allocation_guard_165c::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __delete_node___list_node_261e_ptr(this: *mut Self, __node: *mut __list_node_261e) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits::<allocator<__list_node_261e>>::destroy_pair_unique_ptr_Task_TimeTicks_0(
            allocator::<__list_node_261e> { _empty: 0, _of: std::marker::PhantomData },
            __list_node_261e::__get_value(__node),
        );
        __Cr___destroy_at_T_58_6f259::<pair<__Cr_unique_ptr_Task_abff1, TimeTicks>>(__node);
        allocator_traits::<allocator<__list_node_261e>>::__Cr_deallocate_T_T_usize_3a201(
            &raw mut (*this).__end_ as *mut allocator<__list_node_261e>,
            __node,
            1,
        );
    }

    pub unsafe fn __Cr_dtor_8814f(this: *mut Self) { Self::__Cr_clear_4bcce(this); }

    pub unsafe fn __Cr_clear_4bcce(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base_d8c2::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node___list_node_261e_ptr(this, np);
            }
        }
    }
}

impl __list_imp_1810 {
    #[inline]
    pub unsafe fn __create_node_29b3(
        this: *mut Self,
        __prev: *mut __list_node_base<tuple_5bd2>,
        __next: *mut __list_node_base<tuple_5bd2>,
        __args: *const tuple_5bd2,
    ) -> *mut __list_node<tuple_5bd2> {
        rt::local!(guard, __allocation_guard_acb5);
        __allocation_guard_acb5::__Cr_ctor_T_usize_52_5bc55(
            guard,
            allocator::<__list_node<tuple_5bd2>> { _empty: 0, _of: std::marker::PhantomData },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __Cr___construct_at_T_T_T_43_e1d4b::<tuple_5bd2>(__allocation_guard_acb5::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_ddd8::__Cr_construct_T_tuple_5bd2_ptr_tuple_5bd2_ref_361_64803(
            allocator::<__list_node<tuple_5bd2>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<tuple_5bd2>::__get_value(__allocation_guard_acb5::__get(guard)),
            __args,
        );
        __allocation_guard_acb5::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __create_node_db0b(
        this: *mut Self,
        __prev: *mut __list_node_base<tuple_5bd2>,
        __next: *mut __list_node_base<tuple_5bd2>,
        __args: *mut tuple_5bd2,
    ) -> *mut __list_node<tuple_5bd2> {
        rt::local!(guard, __allocation_guard_acb5);
        __allocation_guard_acb5::__Cr_ctor_T_usize_52_5bc55(
            guard,
            allocator::<__list_node<tuple_5bd2>> { _empty: 0, _of: std::marker::PhantomData },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __Cr___construct_at_T_T_T_43_e1d4b::<tuple_5bd2>(__allocation_guard_acb5::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_ddd8::__Cr_construct_T_tuple_5bd2_ptr_tuple_5bd2_ref_361_4dbf1(
            allocator::<__list_node<tuple_5bd2>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<tuple_5bd2>::__get_value(__allocation_guard_acb5::__get(guard)),
            __args,
        );
        __allocation_guard_acb5::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __delete_node___list_node_4eab_ptr(this: *mut Self, __node: *mut __list_node<tuple_5bd2>) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_ddd8::destroy_tuple_5bd2_ptr(
            allocator::<__list_node<tuple_5bd2>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<tuple_5bd2>::__get_value(__node),
        );
        __Cr___destroy_at_T_58_6f259::<tuple_5bd2>(__node);
        allocator_traits_ddd8::__Cr_deallocate_T_T_usize_3a201(
            &raw mut (*this).__end_ as *mut allocator<__list_node<tuple_5bd2>>,
            __node,
            1,
        );
    }

    pub unsafe fn __Cr_dtor_1cb30(this: *mut Self) { Self::__Cr_clear_a0769(this); }

    pub unsafe fn __Cr_clear_a0769(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base::<tuple_5bd2>::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node___list_node_4eab_ptr(this, np);
            }
        }
    }
}

impl __list_imp_0235 {
    #[inline]
    pub unsafe fn __create_node_tuple_string_CopyableAny_ref(
        this: *mut Self,
        __prev: *mut __list_node_base<tuple_string_CopyableAny>,
        __next: *mut __list_node_base<tuple_string_CopyableAny>,
        __args: *const tuple_string_CopyableAny,
    ) -> *mut __list_node<tuple_string_CopyableAny> {
        rt::local!(guard, __allocation_guard_3035);
        __allocation_guard_3035::__Cr_ctor_T_usize_52_5bc55(
            guard,
            allocator::<__list_node<tuple_string_CopyableAny>> { _empty: 0, _of: std::marker::PhantomData },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __Cr___construct_at_T_T_T_43_e1d4b::<tuple_string_CopyableAny>(
            __allocation_guard_3035::__get(guard),
            __prev,
            __next,
        );
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_edd2::__Cr_construct_T_tuple_string_CopyableAny_ptr_tuple_string_Cop_8adb3(
            allocator::<__list_node<tuple_string_CopyableAny>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<tuple_string_CopyableAny>::__get_value(__allocation_guard_3035::__get(guard)),
            __args,
        );
        __allocation_guard_3035::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __create_node_tuple_string_CopyableAny(
        this: *mut Self,
        __prev: *mut __list_node_base<tuple_string_CopyableAny>,
        __next: *mut __list_node_base<tuple_string_CopyableAny>,
        __args: *mut tuple_string_CopyableAny,
    ) -> *mut __list_node<tuple_string_CopyableAny> {
        rt::local!(guard, __allocation_guard_3035);
        __allocation_guard_3035::__Cr_ctor_T_usize_52_5bc55(
            guard,
            allocator::<__list_node<tuple_string_CopyableAny>> { _empty: 0, _of: std::marker::PhantomData },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __Cr___construct_at_T_T_T_43_e1d4b::<tuple_string_CopyableAny>(
            __allocation_guard_3035::__get(guard),
            __prev,
            __next,
        );
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_edd2::__Cr_construct_T_tuple_string_CopyableAny_ptr_tuple_string_Cop_31c23(
            allocator::<__list_node<tuple_string_CopyableAny>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<tuple_string_CopyableAny>::__get_value(__allocation_guard_3035::__get(guard)),
            __args,
        );
        __allocation_guard_3035::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __delete_node___list_node_df83_ptr(
        this: *mut Self,
        __node: *mut __list_node<tuple_string_CopyableAny>,
    ) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_edd2::destroy_tuple_string_CopyableAny_ptr(
            allocator::<__list_node<tuple_string_CopyableAny>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<tuple_string_CopyableAny>::__get_value(__node),
        );
        __Cr___destroy_at_T_58_6f259::<tuple_string_CopyableAny>(__node);
        allocator_traits_edd2::__Cr_deallocate_T_T_usize_3a201(
            &raw mut (*this).__end_ as *mut allocator<__list_node<tuple_string_CopyableAny>>,
            __node,
            1,
        );
    }

    pub unsafe fn __Cr_dtor_035a0(this: *mut Self) { Self::__Cr_clear_49d7d(this); }

    pub unsafe fn __Cr_clear_49d7d(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base::<tuple_string_CopyableAny>::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node___list_node_df83_ptr(this, np);
            }
        }
    }
}

impl __list_imp_a91d {
    #[inline]
    pub unsafe fn __create_node_2a02(
        this: *mut Self,
        __prev: *mut __list_node_base<tuple_d73d>,
        __next: *mut __list_node_base<tuple_d73d>,
        __args: *const tuple_d73d,
    ) -> *mut __list_node<tuple_d73d> {
        rt::local!(guard, __allocation_guard_dd9d);
        __allocation_guard_dd9d::__Cr_ctor_T_usize_52_5bc55(
            guard,
            allocator::<__list_node<tuple_d73d>> { _empty: 0, _of: std::marker::PhantomData },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __Cr___construct_at_T_T_T_43_e1d4b::<tuple_d73d>(__allocation_guard_dd9d::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_f1b3::__Cr_construct_T_tuple_d73d_ptr_tuple_d73d_ref_361_a1261(
            allocator::<__list_node<tuple_d73d>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<tuple_d73d>::__get_value(__allocation_guard_dd9d::__get(guard)),
            __args,
        );
        __allocation_guard_dd9d::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __create_node_aeb8(
        this: *mut Self,
        __prev: *mut __list_node_base<tuple_d73d>,
        __next: *mut __list_node_base<tuple_d73d>,
        __args: *mut tuple_d73d,
    ) -> *mut __list_node<tuple_d73d> {
        rt::local!(guard, __allocation_guard_dd9d);
        __allocation_guard_dd9d::__Cr_ctor_T_usize_52_5bc55(
            guard,
            allocator::<__list_node<tuple_d73d>> { _empty: 0, _of: std::marker::PhantomData },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __Cr___construct_at_T_T_T_43_e1d4b::<tuple_d73d>(__allocation_guard_dd9d::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_f1b3::__Cr_construct_T_tuple_d73d_ptr_tuple_d73d_ref_361_163ab(
            allocator::<__list_node<tuple_d73d>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<tuple_d73d>::__get_value(__allocation_guard_dd9d::__get(guard)),
            __args,
        );
        __allocation_guard_dd9d::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __delete_node___list_node_ff9f_ptr(this: *mut Self, __node: *mut __list_node<tuple_d73d>) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_f1b3::destroy_tuple_d73d_ptr(
            allocator::<__list_node<tuple_d73d>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<tuple_d73d>::__get_value(__node),
        );
        __Cr___destroy_at_T_58_6f259::<tuple_d73d>(__node);
        allocator_traits_f1b3::__Cr_deallocate_T_T_usize_3a201(
            &raw mut (*this).__end_ as *mut allocator<__list_node<tuple_d73d>>,
            __node,
            1,
        );
    }

    pub unsafe fn __Cr_dtor_863be(this: *mut Self) { Self::__Cr_clear_67039(this); }

    pub unsafe fn __Cr_clear_67039(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base::<tuple_d73d>::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node___list_node_ff9f_ptr(this, np);
            }
        }
    }
}

impl __Cr___list_imp_4eb0f<usize, StrongRootAllocator_usize> {
    #[inline]
    pub unsafe fn __create_node_usize(
        this: *mut Self,
        __prev: *mut __list_node_base<usize>,
        __next: *mut __list_node_base<usize>,
        __args: *mut usize,
    ) -> *mut __list_node<usize> {
        rt::local!(guard, __allocation_guard_5bc4);
        __allocation_guard_5bc4::ctor_80b1(
            guard,
            StrongRootAllocator::<__list_node<usize>> { _empty: 0, _of: std::marker::PhantomData },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __Cr___construct_at_T_T_T_43_20271(__allocation_guard_5bc4::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_056b::__Cr_construct_T_T_T_361_17111::<StrongRootAllocator<__list_node<usize>>, usize>(
            StrongRootAllocator::<__list_node<usize>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<usize>::__get_value(__allocation_guard_5bc4::__get(guard)),
            *__args,
        );
        __allocation_guard_5bc4::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __delete_node___list_node_usize_void_ptr_ptr(this: *mut Self, __node: *mut __list_node<usize>) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_056b::__Cr_deallocate_T_T_usize_64ce3(
            &raw mut (*this).__end_ as *mut StrongRootAllocator<__list_node<usize>>,
            __node,
            1,
        );
    }

    #[inline]
    pub unsafe fn ctor_StrongRootAllocator_usize_ref(this: *mut Self, __a: *const StrongRootAllocator_usize) {
        __list_node_base::<usize>::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
        _ = StrongRootAllocator::<__list_node<usize>>::new_StrongRootAllocator_usize_ref(__a);
    }

    pub unsafe fn __Cr_dtor_44f16(this: *mut Self) { Self::__Cr_clear_359a5(this); }

    pub unsafe fn __Cr_clear_359a5(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base::<usize>::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node___list_node_usize_void_ptr_ptr(this, np);
            }
        }
    }
}

impl __list_imp_JumpTablePatcher_cbab {
    #[inline]
    pub unsafe fn __create_node_Isolate_ptr_a89d(
        this: *mut Self,
        __prev: *mut __list_node_base<JumpTablePatcher>,
        __next: *mut __list_node_base<JumpTablePatcher>,
        __args: *mut *mut Isolate,
        __args_4: *mut usize,
        __args_5: *mut i32,
        __args_6: *mut usize,
        __args_7: *mut usize,
        __args_8: *mut *mut Mutex,
    ) -> *mut __list_node<JumpTablePatcher> {
        rt::local!(guard, __allocation_guard_0d25);
        __allocation_guard_0d25::__Cr_ctor_T_usize_52_5bc55(
            guard,
            allocator::<__list_node<JumpTablePatcher>> { _empty: 0, _of: std::marker::PhantomData },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __Cr___construct_at_T_T_T_43_e1d4b::<JumpTablePatcher>(__allocation_guard_0d25::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_6f41::construct_JumpTablePatcher_5ebc(
            allocator::<__list_node<JumpTablePatcher>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<JumpTablePatcher>::__get_value(__allocation_guard_0d25::__get(guard)),
            *__args,
            *__args_4,
            *__args_5,
            *__args_6,
            *__args_7,
            *__args_8,
        );
        __allocation_guard_0d25::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __delete_node___list_node_JumpTablePatcher_void_ptr_ptr(
        this: *mut Self,
        __node: *mut __list_node<JumpTablePatcher>,
    ) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_6f41::destroy_JumpTablePatcher_0(
            allocator::<__list_node<JumpTablePatcher>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<JumpTablePatcher>::__get_value(__node),
        );
        __Cr___destroy_at_T_58_6f259::<JumpTablePatcher>(__node);
        allocator_traits_6f41::__Cr_deallocate_T_T_usize_3a201(
            &raw mut (*this).__end_ as *mut allocator<__list_node<JumpTablePatcher>>,
            __node,
            1,
        );
    }

    pub unsafe fn __Cr_dtor_edaf5(this: *mut Self) { Self::__Cr_clear_06f9d(this); }

    pub unsafe fn __Cr_clear_06f9d(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base::<JumpTablePatcher>::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node___list_node_JumpTablePatcher_void_ptr_ptr(this, np);
            }
        }
    }
}

impl __list_imp_JumpTableRunner_d294 {
    #[inline]
    pub unsafe fn __create_node_Isolate_ptr_usize_i32_ref(
        this: *mut Self,
        __prev: *mut __list_node_base<JumpTableRunner>,
        __next: *mut __list_node_base<JumpTableRunner>,
        __args: *mut *mut Isolate,
        __args_4: *mut usize,
        __args_5: *mut i32,
    ) -> *mut __list_node<JumpTableRunner> {
        rt::local!(guard, __allocation_guard_f4ef);
        __allocation_guard_f4ef::__Cr_ctor_T_usize_52_5bc55(
            guard,
            allocator::<__list_node<JumpTableRunner>> { _empty: 0, _of: std::marker::PhantomData },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __Cr___construct_at_T_T_T_43_e1d4b::<JumpTableRunner>(__allocation_guard_f4ef::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_3b36::construct_JumpTableRunner_111c(
            allocator::<__list_node<JumpTableRunner>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<JumpTableRunner>::__get_value(__allocation_guard_f4ef::__get(guard)),
            *__args,
            *__args_4,
            *__args_5,
        );
        __allocation_guard_f4ef::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __delete_node___list_node_JumpTableRunner_void_ptr_ptr(
        this: *mut Self,
        __node: *mut __list_node<JumpTableRunner>,
    ) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_3b36::destroy_JumpTableRunner_0(
            allocator::<__list_node<JumpTableRunner>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<JumpTableRunner>::__get_value(__node),
        );
        __Cr___destroy_at_T_58_6f259::<JumpTableRunner>(__node);
        allocator_traits_3b36::__Cr_deallocate_T_T_usize_3a201(
            &raw mut (*this).__end_ as *mut allocator<__list_node<JumpTableRunner>>,
            __node,
            1,
        );
    }

    pub unsafe fn __Cr_dtor_83fb9(this: *mut Self) { Self::__Cr_clear_fe3f3(this); }

    pub unsafe fn __Cr_clear_fe3f3(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base::<JumpTableRunner>::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node___list_node_JumpTableRunner_void_ptr_ptr(this, np);
            }
        }
    }
}

impl __list_imp_6d90 {
    #[inline]
    pub unsafe fn __Cr___create_node_Lambda___list_node_base_ThreadWithNewIsolate_void_ptr__b6e66(
        this: *mut Self,
        __prev: *mut __list_node_base<ThreadWithNewIsolate>,
        __next: *mut __list_node_base<ThreadWithNewIsolate>,
        __args: *mut WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_298,
    ) -> *mut __list_node<ThreadWithNewIsolate> {
        rt::local!(guard, __allocation_guard_fd03);
        __allocation_guard_fd03::__Cr_ctor_T_usize_52_5bc55(
            guard,
            allocator::<__list_node<ThreadWithNewIsolate>> { _empty: 0, _of: std::marker::PhantomData },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __Cr___construct_at_T_T_T_43_e1d4b::<ThreadWithNewIsolate>(
            __allocation_guard_fd03::__get(guard),
            __prev,
            __next,
        );
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_d584::__Cr_construct_ThreadWithNewIsolate_Lambda_0_allocator_8b79_ref_ThreadWithNewIsolate_ptr_Lam_2aa4d(allocator::<__list_node<ThreadWithNewIsolate>> { _empty: 0, _of: std::marker::PhantomData }, __list_node::<ThreadWithNewIsolate>::__get_value(__allocation_guard_fd03::__get(guard)), __args);
        __allocation_guard_fd03::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __Cr___create_node_Lambda___list_node_base_ThreadWithNewIsolate_void_ptr__a3602(
        this: *mut Self,
        __prev: *mut __list_node_base<ThreadWithNewIsolate>,
        __next: *mut __list_node_base<ThreadWithNewIsolate>,
        __args: *mut WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_308,
    ) -> *mut __list_node<ThreadWithNewIsolate> {
        rt::local!(guard, __allocation_guard_fd03);
        __allocation_guard_fd03::__Cr_ctor_T_usize_52_5bc55(
            guard,
            allocator::<__list_node<ThreadWithNewIsolate>> { _empty: 0, _of: std::marker::PhantomData },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __Cr___construct_at_T_T_T_43_e1d4b::<ThreadWithNewIsolate>(
            __allocation_guard_fd03::__get(guard),
            __prev,
            __next,
        );
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_d584::__Cr_construct_ThreadWithNewIsolate_Lambda_0_allocator_8b79_ref_ThreadWithNewIsolate_ptr_Lam_8bd42(allocator::<__list_node<ThreadWithNewIsolate>> { _empty: 0, _of: std::marker::PhantomData }, __list_node::<ThreadWithNewIsolate>::__get_value(__allocation_guard_fd03::__get(guard)), __args);
        __allocation_guard_fd03::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __delete_node___list_node_ThreadWithNewIsolate_void_ptr_ptr(
        this: *mut Self,
        __node: *mut __list_node<ThreadWithNewIsolate>,
    ) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_d584::destroy_ThreadWithNewIsolate_0(
            allocator::<__list_node<ThreadWithNewIsolate>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<ThreadWithNewIsolate>::__get_value(__node),
        );
        __Cr___destroy_at_T_58_6f259::<ThreadWithNewIsolate>(__node);
        allocator_traits_d584::__Cr_deallocate_T_T_usize_3a201(
            &raw mut (*this).__end_ as *mut allocator<__list_node<ThreadWithNewIsolate>>,
            __node,
            1,
        );
    }

    pub unsafe fn __Cr_dtor_fb837(this: *mut Self) { Self::__Cr_clear_3bcad(this); }

    pub unsafe fn __Cr_clear_3bcad(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base::<ThreadWithNewIsolate>::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node___list_node_ThreadWithNewIsolate_void_ptr_ptr(this, np);
            }
        }
    }
}

impl rt::Destroy for list_CopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_CopyableAny) { list_CopyableAny::__Cr_dtor_47ce2(this) }
}

impl list_CopyableAny {
    #[inline]
    pub unsafe fn __Cr_dtor_47ce2(this: *mut Self) {
        __list_imp_CopyableAny_6082::__Cr_dtor_7d4fd(this as *mut __list_imp_CopyableAny_6082);
    }

    pub unsafe fn ctor_list_CopyableAny_ref(this: *mut Self, __c: *const Self) {
        __list_imp_CopyableAny_6082::ctor_T(
            this as *mut __list_imp_CopyableAny_6082,
            allocator_traits_f7d1::select_on_container_copy_construction(allocator::<__list_node<CopyableAny>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }),
        );
        let mut i = Self::begin_const(__c);
        let e = Self::end_const(__c);
        while __Cr_op_ne_T_T_7f2bb::<CopyableAny>(i, e) {
            Self::__Cr_push_back_CopyableAny_ref_0e40f(this, i.op_deref());
            __list_const_iterator::<CopyableAny>::op_inc(&raw mut i);
        }
    }

    pub unsafe fn __Cr_push_back_CopyableAny_ref_0e40f(this: *mut Self, __x: *const CopyableAny) {
        let node = __list_imp_CopyableAny_6082::__create_node_CopyableAny_ref(
            this as *mut __list_imp_CopyableAny_6082,
            /* prev = */ std::ptr::null_mut::<__list_node_base<CopyableAny>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<CopyableAny>>(),
            __x,
        );
        let nl = __list_node::<CopyableAny>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }

    pub unsafe fn __Cr_push_back_CopyableAny_ref_2204a(this: *mut Self, __x: *mut CopyableAny) {
        let node = __list_imp_CopyableAny_6082::__create_node_CopyableAny(
            this as *mut __list_imp_CopyableAny_6082,
            /* prev = */ std::ptr::null_mut::<__list_node_base<CopyableAny>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<CopyableAny>>(),
            __x,
        );
        let nl = __list_node::<CopyableAny>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }

    pub unsafe fn insert___list_const_iterator_CopyableAny_void_ptr(
        this: *mut Self,
        __p: __list_const_iterator<CopyableAny>,
        __x: *mut CopyableAny,
    ) -> __list_iterator<CopyableAny> {
        let node = __list_imp_CopyableAny_6082::__create_node_CopyableAny(
            this as *mut __list_imp_CopyableAny_6082,
            /* prev = */ std::ptr::null_mut::<__list_node_base<CopyableAny>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<CopyableAny>>(),
            __x,
        );
        let nl = __list_node::<CopyableAny>::__as_link(node);
        Self::__link_nodes(__p.__ptr_, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_iterator::<CopyableAny>::new(nl)
    }

    pub unsafe fn erase___list_const_iterator_CopyableAny_void_ptr(
        this: *mut Self,
        __p: __list_const_iterator<CopyableAny>,
    ) -> __list_iterator<CopyableAny> {
        rt::check!(__Cr_op_ne_T_T_7f2bb::<CopyableAny>(__p, __list_const_iterator::<CopyableAny>::__Cr_new_T_0113b(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1412: libc++ Hardening assertion __p != end() failed: list::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let n = __p.__ptr_;
        let r = (*n).__next_;
        __list_imp_CopyableAny_6082::__unlink_nodes(n, n);
        (*this).base.__size_ = (*this).base.__size_.wrapping_sub(1);
        __list_imp_CopyableAny_6082::__delete_node___list_node_CopyableAny_void_ptr_ptr(
            this as *mut __list_imp_CopyableAny_6082,
            __list_node_base::<CopyableAny>::__as_node(n),
        );
        __list_iterator::<CopyableAny>::new(r)
    }
}

impl rt::Destroy for list_ElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_ElementOfImplCorpusType) { list_ElementOfImplCorpusType::__Cr_dtor_abdb5(this) }
}

impl rt::Destroy for list_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_i32) { list_i32::__Cr_dtor_abdb5(this) }
}

impl rt::Destroy for list_i32_RecyclingZoneAllocator_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_i32_RecyclingZoneAllocator_i32) {
        list_i32_RecyclingZoneAllocator_i32::__Cr_dtor_86bf1(this)
    }
}

impl list_i32_RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn __Cr_dtor_86bf1(this: *mut Self) {
        __list_imp_i32_RecyclingZoneAllocator_i32::__Cr_dtor_88a9a(
            this as *mut __list_imp_i32_RecyclingZoneAllocator_i32,
        );
    }

    #[inline]
    pub unsafe fn ctor_RecyclingZoneAllocator_i32_ref(this: *mut Self, __a: RecyclingZoneAllocator<i32>) {
        __list_imp_i32_RecyclingZoneAllocator_i32::ctor_RecyclingZoneAllocator_i32_ref(
            this as *mut __list_imp_i32_RecyclingZoneAllocator_i32,
            __a,
        );
    }

    pub unsafe fn __Cr_push_back_i32_ref_a5b70(this: *mut Self, __x: *const i32) {
        let node = __list_imp_i32_RecyclingZoneAllocator_i32::__Cr___create_node_i32_ref___list_node_base_i32_void_ptr_ptr___list_node_b_b3b56(this as *mut __list_imp_i32_RecyclingZoneAllocator_i32, /* prev = */ std::ptr::null_mut::<__list_node_base<i32>>(), /* next = */ std::ptr::null_mut::<__list_node_base<i32>>(), __x);
        let nl = __list_node::<i32>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl rt::Destroy for list_i32_ZoneIntAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_i32_ZoneIntAllocator) { list_i32_ZoneIntAllocator::__Cr_dtor_6f07f(this) }
}

impl list_pair_unique_ptr_Task_TimeTicks {
    #[inline]
    pub unsafe fn __Cr_dtor_40477(this: *mut Self) { __list_imp_3610::__Cr_dtor_8814f(this as *mut __list_imp_3610); }

    pub unsafe fn emplace_back_unique_ptr_Task_TimeTicks(
        this: *mut Self,
        __args: *mut __Cr_unique_ptr_Task_abff1,
        __args_2: *mut TimeTicks,
    ) -> *mut pair<__Cr_unique_ptr_Task_abff1, TimeTicks> {
        let node = __list_imp_3610::__create_node_unique_ptr_Task_TimeTicks(
            this as *mut __list_imp_3610,
            /* prev = */ std::ptr::null_mut::<__list_node_base_d8c2>(),
            /* next = */ std::ptr::null_mut::<__list_node_base_d8c2>(),
            __args,
            __args_2,
        );
        let nl = __list_node_261e::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_node_261e::__get_value(node)
    }

    pub unsafe fn erase___list_const_iterator_ae61(
        this: *mut Self,
        __p: __list_const_iterator_ae61,
    ) -> __list_iterator_d5db {
        rt::check!(__Cr_op_ne_T_T_7f2bb::<pair<__Cr_unique_ptr_Task_abff1, TimeTicks>>(__p, __list_const_iterator_ae61::__Cr_new_T_0113b(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1412: libc++ Hardening assertion __p != end() failed: list::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let n = __p.__ptr_;
        let r = (*n).__next_;
        __list_imp_3610::__unlink_nodes(n, n);
        (*this).base.__size_ = (*this).base.__size_.wrapping_sub(1);
        __list_imp_3610::__delete_node___list_node_261e_ptr(
            this as *mut __list_imp_3610,
            __list_node_base_d8c2::__as_node(n),
        );
        __list_iterator_d5db::new(r)
    }
}

impl rt::Destroy for list_tuple_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_tuple_i8) { list_tuple_i8::__Cr_dtor_abdb5(this) }
}

impl rt::Destroy for list_db77 {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_db77) { list_db77::__Cr_dtor_abdb5(this) }
}

impl rt::Destroy for list_tuple_ElementOfImplCorpusType_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_tuple_ElementOfImplCorpusType_u8) {
        list_tuple_ElementOfImplCorpusType_u8::__Cr_dtor_abdb5(this)
    }
}

impl rt::Destroy for list_6dd3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_6dd3) { list_6dd3::__Cr_dtor_335b2(this) }
}

impl list_6dd3 {
    #[inline]
    pub unsafe fn __Cr_dtor_335b2(this: *mut Self) { __list_imp_1810::__Cr_dtor_1cb30(this as *mut __list_imp_1810); }

    pub unsafe fn ctor_list_6dd3_ref(this: *mut Self, __c: *const Self) {
        __list_imp_1810::ctor_T(
            this as *mut __list_imp_1810,
            allocator_traits_ddd8::select_on_container_copy_construction(allocator::<__list_node<tuple_5bd2>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }),
        );
        let mut i = Self::begin_const(__c);
        let e = Self::end_const(__c);
        while __Cr_op_ne_T_T_7f2bb::<tuple_5bd2>(i, e) {
            Self::__Cr_push_back_tuple_5bd2_ref_cf727(this, i.op_deref());
            __list_const_iterator::<tuple_5bd2>::op_inc(&raw mut i);
        }
    }

    pub unsafe fn __Cr_push_back_tuple_5bd2_ref_cf727(this: *mut Self, __x: *const tuple_5bd2) {
        let node = __list_imp_1810::__create_node_29b3(
            this as *mut __list_imp_1810,
            /* prev = */ std::ptr::null_mut::<__list_node_base<tuple_5bd2>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<tuple_5bd2>>(),
            __x,
        );
        let nl = __list_node::<tuple_5bd2>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }

    pub unsafe fn __Cr_push_back_tuple_5bd2_ref_8a91f(this: *mut Self, __x: *mut tuple_5bd2) {
        let node = __list_imp_1810::__create_node_db0b(
            this as *mut __list_imp_1810,
            /* prev = */ std::ptr::null_mut::<__list_node_base<tuple_5bd2>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<tuple_5bd2>>(),
            __x,
        );
        let nl = __list_node::<tuple_5bd2>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }

    pub unsafe fn insert___list_const_iterator_1e47(
        this: *mut Self,
        __p: __list_const_iterator<tuple_5bd2>,
        __x: *mut tuple_5bd2,
    ) -> __list_iterator<tuple_5bd2> {
        let node = __list_imp_1810::__create_node_db0b(
            this as *mut __list_imp_1810,
            /* prev = */ std::ptr::null_mut::<__list_node_base<tuple_5bd2>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<tuple_5bd2>>(),
            __x,
        );
        let nl = __list_node::<tuple_5bd2>::__as_link(node);
        Self::__link_nodes(__p.__ptr_, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_iterator::<tuple_5bd2>::new(nl)
    }

    pub unsafe fn erase___list_const_iterator_1e47(
        this: *mut Self,
        __p: __list_const_iterator<tuple_5bd2>,
    ) -> __list_iterator<tuple_5bd2> {
        rt::check!(__Cr_op_ne_T_T_7f2bb::<tuple_5bd2>(__p, __list_const_iterator::<tuple_5bd2>::__Cr_new_T_0113b(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1412: libc++ Hardening assertion __p != end() failed: list::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let n = __p.__ptr_;
        let r = (*n).__next_;
        __list_imp_1810::__unlink_nodes(n, n);
        (*this).base.__size_ = (*this).base.__size_.wrapping_sub(1);
        __list_imp_1810::__delete_node___list_node_4eab_ptr(
            this as *mut __list_imp_1810,
            __list_node_base::<tuple_5bd2>::__as_node(n),
        );
        __list_iterator::<tuple_5bd2>::new(r)
    }
}

impl rt::Destroy for list_tuple_string_CopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_tuple_string_CopyableAny) { list_tuple_string_CopyableAny::__Cr_dtor_f588a(this) }
}

impl list_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn __Cr_dtor_f588a(this: *mut Self) { __list_imp_0235::__Cr_dtor_035a0(this as *mut __list_imp_0235); }

    pub unsafe fn ctor_list_tuple_string_CopyableAny_ref(this: *mut Self, __c: *const Self) {
        __list_imp_0235::ctor_T(
            this as *mut __list_imp_0235,
            allocator_traits_edd2::select_on_container_copy_construction(allocator::<
                __list_node<tuple_string_CopyableAny>,
            > {
                _empty: 0,
                _of: std::marker::PhantomData,
            }),
        );
        let mut i = Self::begin_const(__c);
        let e = Self::end_const(__c);
        while __Cr_op_ne_T_T_7f2bb::<tuple_string_CopyableAny>(i, e) {
            Self::__Cr_push_back_tuple_string_CopyableAny_ref_c7386(this, i.op_deref());
            __list_const_iterator::<tuple_string_CopyableAny>::op_inc(&raw mut i);
        }
    }

    pub unsafe fn __Cr_push_back_tuple_string_CopyableAny_ref_c7386(
        this: *mut Self,
        __x: *const tuple_string_CopyableAny,
    ) {
        let node = __list_imp_0235::__create_node_tuple_string_CopyableAny_ref(
            this as *mut __list_imp_0235,
            /* prev = */ std::ptr::null_mut::<__list_node_base<tuple_string_CopyableAny>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<tuple_string_CopyableAny>>(),
            __x,
        );
        let nl = __list_node::<tuple_string_CopyableAny>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }

    pub unsafe fn __Cr_push_back_tuple_string_CopyableAny_ref_c2223(
        this: *mut Self,
        __x: *mut tuple_string_CopyableAny,
    ) {
        let node = __list_imp_0235::__create_node_tuple_string_CopyableAny(
            this as *mut __list_imp_0235,
            /* prev = */ std::ptr::null_mut::<__list_node_base<tuple_string_CopyableAny>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<tuple_string_CopyableAny>>(),
            __x,
        );
        let nl = __list_node::<tuple_string_CopyableAny>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }

    pub unsafe fn insert___list_const_iterator_86c4(
        this: *mut Self,
        __p: __list_const_iterator<tuple_string_CopyableAny>,
        __x: *mut tuple_string_CopyableAny,
    ) -> __list_iterator<tuple_string_CopyableAny> {
        let node = __list_imp_0235::__create_node_tuple_string_CopyableAny(
            this as *mut __list_imp_0235,
            /* prev = */ std::ptr::null_mut::<__list_node_base<tuple_string_CopyableAny>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<tuple_string_CopyableAny>>(),
            __x,
        );
        let nl = __list_node::<tuple_string_CopyableAny>::__as_link(node);
        Self::__link_nodes(__p.__ptr_, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_iterator::<tuple_string_CopyableAny>::new(nl)
    }

    pub unsafe fn erase___list_const_iterator_86c4(
        this: *mut Self,
        __p: __list_const_iterator<tuple_string_CopyableAny>,
    ) -> __list_iterator<tuple_string_CopyableAny> {
        rt::check!(__Cr_op_ne_T_T_7f2bb::<tuple_string_CopyableAny>(__p, __list_const_iterator::<tuple_string_CopyableAny>::__Cr_new_T_0113b(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1412: libc++ Hardening assertion __p != end() failed: list::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let n = __p.__ptr_;
        let r = (*n).__next_;
        __list_imp_0235::__unlink_nodes(n, n);
        (*this).base.__size_ = (*this).base.__size_.wrapping_sub(1);
        __list_imp_0235::__delete_node___list_node_df83_ptr(
            this as *mut __list_imp_0235,
            __list_node_base::<tuple_string_CopyableAny>::__as_node(n),
        );
        __list_iterator::<tuple_string_CopyableAny>::new(r)
    }
}

impl rt::Destroy for list_ff33 {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_ff33) { list_ff33::__Cr_dtor_abdb5(this) }
}

impl rt::Destroy for list_98dd {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_98dd) { list_98dd::__Cr_dtor_abdb5(this) }
}

impl rt::Destroy for list_c7b7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_c7b7) { list_c7b7::__Cr_dtor_9e5d6(this) }
}

impl list_c7b7 {
    #[inline]
    pub unsafe fn __Cr_dtor_9e5d6(this: *mut Self) { __list_imp_a91d::__Cr_dtor_863be(this as *mut __list_imp_a91d); }

    pub unsafe fn ctor_list_c7b7_ref(this: *mut Self, __c: *const Self) {
        __list_imp_a91d::ctor_T(
            this as *mut __list_imp_a91d,
            allocator_traits_f1b3::select_on_container_copy_construction(allocator::<__list_node<tuple_d73d>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }),
        );
        let mut i = Self::begin_const(__c);
        let e = Self::end_const(__c);
        while __Cr_op_ne_T_T_7f2bb::<tuple_d73d>(i, e) {
            Self::__Cr_push_back_tuple_d73d_ref_489c9(this, i.op_deref());
            __list_const_iterator::<tuple_d73d>::op_inc(&raw mut i);
        }
    }

    pub unsafe fn __Cr_push_back_tuple_d73d_ref_489c9(this: *mut Self, __x: *const tuple_d73d) {
        let node = __list_imp_a91d::__create_node_2a02(
            this as *mut __list_imp_a91d,
            /* prev = */ std::ptr::null_mut::<__list_node_base<tuple_d73d>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<tuple_d73d>>(),
            __x,
        );
        let nl = __list_node::<tuple_d73d>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }

    pub unsafe fn __Cr_push_back_tuple_d73d_ref_b6a3e(this: *mut Self, __x: *mut tuple_d73d) {
        let node = __list_imp_a91d::__create_node_aeb8(
            this as *mut __list_imp_a91d,
            /* prev = */ std::ptr::null_mut::<__list_node_base<tuple_d73d>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<tuple_d73d>>(),
            __x,
        );
        let nl = __list_node::<tuple_d73d>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }

    pub unsafe fn insert___list_const_iterator_f75f(
        this: *mut Self,
        __p: __list_const_iterator<tuple_d73d>,
        __x: *mut tuple_d73d,
    ) -> __list_iterator<tuple_d73d> {
        let node = __list_imp_a91d::__create_node_aeb8(
            this as *mut __list_imp_a91d,
            /* prev = */ std::ptr::null_mut::<__list_node_base<tuple_d73d>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<tuple_d73d>>(),
            __x,
        );
        let nl = __list_node::<tuple_d73d>::__as_link(node);
        Self::__link_nodes(__p.__ptr_, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_iterator::<tuple_d73d>::new(nl)
    }

    pub unsafe fn erase___list_const_iterator_f75f(
        this: *mut Self,
        __p: __list_const_iterator<tuple_d73d>,
    ) -> __list_iterator<tuple_d73d> {
        rt::check!(__Cr_op_ne_T_T_7f2bb::<tuple_d73d>(__p, __list_const_iterator::<tuple_d73d>::__Cr_new_T_0113b(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1412: libc++ Hardening assertion __p != end() failed: list::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let n = __p.__ptr_;
        let r = (*n).__next_;
        __list_imp_a91d::__unlink_nodes(n, n);
        (*this).base.__size_ = (*this).base.__size_.wrapping_sub(1);
        __list_imp_a91d::__delete_node___list_node_ff9f_ptr(
            this as *mut __list_imp_a91d,
            __list_node_base::<tuple_d73d>::__as_node(n),
        );
        __list_iterator::<tuple_d73d>::new(r)
    }
}

impl rt::Destroy for list_c801 {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_c801) { list_c801::__Cr_dtor_abdb5(this) }
}

impl rt::Destroy for list_tuple_u8_ElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_tuple_u8_ElementOfImplCorpusType) {
        list_tuple_u8_ElementOfImplCorpusType::__Cr_dtor_abdb5(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_24c3 {
    pub base: __list_imp_66a8,
}

impl rt::Destroy for list_24c3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_24c3) { list_24c3::dtor(this) }
}

impl list_24c3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __list_imp_66a8::dtor(this as *mut __list_imp_66a8); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) { __list_imp_66a8::ctor(this as *mut __list_imp_66a8); }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).base.__size_ }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __list_imp_66a8::empty(this as *const __list_imp_66a8) }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator<variant_37e9> {
        __list_imp_66a8::begin(this as *mut __list_imp_66a8)
    }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __list_const_iterator<variant_37e9> {
        __list_imp_66a8::begin_const(this as *const __list_imp_66a8)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator<variant_37e9> {
        __list_imp_66a8::end(this as *mut __list_imp_66a8)
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __list_const_iterator<variant_37e9> {
        __list_imp_66a8::end_const(this as *const __list_imp_66a8)
    }

    /// Link in nodes [__f, __l] just prior to __p
    #[inline]
    pub unsafe fn __link_nodes(
        __p: *mut __list_node_base<variant_37e9>,
        __f: *mut __list_node_base<variant_37e9>,
        __l: *mut __list_node_base<variant_37e9>,
    ) {
        (*(*__p).__prev_).__next_ = __f;
        (*__f).__prev_ = (*__p).__prev_;
        (*__p).__prev_ = __l;
        (*__l).__next_ = __p;
    }

    /// Link in nodes [__f, __l] at the back of the list
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base<variant_37e9>,
        __l: *mut __list_node_base<variant_37e9>,
    ) {
        (*__l).__next_ = __list_imp_66a8::__end_as_link(this as *const __list_imp_66a8);
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }

    pub unsafe fn __Cr_ctor_list_24c3_ref_889f8(this: *mut Self, __c: *const Self) {
        __list_imp_66a8::ctor_allocator_514c_ref(
            this as *mut __list_imp_66a8,
            allocator_traits_8403::select_on_container_copy_construction(allocator::<__list_node<variant_37e9>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }),
        );
        let mut i = Self::begin_const(__c);
        let e = Self::end_const(__c);
        while __Cr_op_ne_T_T_7f2bb::<variant_37e9>(i, e) {
            Self::__Cr_push_back_variant_37e9_ref_87459(this, i.op_deref());
            __list_const_iterator::<variant_37e9>::op_inc(&raw mut i);
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_list_24c3_ref_6e85b(this: *mut Self, __c: *mut Self) {
        __list_imp_66a8::ctor_allocator_514c_ref(
            this as *mut __list_imp_66a8,
            *(&raw mut (*__c).base.__end_ as *mut allocator<__list_node<variant_37e9>>),
        );
        Self::splice(this, __list_const_iterator::<variant_37e9>::__Cr_new_T_0113b(Self::end(this)), __c);
    }

    pub unsafe fn __Cr_push_back_variant_37e9_ref_87459(this: *mut Self, __x: *const variant_37e9) {
        let node = __list_imp_66a8::__create_node_96eb(
            this as *mut __list_imp_66a8,
            /* prev = */ std::ptr::null_mut::<__list_node_base<variant_37e9>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<variant_37e9>>(),
            __x,
        );
        let nl = __list_node::<variant_37e9>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }

    pub unsafe fn __Cr_push_back_variant_37e9_ref_42c35(this: *mut Self, __x: *mut variant_37e9) {
        let node = __list_imp_66a8::__create_node_8f5f(
            this as *mut __list_imp_66a8,
            /* prev = */ std::ptr::null_mut::<__list_node_base<variant_37e9>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<variant_37e9>>(),
            __x,
        );
        let nl = __list_node::<variant_37e9>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }

    pub unsafe fn insert(
        this: *mut Self,
        __p: __list_const_iterator<variant_37e9>,
        __x: *mut variant_37e9,
    ) -> __list_iterator<variant_37e9> {
        let node = __list_imp_66a8::__create_node_8f5f(
            this as *mut __list_imp_66a8,
            /* prev = */ std::ptr::null_mut::<__list_node_base<variant_37e9>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<variant_37e9>>(),
            __x,
        );
        let nl = __list_node::<variant_37e9>::__as_link(node);
        Self::__link_nodes(__p.__ptr_, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_iterator::<variant_37e9>::new(nl)
    }

    pub unsafe fn erase(this: *mut Self, __p: __list_const_iterator<variant_37e9>) -> __list_iterator<variant_37e9> {
        rt::check!(__Cr_op_ne_T_T_7f2bb::<variant_37e9>(__p, __list_const_iterator::<variant_37e9>::__Cr_new_T_0113b(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1412: libc++ Hardening assertion __p != end() failed: list::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let n = __p.__ptr_;
        let r = (*n).__next_;
        __list_imp_66a8::__unlink_nodes(n, n);
        (*this).base.__size_ = (*this).base.__size_.wrapping_sub(1);
        __list_imp_66a8::__delete_node(this as *mut __list_imp_66a8, __list_node_base::<variant_37e9>::__as_node(n));
        __list_iterator::<variant_37e9>::new(r)
    }

    pub unsafe fn splice(this: *mut Self, __p: __list_const_iterator<variant_37e9>, __c: *mut Self) {
        rt::check!(this != __c, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1500: libc++ Hardening assertion this != std::addressof(__c) failed: list::splice(iterator, list) called with this == &list\n".as_ptr()));
        if !Self::empty(__c) {
            let f = (*__c).base.__end_.__next_;
            let l = (*__c).base.__end_.__prev_;
            __list_imp_66a8::__unlink_nodes(f, l);
            Self::__link_nodes(__p.__ptr_, f, l);
            (*this).base.__size_ = (*this).base.__size_.wrapping_add((*__c).base.__size_);
            (*__c).base.__size_ = 0;
        }
    }
}

impl rt::Destroy for __Cr_list_f801f<usize, StrongRootAllocator_usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_list_f801f<usize, StrongRootAllocator_usize>) {
        __Cr_list_f801f::<usize, StrongRootAllocator_usize>::__Cr_dtor_c114e(this)
    }
}

impl __Cr_list_f801f<usize, StrongRootAllocator_usize> {
    #[inline]
    pub unsafe fn __Cr_dtor_c114e(this: *mut Self) {
        __Cr___list_imp_4eb0f::<usize, StrongRootAllocator_usize>::__Cr_dtor_44f16(
            this as *mut __Cr___list_imp_4eb0f<usize, StrongRootAllocator_usize>,
        );
    }

    #[inline]
    pub unsafe fn ctor_StrongRootAllocator_usize_ref(this: *mut Self, __a: *const StrongRootAllocator_usize) {
        __Cr___list_imp_4eb0f::<usize, StrongRootAllocator_usize>::ctor_StrongRootAllocator_usize_ref(
            this as *mut __Cr___list_imp_4eb0f<usize, StrongRootAllocator_usize>,
            __a,
        );
    }

    pub unsafe fn push_back_usize_ref(this: *mut Self, __x: *mut usize) {
        let node = __Cr___list_imp_4eb0f::<usize, StrongRootAllocator_usize>::__create_node_usize(
            this as *mut __Cr___list_imp_4eb0f<usize, StrongRootAllocator_usize>,
            /* prev = */ std::ptr::null_mut::<__list_node_base<usize>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<usize>>(),
            __x,
        );
        let nl = __list_node::<usize>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl rt::Destroy for list_JumpTablePatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_JumpTablePatcher) { list_JumpTablePatcher::__Cr_dtor_5942b(this) }
}

impl list_JumpTablePatcher {
    #[inline]
    pub unsafe fn __Cr_dtor_5942b(this: *mut Self) {
        __list_imp_JumpTablePatcher_cbab::__Cr_dtor_edaf5(this as *mut __list_imp_JumpTablePatcher_cbab);
    }

    pub unsafe fn emplace_back_Isolate_ptr_7b2c(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut usize,
        __args_3: *mut i32,
        __args_4: *mut usize,
        __args_5: *mut usize,
        __args_6: *mut *mut Mutex,
    ) -> *mut JumpTablePatcher {
        let node = __list_imp_JumpTablePatcher_cbab::__create_node_Isolate_ptr_a89d(
            this as *mut __list_imp_JumpTablePatcher_cbab,
            /* prev = */ std::ptr::null_mut::<__list_node_base<JumpTablePatcher>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<JumpTablePatcher>>(),
            __args,
            __args_2,
            __args_3,
            __args_4,
            __args_5,
            __args_6,
        );
        let nl = __list_node::<JumpTablePatcher>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_node::<JumpTablePatcher>::__get_value(node)
    }
}

impl rt::Destroy for list_JumpTableRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_JumpTableRunner) { list_JumpTableRunner::__Cr_dtor_3b113(this) }
}

impl list_JumpTableRunner {
    #[inline]
    pub unsafe fn __Cr_dtor_3b113(this: *mut Self) {
        __list_imp_JumpTableRunner_d294::__Cr_dtor_83fb9(this as *mut __list_imp_JumpTableRunner_d294);
    }

    pub unsafe fn emplace_back_Isolate_ptr_usize_i32_ref(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut usize,
        __args_3: *mut i32,
    ) -> *mut JumpTableRunner {
        let node = __list_imp_JumpTableRunner_d294::__create_node_Isolate_ptr_usize_i32_ref(
            this as *mut __list_imp_JumpTableRunner_d294,
            /* prev = */ std::ptr::null_mut::<__list_node_base<JumpTableRunner>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<JumpTableRunner>>(),
            __args,
            __args_2,
            __args_3,
        );
        let nl = __list_node::<JumpTableRunner>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_node::<JumpTableRunner>::__get_value(node)
    }
}

impl rt::Destroy for list_ThreadWithNewIsolate {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_ThreadWithNewIsolate) { list_ThreadWithNewIsolate::__Cr_dtor_65686(this) }
}

impl list_ThreadWithNewIsolate {
    #[inline]
    pub unsafe fn __Cr_dtor_65686(this: *mut Self) { __list_imp_6d90::__Cr_dtor_fb837(this as *mut __list_imp_6d90); }

    pub unsafe fn __Cr_emplace_back_Lambda_Lambda_ref_1357_9582a(
        this: *mut Self,
        __args: *mut WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_298,
    ) -> *mut ThreadWithNewIsolate {
        let node = __list_imp_6d90::__Cr___create_node_Lambda___list_node_base_ThreadWithNewIsolate_void_ptr__b6e66(
            this as *mut __list_imp_6d90,
            /* prev = */ std::ptr::null_mut::<__list_node_base<ThreadWithNewIsolate>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<ThreadWithNewIsolate>>(),
            __args,
        );
        let nl = __list_node::<ThreadWithNewIsolate>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_node::<ThreadWithNewIsolate>::__get_value(node)
    }

    pub unsafe fn __Cr_emplace_back_Lambda_Lambda_ref_1357_7e942(
        this: *mut Self,
        __args: *mut WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_308,
    ) -> *mut ThreadWithNewIsolate {
        let node = __list_imp_6d90::__Cr___create_node_Lambda___list_node_base_ThreadWithNewIsolate_void_ptr__a3602(
            this as *mut __list_imp_6d90,
            /* prev = */ std::ptr::null_mut::<__list_node_base<ThreadWithNewIsolate>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<ThreadWithNewIsolate>>(),
            __args,
        );
        let nl = __list_node::<ThreadWithNewIsolate>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_node::<ThreadWithNewIsolate>::__get_value(node)
    }
}

impl list_d9b3 {
    #[inline]
    pub unsafe fn back_const(this: *const Self) -> *const unique_ptr_BasicBlockProfilerData {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"list:840: libc++ Hardening assertion !empty() failed: list::back called on empty list\n".as_ptr()
            )
        );
        __list_node::<unique_ptr_BasicBlockProfilerData>::__get_value(__list_node_base::<
            unique_ptr_BasicBlockProfilerData,
        >::__as_node((*this).base.__end_.__prev_))
    }
}

impl list_ElementOfImplCorpusType {
    pub unsafe fn ctor_list_ElementOfImplCorpusType_ref(this: *mut Self, __c: *const Self) {
        __list_imp_e803::ctor_T(
            this as *mut __list_imp_e803,
            allocator_traits_5ed0::select_on_container_copy_construction(allocator::<__list_node<usize>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }),
        );
        let mut i = Self::begin_const(__c);
        let e = Self::end_const(__c);
        while __Cr_op_ne_T_T_7f2bb::<ElementOfImplCorpusType>(i, e) {
            Self::__Cr_push_back_ElementOfImplCorpusType_ref_9c3bb(this, i.op_deref());
            __list_const_iterator::<ElementOfImplCorpusType>::op_inc(&raw mut i);
        }
    }

    pub unsafe fn __Cr_push_back_ElementOfImplCorpusType_ref_9c3bb(
        this: *mut Self,
        __x: *const ElementOfImplCorpusType,
    ) {
        let node = __list_imp_e803::__create_node_ElementOfImplCorpusType_ref(
            this as *mut __list_imp_e803,
            /* prev = */ std::ptr::null_mut::<__list_node_base<usize>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<usize>>(),
            __x,
        );
        let nl = __list_node::<usize>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }

    pub unsafe fn __Cr_push_back_ElementOfImplCorpusType_ref_12e5c(this: *mut Self, __x: *mut ElementOfImplCorpusType) {
        let node = __list_imp_e803::__create_node_ElementOfImplCorpusType(
            this as *mut __list_imp_e803,
            /* prev = */ std::ptr::null_mut::<__list_node_base<usize>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<usize>>(),
            __x,
        );
        let nl = __list_node::<usize>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }

    pub unsafe fn insert___list_const_iterator_ElementOfImplCorpusType_void_ptr(
        this: *mut Self,
        __p: __list_const_iterator<ElementOfImplCorpusType>,
        __x: *mut ElementOfImplCorpusType,
    ) -> __list_iterator<ElementOfImplCorpusType> {
        let node = __list_imp_e803::__create_node_ElementOfImplCorpusType(
            this as *mut __list_imp_e803,
            /* prev = */ std::ptr::null_mut::<__list_node_base<usize>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<usize>>(),
            __x,
        );
        let nl = __list_node::<usize>::__as_link(node);
        Self::__link_nodes(__p.__ptr_, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_iterator::<ElementOfImplCorpusType>::new(nl)
    }
}

impl list_i32 {
    pub unsafe fn ctor_list_i32_ref(this: *mut Self, __c: *const Self) {
        __list_imp_i32_allocator_i32::ctor_T(
            this as *mut __list_imp_i32_allocator_i32,
            allocator_traits_02c3::select_on_container_copy_construction(allocator::<__list_node<i32>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }),
        );
        let mut i = Self::begin_const(__c);
        let e = Self::end_const(__c);
        while __Cr_op_ne_T_T_7f2bb::<i32>(i, e) {
            Self::__Cr_push_back_i32_ref_ba7f4(this, i.op_deref());
            __list_const_iterator::<i32>::op_inc(&raw mut i);
        }
    }

    pub unsafe fn __Cr_push_back_i32_ref_ba7f4(this: *mut Self, __x: *const i32) {
        let node = __list_imp_i32_allocator_i32::__create_node_i32_ref(
            this as *mut __list_imp_i32_allocator_i32,
            /* prev = */ std::ptr::null_mut::<__list_node_base<i32>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<i32>>(),
            __x,
        );
        let nl = __list_node::<i32>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }

    pub unsafe fn __Cr_push_back_i32_ref_5a43b(this: *mut Self, __x: *mut i32) {
        let node = __list_imp_i32_allocator_i32::__create_node_i32(
            this as *mut __list_imp_i32_allocator_i32,
            /* prev = */ std::ptr::null_mut::<__list_node_base<i32>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<i32>>(),
            __x,
        );
        let nl = __list_node::<i32>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }

    pub unsafe fn insert___list_const_iterator_i32_void_ptr(
        this: *mut Self,
        __p: __list_const_iterator<i32>,
        __x: *mut i32,
    ) -> __list_iterator<i32> {
        let node = __list_imp_i32_allocator_i32::__create_node_i32(
            this as *mut __list_imp_i32_allocator_i32,
            /* prev = */ std::ptr::null_mut::<__list_node_base<i32>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<i32>>(),
            __x,
        );
        let nl = __list_node::<i32>::__as_link(node);
        Self::__link_nodes(__p.__ptr_, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_iterator::<i32>::new(nl)
    }
}

impl list_i32_ZoneIntAllocator {
    pub unsafe fn __Cr_push_back_i32_ref_a7d40(this: *mut Self, __x: *const i32) {
        let node = __list_imp_i32_ZoneIntAllocator::__Cr___create_node_i32_ref___list_node_base_i32_void_ptr_ptr___list_node_b_6496a(this as *mut __list_imp_i32_ZoneIntAllocator, /* prev = */ std::ptr::null_mut::<__list_node_base<i32>>(), /* next = */ std::ptr::null_mut::<__list_node_base<i32>>(), __x);
        let nl = __list_node::<i32>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}
