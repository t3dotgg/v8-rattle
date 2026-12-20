//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector.h

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::include::v8_context::Context;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_message::Message;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_primitive::String_;
use crate::include::v8_promise::Promise;
use crate::include::v8_script::Module;
use crate::include::v8_value::Value;
use crate::lib::__hash_table::{__hash_iterator, __hash_node_53bb};
use crate::lib::__iterator::wrap_iter::{__Cr_op_sub_T_T_218_d2053, __wrap_iter, op_eq_194};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::unique_ptr::unique_ptr_SerializationData;
use crate::lib::__split_buffer::{
    __Cr___split_buffer_03b59, __split_buffer_size_layout_5f7f, __split_buffer_size_layout_7a5a,
    __split_buffer_size_layout_89b6, __split_buffer_size_layout_a3cf, __split_buffer_size_layout_d764,
    __split_buffer_size_layout_fe78,
};
use crate::lib::__utility::exception_guard::{__Cr___make_exception_guard_T_135_366b1, __exception_guard_noexceptions};
use crate::lib::__utility::pair::pair_Global_String__Global_Module;
use crate::lib::__vector::layout::{
    __vector_layout_7820, __vector_layout_BundlePart_allocator_BundlePart, __vector_layout_ExecutionItem_c1da,
    __vector_layout_Realm_allocator_Realm, __vector_layout_e631, __vector_layout_f39e, __vector_layout_fd03,
    __vector_layout_string_allocator_string,
};
use crate::lib::__vector::vector::{
    vector_3df2, vector_3df2___destroy_vector, vector_85a0, vector_85a0___destroy_vector, vector_BundlePart,
    vector_BundlePart___destroy_vector, vector_ExecutionItem, vector_ExecutionItem___destroy_vector, vector_Realm,
    vector_Realm___destroy_vector, vector_pair_string_Counter_ptr,
    vector_pair_string_Counter_ptr__ConstructTransaction, vector_pair_string_Counter_ptr___destroy_vector,
    vector_shared_ptr_BackingStore__ConstructTransaction, vector_string, vector_unique_ptr_SerializationData,
    vector_unique_ptr_SerializationData___destroy_vector,
};
use crate::lib::string::string;
use crate::lib::tuple::tuple_Global_Promise_67ea;
use crate::lib::unordered_map::__hash_map_iterator;
use crate::src::d8::copies::lib::__algorithm::move_::{move__48b1, move__e74a};
use crate::src::d8::copies::lib::__iterator::distance::distance_81b2;
use crate::src::d8::copies::lib::__memory::uninitialized_algorithms::__uninitialized_allocator_copy_49dd;
use crate::src::d8::d8::{BundlePart, Realm, TryExecuteBundle_ExecutionItem};

impl rt::Destroy for vector_ExecutionItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ExecutionItem) { vector_ExecutionItem::__Cr_dtor_b8903(this) }
}

impl rt::Destroy for vector_pair_string_Counter_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_string_Counter_ptr) {
        vector_pair_string_Counter_ptr::__Cr_dtor_b8547(this)
    }
}

impl rt::Destroy for vector_BundlePart {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_BundlePart) { vector_BundlePart::__Cr_dtor_e0e55(this) }
}

impl vector_pair_string_Counter_ptr {
    #[inline]
    pub unsafe fn ctor_b528(
        this: *mut Self,
        __first: __hash_map_iterator<__hash_iterator<*mut __hash_node_53bb>>,
        __last: __hash_map_iterator<__hash_iterator<*mut __hash_node_53bb>>,
    ) {
        (*this).__layout_ = __vector_layout_f39e::new();
        let n = distance_81b2(__first, __last) as usize;
        Self::__init_with_size_a32b(this, __first, __last, n);
    }

    #[inline]
    pub unsafe fn __init_with_size_a32b(
        this: *mut Self,
        __first: __hash_map_iterator<__hash_iterator<*mut __hash_node_53bb>>,
        __last: __hash_map_iterator<__hash_iterator<*mut __hash_node_53bb>>,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_pair_string_Counter_ptr___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_pair_string_Counter_ptr___destroy_vector>(
            &raw mut guard,
            vector_pair_string_Counter_ptr___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_5e2f(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_pair_string_Counter_ptr___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __construct_at_end_5e2f(
        this: *mut Self,
        __first: __hash_map_iterator<__hash_iterator<*mut __hash_node_53bb>>,
        __last: __hash_map_iterator<__hash_iterator<*mut __hash_node_53bb>>,
        __n: usize,
    ) {
        let mut tx = vector_pair_string_Counter_ptr__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let ___tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_49dd(
            __vector_layout_f39e::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl vector_ExecutionItem___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_e2a23(this: *mut Self) {
        if !__vector_layout_ExecutionItem_c1da::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_ExecutionItem::__Cr_clear_cddba((*this).__vec_);
            allocator_traits::<allocator<TryExecuteBundle_ExecutionItem>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_ExecutionItem_c1da::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_ExecutionItem_c1da::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_ExecutionItem::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_85a0___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_f9ccc(this: *mut Self) {
        if !__vector_layout_fd03::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_85a0::__Cr_clear_b3abf((*this).__vec_);
            allocator_traits::<allocator<pair_Global_String__Global_Module>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_fd03::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_fd03::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_85a0::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_3df2___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_681a3(this: *mut Self) {
        if !__vector_layout_e631::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_3df2::__Cr_clear_08a48((*this).__vec_);
            allocator_traits::<allocator<tuple_Global_Promise_67ea>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_e631::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_e631::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_3df2::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_SerializationData___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_23542(this: *mut Self) {
        if !__vector_layout_7820::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_SerializationData::__Cr_clear_a10ae((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_SerializationData>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_7820::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_7820::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_SerializationData::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_BundlePart___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_1ab61(this: *mut Self) {
        if !__vector_layout_BundlePart_allocator_BundlePart::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null()
        {
            vector_BundlePart::__Cr_clear_e6e97((*this).__vec_);
            allocator_traits::<allocator<BundlePart>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_BundlePart_allocator_BundlePart::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_BundlePart_allocator_BundlePart::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_BundlePart::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_Realm___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_63638(this: *mut Self) {
        if !__vector_layout_Realm_allocator_Realm::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_Realm::__Cr_clear_3b936((*this).__vec_);
            allocator_traits::<allocator<Realm>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_Realm_allocator_Realm::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_Realm_allocator_Realm::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_Realm::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_ExecutionItem {
    #[inline]
    pub unsafe fn __Cr_dtor_b8903(this: *mut Self) {
        vector_ExecutionItem___destroy_vector::__Cr_call_e2a23(&mut vector_ExecutionItem___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn push_back_ExecutionItem_ref(this: *mut Self, __x: *mut TryExecuteBundle_ExecutionItem) {
        Self::emplace_back_ExecutionItem(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_cddba(this: *mut Self) {
        Self::__base_destruct_at_end_ExecutionItem_ptr(
            this,
            __vector_layout_ExecutionItem_c1da::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_ExecutionItem_ptr(
        this: *mut Self,
        __new_last: *mut TryExecuteBundle_ExecutionItem,
    ) {
        let mut soon_to_be_end = __vector_layout_ExecutionItem_c1da::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<TryExecuteBundle_ExecutionItem>>::destroy_ExecutionItem_0(
                *__vector_layout_ExecutionItem_c1da::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_ExecutionItem_c1da::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ExecutionItem(
        this: *mut Self,
        __args: *mut TryExecuteBundle_ExecutionItem,
    ) -> *mut TryExecuteBundle_ExecutionItem {
        rt::local!(v, __Cr___split_buffer_03b59<TryExecuteBundle_ExecutionItem>);
        __Cr___split_buffer_03b59::<TryExecuteBundle_ExecutionItem>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_ExecutionItem_c1da::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_5f7f::end(v as *mut __split_buffer_size_layout_5f7f);
        allocator_traits::<allocator<TryExecuteBundle_ExecutionItem>>::construct_ExecutionItem_ExecutionItem_0(
            *__vector_layout_ExecutionItem_c1da::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_5f7f::__set_sentinel(v as *mut __split_buffer_size_layout_5f7f, end);
        __vector_layout_ExecutionItem_c1da::__relocate___split_buffer_ExecutionItem_a971_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_ExecutionItem(
        this: *mut Self,
        __args: *mut TryExecuteBundle_ExecutionItem,
    ) -> *mut TryExecuteBundle_ExecutionItem {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<TryExecuteBundle_ExecutionItem>>::construct_ExecutionItem_ExecutionItem_0(
                *__vector_layout_ExecutionItem_c1da::__alloc(&raw mut (*this).__layout_),
                __vector_layout_ExecutionItem_c1da::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_ExecutionItem_c1da::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_ExecutionItem(this, __args);
        }
        __vector_layout_ExecutionItem_c1da::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_85a0 {
    #[inline]
    pub unsafe fn __Cr_dtor_a1d01(this: *mut Self) {
        vector_85a0___destroy_vector::__Cr_call_f9ccc(&mut vector_85a0___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_b3abf(this: *mut Self) {
        Self::__base_destruct_at_end_pair_Global_String__Global_Module_ptr(
            this,
            __vector_layout_fd03::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_pair_Global_String__Global_Module_ptr(
        this: *mut Self,
        __new_last: *mut pair_Global_String__Global_Module,
    ) {
        let mut soon_to_be_end = __vector_layout_fd03::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<pair_Global_String__Global_Module>>::destroy_f15a(
                *__vector_layout_fd03::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_fd03::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Global_String__Global_Module(
        this: *mut Self,
        __args: *mut Global<String_>,
        __args_2: *mut Global<Module>,
    ) -> *mut pair_Global_String__Global_Module {
        rt::local!(v, __Cr___split_buffer_03b59<pair_Global_String__Global_Module>);
        __Cr___split_buffer_03b59::<pair_Global_String__Global_Module>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_fd03::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_89b6::end(v as *mut __split_buffer_size_layout_89b6);
        allocator_traits::<allocator<pair_Global_String__Global_Module>>::construct_fde1(
            *__vector_layout_fd03::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_89b6::__set_sentinel(v as *mut __split_buffer_size_layout_89b6, end);
        __vector_layout_fd03::__relocate___split_buffer_73f6_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Global_String__Global_Module(
        this: *mut Self,
        __args: *mut Global<String_>,
        __args_2: *mut Global<Module>,
    ) -> *mut pair_Global_String__Global_Module {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<pair_Global_String__Global_Module>>::construct_fde1(
                *__vector_layout_fd03::__alloc(&raw mut (*this).__layout_),
                __vector_layout_fd03::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
            );
            __vector_layout_fd03::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Global_String__Global_Module(this, __args, __args_2);
        }
        __vector_layout_fd03::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_3df2 {
    #[inline]
    pub unsafe fn __Cr_dtor_91bca(this: *mut Self) {
        vector_3df2___destroy_vector::__Cr_call_681a3(&mut vector_3df2___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_08a48(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_Global_Promise_67ea_ptr(
            this,
            __vector_layout_e631::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_Global_Promise_67ea_ptr(
        this: *mut Self,
        __new_last: *mut tuple_Global_Promise_67ea,
    ) {
        Self::__base_destruct_at_end_tuple_Global_Promise_67ea_ptr(this, __new_last);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_Global_Promise_67ea_ptr(
        this: *mut Self,
        __new_last: *mut tuple_Global_Promise_67ea,
    ) {
        let mut soon_to_be_end = __vector_layout_e631::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<tuple_Global_Promise_67ea>>::destroy_02e5(
                *__vector_layout_e631::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_e631::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Global_Promise_3303(
        this: *mut Self,
        __args: *mut Global<Promise>,
        __args_2: *mut Global<Message>,
        __args_3: *mut Global<Value>,
    ) -> *mut tuple_Global_Promise_67ea {
        rt::local!(v, __Cr___split_buffer_03b59<tuple_Global_Promise_67ea>);
        __Cr___split_buffer_03b59::<tuple_Global_Promise_67ea>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_e631::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_7a5a::end(v as *mut __split_buffer_size_layout_7a5a);
        allocator_traits::<allocator<tuple_Global_Promise_67ea>>::construct_4045(
            *__vector_layout_e631::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout_7a5a::__set_sentinel(v as *mut __split_buffer_size_layout_7a5a, end);
        __vector_layout_e631::__relocate___split_buffer_8eb6_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Global_Promise_8a7a(
        this: *mut Self,
        __args: *mut Global<Promise>,
        __args_2: *mut Global<Message>,
        __args_3: *mut Global<Value>,
    ) -> *mut tuple_Global_Promise_67ea {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<tuple_Global_Promise_67ea>>::construct_4045(
                *__vector_layout_e631::__alloc(&raw mut (*this).__layout_),
                __vector_layout_e631::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
                __args_3,
            );
            __vector_layout_e631::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Global_Promise_3303(this, __args, __args_2, __args_3);
        }
        __vector_layout_e631::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn erase___wrap_iter_e6a0(
        this: *mut Self,
        __position: __wrap_iter<*const tuple_Global_Promise_67ea>,
    ) -> __wrap_iter<*mut tuple_Global_Promise_67ea> {
        rt::check!(!op_eq_194::<tuple_Global_Promise_67ea>(__position, Self::end(this)), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:1104: libc++ Hardening assertion __position != end() failed: vector::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let ps = __Cr_op_sub_T_T_218_d2053::<tuple_Global_Promise_67ea>(__position, Self::cbegin(this));
        let p = __vector_layout_e631::__begin_ptr(&raw mut (*this).__layout_).offset(ps);
        Self::__destruct_at_end_tuple_Global_Promise_67ea_ptr(
            this,
            move__e74a(p.add(1), __vector_layout_e631::__end_ptr(&raw mut (*this).__layout_), p),
        );
        Self::__make_iter(this, p)
    }
}

impl vector_unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn __Cr_dtor_b0027(this: *mut Self) {
        vector_unique_ptr_SerializationData___destroy_vector::__Cr_call_23542(
            &mut vector_unique_ptr_SerializationData___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_a10ae(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_SerializationData_ptr(
            this,
            __vector_layout_7820::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_SerializationData_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_SerializationData,
    ) {
        Self::__base_destruct_at_end_unique_ptr_SerializationData_ptr(this, __new_last);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_SerializationData_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_SerializationData,
    ) {
        let mut soon_to_be_end = __vector_layout_7820::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_SerializationData>>::destroy_unique_ptr_SerializationData_0(
                *__vector_layout_7820::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_7820::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn erase___wrap_iter_9936(
        this: *mut Self,
        __position: __wrap_iter<*const unique_ptr_SerializationData>,
    ) -> __wrap_iter<*mut unique_ptr_SerializationData> {
        rt::check!(!op_eq_194::<unique_ptr_SerializationData>(__position, Self::end(this)), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:1104: libc++ Hardening assertion __position != end() failed: vector::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let ps = __Cr_op_sub_T_T_218_d2053::<unique_ptr_SerializationData>(__position, Self::cbegin(this));
        let p = __vector_layout_7820::__begin_ptr(&raw mut (*this).__layout_).offset(ps);
        Self::__destruct_at_end_unique_ptr_SerializationData_ptr(
            this,
            move__48b1(p.add(1), __vector_layout_7820::__end_ptr(&raw mut (*this).__layout_), p),
        );
        Self::__make_iter(this, p)
    }
}

impl vector_BundlePart {
    #[inline]
    pub unsafe fn __Cr_dtor_e0e55(this: *mut Self) {
        vector_BundlePart___destroy_vector::__Cr_call_1ab61(&mut vector_BundlePart___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn push_back_BundlePart_ref(this: *mut Self, __x: *mut BundlePart) {
        Self::emplace_back_BundlePart(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_e6e97(this: *mut Self) {
        Self::__base_destruct_at_end_BundlePart_ptr(
            this,
            __vector_layout_BundlePart_allocator_BundlePart::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_BundlePart_ptr(this: *mut Self, __new_last: *mut BundlePart) {
        let mut soon_to_be_end = __vector_layout_BundlePart_allocator_BundlePart::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<BundlePart>>::destroy_BundlePart_0(
                *__vector_layout_BundlePart_allocator_BundlePart::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_BundlePart_allocator_BundlePart::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_BundlePart(this: *mut Self, __args: *mut BundlePart) -> *mut BundlePart {
        rt::local!(v, __Cr___split_buffer_03b59<BundlePart>);
        __Cr___split_buffer_03b59::<BundlePart>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_BundlePart_allocator_BundlePart::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_a3cf::end(v as *mut __split_buffer_size_layout_a3cf);
        allocator_traits::<allocator<BundlePart>>::construct_BundlePart_BundlePart_0(
            *__vector_layout_BundlePart_allocator_BundlePart::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_a3cf::__set_sentinel(v as *mut __split_buffer_size_layout_a3cf, end);
        __vector_layout_BundlePart_allocator_BundlePart::__relocate___split_buffer_BundlePart_8f49_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_BundlePart(this: *mut Self, __args: *mut BundlePart) -> *mut BundlePart {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<BundlePart>>::construct_BundlePart_BundlePart_0(
                *__vector_layout_BundlePart_allocator_BundlePart::__alloc(&raw mut (*this).__layout_),
                __vector_layout_BundlePart_allocator_BundlePart::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_BundlePart_allocator_BundlePart::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_BundlePart(this, __args);
        }
        __vector_layout_BundlePart_allocator_BundlePart::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_Realm {
    #[inline]
    pub unsafe fn __Cr_dtor_eb580(this: *mut Self) {
        vector_Realm___destroy_vector::__Cr_call_63638(&mut vector_Realm___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_3b936(this: *mut Self) {
        Self::__base_destruct_at_end_Realm_ptr(
            this,
            __vector_layout_Realm_allocator_Realm::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_Realm_ptr(this: *mut Self, __new_last: *mut Realm) {
        let mut soon_to_be_end = __vector_layout_Realm_allocator_Realm::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<Realm>>::destroy_Realm_0(
                *__vector_layout_Realm_allocator_Realm::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_Realm_allocator_Realm::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Isolate_ptr_ref_46ae(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *const Global<Context>,
    ) -> *mut Realm {
        rt::local!(v, __Cr___split_buffer_03b59<Realm>);
        __Cr___split_buffer_03b59::<Realm>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Realm_allocator_Realm::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_d764::end(v as *mut __split_buffer_size_layout_d764);
        allocator_traits::<allocator<Realm>>::construct_Realm_bc8c(
            *__vector_layout_Realm_allocator_Realm::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_d764::__set_sentinel(v as *mut __split_buffer_size_layout_d764, end);
        __vector_layout_Realm_allocator_Realm::__relocate___split_buffer_Realm_9483_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Isolate_ptr_ref_9c9b(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut Local<Context>,
    ) -> *mut Realm {
        rt::local!(v, __Cr___split_buffer_03b59<Realm>);
        __Cr___split_buffer_03b59::<Realm>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Realm_allocator_Realm::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_d764::end(v as *mut __split_buffer_size_layout_d764);
        allocator_traits::<allocator<Realm>>::construct_Realm_7a42(
            *__vector_layout_Realm_allocator_Realm::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
            *__args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_d764::__set_sentinel(v as *mut __split_buffer_size_layout_d764, end);
        __vector_layout_Realm_allocator_Realm::__relocate___split_buffer_Realm_9483_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Isolate_ptr_ref_72fe(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *const Global<Context>,
    ) -> *mut Realm {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Realm>>::construct_Realm_bc8c(
                *__vector_layout_Realm_allocator_Realm::__alloc(&raw mut (*this).__layout_),
                __vector_layout_Realm_allocator_Realm::__end_ptr(&raw mut (*this).__layout_),
                *__args,
                __args_2,
            );
            __vector_layout_Realm_allocator_Realm::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Isolate_ptr_ref_46ae(this, __args, __args_2);
        }
        __vector_layout_Realm_allocator_Realm::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_Isolate_ptr_ref_85c8(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut Local<Context>,
    ) -> *mut Realm {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Realm>>::construct_Realm_7a42(
                *__vector_layout_Realm_allocator_Realm::__alloc(&raw mut (*this).__layout_),
                __vector_layout_Realm_allocator_Realm::__end_ptr(&raw mut (*this).__layout_),
                *__args,
                *__args_2,
            );
            __vector_layout_Realm_allocator_Realm::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Isolate_ptr_ref_9c9b(this, __args, __args_2);
        }
        __vector_layout_Realm_allocator_Realm::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl rt::Destroy for vector_pair_string_Counter_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_string_Counter_ptr__ConstructTransaction) {
        vector_pair_string_Counter_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_shared_ptr_BackingStore__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_shared_ptr_BackingStore__ConstructTransaction) {
        vector_shared_ptr_BackingStore__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl vector_string {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_string_ref_string_ref_1057_b60db(
        this: *mut Self,
        __args: *mut string,
    ) -> *mut string {
        rt::local!(v, __Cr___split_buffer_03b59<string>);
        __Cr___split_buffer_03b59::<string>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_fe78::end(v as *mut __split_buffer_size_layout_fe78);
        allocator_traits::<allocator<string>>::__Cr_construct_string_string_ref_0_allocator_string_ref_string_ptr_string_ref_361_19ab0(*__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_), end, __args);
        end = end.add(1);
        __split_buffer_size_layout_fe78::__set_sentinel(v as *mut __split_buffer_size_layout_fe78, end);
        __vector_layout_string_allocator_string::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<string>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_string_ref_string_ref_1088_90317(
        this: *mut Self,
        __args: *mut string,
    ) -> *mut string {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<string>>::__Cr_construct_string_string_ref_0_allocator_string_ref_string_ptr_string_ref_361_19ab0(*__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_), __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_), __args);
            __vector_layout_string_allocator_string::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_string_ref_string_ref_1057_b60db(this, __args);
        }
        __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}
