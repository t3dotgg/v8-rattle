// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__hash_table

use crate::lib::__algorithm::fill_n::fill_n_T_usize_mutrtcvoid_ref_67;
use crate::lib::__functional::hash::__Cr___hash_impl_f4add;
use crate::lib::__hash_table::{
    __Cr___constrain_hash_usize_usize_de357, __Cr___is_hash_power2_usize_fbbcd, __Cr_op_eq_T_T_1717d,
    __bucket_list_deallocator_1612, __hash_const_iterator, __hash_iterator, __hash_iterator_0631, __hash_iterator_17f6,
    __hash_iterator_677f, __hash_iterator_8302, __hash_iterator___hash_node_OpIndex_void_ptr_ptr,
    __hash_iterator___hash_node_i32_void_ptr_ptr, __hash_iterator___hash_node_u32_void_ptr_ptr, __hash_iterator_c526,
    __hash_iterator_d41a, __hash_iterator_fa54, __hash_node, __hash_node_54bb, __hash_node_54df, __hash_node_5591,
    __hash_node_base, __hash_node_base_0efd, __hash_node_base_1b82, __hash_node_base_5e66, __hash_node_base_5ed9,
    __hash_node_base___hash_node_OpIndex_void_ptr_ptr, __hash_node_base___hash_node_i32_void_ptr_ptr,
    __hash_node_base___hash_node_u32_void_ptr_ptr, __hash_node_base_f396, __hash_node_base_fafc, __hash_node_base_ff68,
    __hash_node_destructor, __hash_node_string_void_ptr, __hash_table_02c7___emplace_unique_1f7a_Lambda_792,
    __hash_table_02c7___emplace_unique_1f7a_Lambda_841, __hash_table_1023,
    __hash_table_1023___emplace_unique_CanonicalTypeIndex_ref_Lambda_792,
    __hash_table_1023___emplace_unique_CanonicalTypeIndex_ref_Lambda_841, __hash_table_1c7b,
    __hash_table_1c7b___emplace_unique_pair_const_string_i32_Lambda_792,
    __hash_table_1c7b___emplace_unique_pair_const_string_i32_Lambda_841, __hash_table_29a1,
    __hash_table_29a1___emplace_unique_pair_i8_ptr_bool_Lambda_792,
    __hash_table_29a1___emplace_unique_pair_i8_ptr_bool_Lambda_841, __hash_table_44bf,
    __hash_table_44bf___emplace_unique_b656_Lambda_792, __hash_table_44bf___emplace_unique_b656_Lambda_841,
    __hash_table_4677, __hash_table_4677___emplace_unique_pair_const_usize_string_Lambda_792,
    __hash_table_4677___emplace_unique_pair_const_usize_string_Lambda_841, __hash_table_89cd,
    __hash_table_89cd___emplace_unique_pair_const_i32_i32_Lambda,
    __hash_table_89cd___emplace_unique_pair_const_i32_i32_ref_Lambda,
    __hash_table_89cd___emplace_unique_pair_i32_i32_Lambda, __hash_table_89cd___emplace_unique_pair_i32_i32_ref_Lambda,
    __hash_table_92c2, __hash_table_92c2___emplace_unique_i8_ptr_ref_mutrtcvoid_Lambda_792,
    __hash_table_92c2___emplace_unique_i8_ptr_ref_mutrtcvoid_Lambda_841, __hash_table_9907,
    __hash_table_9907___emplace_unique_string_usize_Lambda_792,
    __hash_table_9907___emplace_unique_string_usize_Lambda_841,
    __hash_table_NodeType_c645___emplace_unique_NodeType_ref_Lambda_792,
    __hash_table_NodeType_c645___emplace_unique_NodeType_ref_Lambda_841, __hash_table_OpIndex_a08c,
    __hash_table_OpIndex_a08c___emplace_unique_OpIndex_ref_Lambda_792,
    __hash_table_OpIndex_a08c___emplace_unique_OpIndex_ref_Lambda_841, __hash_table_b095,
    __hash_table_b095___emplace_unique_ee6b_Lambda_792, __hash_table_b095___emplace_unique_ee6b_Lambda_841,
    __hash_table_efee, __hash_table_efee___emplace_unique_c759_Lambda_792,
    __hash_table_efee___emplace_unique_c759_Lambda_841, __hash_table_i32_hash_i32_f592, __hash_table_string_e946,
    __hash_table_u32_hash_u32_9f31,
};
use crate::lib::__math::rounding_functions::__math_ceil_f32_c1fa4;
use crate::lib::__memory::allocator::{
    allocator, allocator_1011, allocator_5354, allocator_5c83, allocator_9476, allocator_9b15, allocator_a10f,
};
use crate::lib::__memory::allocator_traits::{allocator_traits, allocator_traits_830d};
use crate::lib::__memory::construct_at::__Cr___destroy_at_T_58_5bb27;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_0956_c0956, __Cr_unique_ptr_1e5d_31e5d, __Cr_unique_ptr_1f5f_81f5f, __Cr_unique_ptr_3c63_83c63,
    __Cr_unique_ptr_4c80_24c80, __Cr_unique_ptr_6409_76409, __Cr_unique_ptr_9516_a9516, unique_ptr_0e9e,
    unique_ptr_1310, unique_ptr_232c, unique_ptr_2781, unique_ptr_294b, unique_ptr_297a, unique_ptr_4317,
    unique_ptr_5bd6, unique_ptr_6316, unique_ptr_6590, unique_ptr_9e86, unique_ptr_b30e, unique_ptr_c200,
    unique_ptr_cc8b, unique_ptr_e2f1, unique_ptr_e36f, unique_ptr_f517, unique_ptr_ff13,
};
use crate::lib::__utility::pair::{
    pair, pair_2a48, pair_2ed6, pair_545e, pair_const_string_CachedKey, pair_const_string_bool, pair_const_string_i32,
    pair_const_string_unique_ptr_Entry, pair_const_string_usize, pair_const_usize_string,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::{__string_hash_i8_allocator_i8, basic_string};
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::lib::unordered_map::{__unordered_map_equal_i32_7bb9, __unordered_map_hasher_i32_59a3};
use crate::opaque::{
    __hash_value_type, __hash_value_type_string_CachedKey, __hash_value_type_string_bool, __hash_value_type_string_i32,
    __hash_value_type_string_unique_ptr_Entry, __hash_value_type_string_usize, __hash_value_type_usize_string,
};
use crate::src::common::globals::InlineCacheState;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::script::Script_Type;
use crate::src::wasm::value_type::CanonicalTypeIndex;
use crate::test_::unittests::copies::lib::__memory::construct_at::{
    __construct_at_1680, __construct_at_16f1, __construct_at_1a50, __construct_at_3107, __construct_at_51f5,
    __construct_at_9884, __construct_at_ba9d, __construct_at_e2c2, __construct_at_f5d9,
};
use crate::test_::unittests::copies::lib::__utility::try_key_extraction::{
    __try_key_extraction_4889, __try_key_extraction_NodeType_Lambda_4825, __try_key_extraction_OpIndex_Lambda_ce29,
    __try_key_extraction_Type_Lambda_7fe7, __try_key_extraction_i32_Lambda_11f3, __try_key_extraction_i32_Lambda_27a8,
    __try_key_extraction_i32_Lambda_969f, __try_key_extraction_i32_Lambda_Lambda_pair_i32_i32,
    __try_key_extraction_i32_Lambda_f80f, __try_key_extraction_string_Lambda_071b,
    __try_key_extraction_string_Lambda_0722, __try_key_extraction_string_Lambda_25f2,
    __try_key_extraction_string_Lambda_38de, __try_key_extraction_string_Lambda_db8c,
    __try_key_extraction_u32_Lambda_b117, __try_key_extraction_usize_Lambda_390f,
};

impl __hash_node_54df {
    #[inline]
    pub unsafe fn ctor_a9fc(this: *mut Self, __hash: usize, __na: allocator<Self>, __args: pair<i32, i32>) {
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::new_T(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash_ = __hash;
        allocator_traits::<allocator<Self>>::__Cr_construct_T_T_T_361_68acd::<i32>(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

impl __hash_node_5591 {
    #[inline]
    pub unsafe fn ctor_d317(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut i32>,
        __args_5: __Cr_tuple_ae173,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::new_T(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash_ = __hash;
        allocator_traits::<allocator<Self>>::construct_4302(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node<__hash_value_type_string_bool, pair_const_string_bool> {
    #[inline]
    pub unsafe fn ctor_017e(this: *mut Self, __hash: usize, __na: allocator_a10f, __args: *mut pair<*mut i8, bool>) {
        *(this as *mut __hash_node_base_5ed9) =
            __hash_node_base_5ed9::new_T(std::ptr::null_mut::<__hash_node_base_5ed9>());
        (*this).__hash_ = __hash;
        allocator_traits::<allocator_a10f>::construct_fde3(__na, Self::__get_value(this), __args);
    }
}

impl __hash_node<__hash_value_type_string_i32, pair_const_string_i32> {
    #[inline]
    pub unsafe fn ctor_5fc8(this: *mut Self, __hash: usize, __na: allocator_5c83, __args: *mut pair_const_string_i32) {
        *(this as *mut __hash_node_base_fafc) =
            __hash_node_base_fafc::new_T(std::ptr::null_mut::<__hash_node_base_fafc>());
        (*this).__hash_ = __hash;
        allocator_traits::<allocator_5c83>::__Cr_construct_T_T_T_361_bc783::<i32>(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

impl __hash_node<__hash_value_type_string_unique_ptr_Entry, pair_const_string_unique_ptr_Entry> {
    #[inline]
    pub unsafe fn ctor_4619(
        this: *mut Self,
        __hash: usize,
        __na: allocator_5354,
        __args: *const i8,
        __args_4: *mut *mut rt::c_void,
    ) {
        *(this as *mut __hash_node_base_ff68) =
            __hash_node_base_ff68::new_T(std::ptr::null_mut::<__hash_node_base_ff68>());
        (*this).__hash_ = __hash;
        allocator_traits::<allocator_5354>::construct_39b6(__na, Self::__get_value(this), __args, __args_4);
    }
}

impl __hash_node<__hash_value_type_string_usize, pair_const_string_usize> {
    #[inline]
    pub unsafe fn ctor_86b6(
        this: *mut Self,
        __hash: usize,
        __na: allocator_9476,
        __args: *mut basic_string<i8>,
        __args_4: *mut usize,
    ) {
        *(this as *mut __hash_node_base_5e66) =
            __hash_node_base_5e66::new_T(std::ptr::null_mut::<__hash_node_base_5e66>());
        (*this).__hash_ = __hash;
        allocator_traits::<allocator_9476>::__Cr_construct_T_T_string_ref_T_361_59c63::<usize>(
            __na,
            Self::__get_value(this),
            __args,
            __args_4,
        );
    }
}

impl __hash_node<__hash_value_type_string_CachedKey, pair_const_string_CachedKey> {
    #[inline]
    pub unsafe fn ctor_f960(
        this: *mut Self,
        __hash: usize,
        __na: allocator_1011,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_5: __Cr_tuple_ae173,
    ) {
        *(this as *mut __hash_node_base_1b82) =
            __hash_node_base_1b82::new_T(std::ptr::null_mut::<__hash_node_base_1b82>());
        (*this).__hash_ = __hash;
        allocator_traits::<allocator_1011>::construct_6408(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node_54bb {
    #[inline]
    pub unsafe fn ctor_f0ee(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut u32>,
        __args_5: __Cr_tuple_ae173,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::new_T(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash_ = __hash;
        allocator_traits::<allocator<Self>>::construct_b990(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node<__hash_value_type_usize_string, pair_const_usize_string> {
    #[inline]
    pub unsafe fn ctor_f2c6(
        this: *mut Self,
        __hash: usize,
        __na: allocator_9b15,
        __args: *mut pair_const_usize_string,
    ) {
        *(this as *mut __hash_node_base_0efd) =
            __hash_node_base_0efd::new_T(std::ptr::null_mut::<__hash_node_base_0efd>());
        (*this).__hash_ = __hash;
        allocator_traits::<allocator_9b15>::__Cr_construct_T_T_T_361_7f4f5::<usize>(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

impl __hash_node_destructor<allocator_5354> {
    #[inline]
    pub unsafe fn call___hash_node_e83b_ptr(
        this: *mut Self,
        __p: *mut __hash_node<__hash_value_type_string_unique_ptr_Entry, pair_const_string_unique_ptr_Entry>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_5354>::destroy_3fda(*(*this).__na_, __hash_node::<__hash_value_type_string_unique_ptr_Entry, pair_const_string_unique_ptr_Entry>::__get_value(__p));
            __Cr___destroy_at_T_58_5bb27::<__hash_value_type_string_unique_ptr_Entry, pair_const_string_unique_ptr_Entry>(
                __p,
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator_5354>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor<allocator_9b15> {
    #[inline]
    pub unsafe fn call___hash_node_3016_ptr(
        this: *mut Self,
        __p: *mut __hash_node<__hash_value_type_usize_string, pair_const_usize_string>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_9b15>::__Cr_destroy_T_T_372_477a5::<usize>(
                *(*this).__na_,
                __hash_node::<__hash_value_type_usize_string, pair_const_usize_string>::__get_value(__p),
            );
            __Cr___destroy_at_T_58_5bb27::<__hash_value_type_usize_string, pair_const_usize_string>(__p);
        }
        if !__p.is_null() {
            allocator_traits::<allocator_9b15>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __hash_table_89cd {
    #[inline]
    pub unsafe fn __emplace_unique_pair_const_i32_i32_ref(this: *mut Self, __args: *const pair<i32, i32>) -> pair_2ed6 {
        __try_key_extraction_i32_Lambda_11f3(
            __hash_table_89cd___emplace_unique_pair_i32_i32_ref_Lambda { this_: this, _of: std::marker::PhantomData },
            __hash_table_89cd___emplace_unique_pair_const_i32_i32_ref_Lambda {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_pair_i32_i32_ref(this: *mut Self, __args: *const pair<i32, i32>) -> pair_2ed6 {
        __try_key_extraction_i32_Lambda_27a8(
            __hash_table_89cd___emplace_unique_pair_i32_i32_ref_Lambda { this_: this, _of: std::marker::PhantomData },
            __hash_table_89cd___emplace_unique_pair_const_i32_i32_ref_Lambda {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_pair_const_i32_i32(this: *mut Self, __args: *mut pair<i32, i32>) -> pair_2ed6 {
        __try_key_extraction_i32_Lambda_969f(
            __hash_table_89cd___emplace_unique_pair_i32_i32_Lambda { this_: this, _of: std::marker::PhantomData },
            __hash_table_89cd___emplace_unique_pair_const_i32_i32_Lambda { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_pair_i32_i32(this: *mut Self, __args: *mut pair<i32, i32>) -> pair_2ed6 {
        __try_key_extraction_i32_Lambda_Lambda_pair_i32_i32(
            __hash_table_89cd___emplace_unique_pair_i32_i32_Lambda { this_: this, _of: std::marker::PhantomData },
            __hash_table_89cd___emplace_unique_pair_const_i32_i32_Lambda { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_1f7a(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut i32>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair_2ed6 {
        __try_key_extraction_Type_Lambda_7fe7(
            __hash_table_02c7___emplace_unique_1f7a_Lambda_792 { this_: this, _of: std::marker::PhantomData },
            __hash_table_02c7___emplace_unique_1f7a_Lambda_841 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __assign_value_0981(this: *mut Self, __lhs: *mut pair<i32, i32>, __rhs: *mut pair<i32, i32>) {
        // This is technically UB, since the object was constructed as `const`.
        // Clang doesn't optimize on this currently though.
        (*__lhs).first = (*__rhs).first;
        (*__lhs).second = (*__rhs).second;
    }

    pub unsafe fn op_assign___hash_table_89cd_ref(this: *mut Self, __other: *const Self) -> *mut Self {
        if this as *const Self == __other {
            return this;
        }
        __unordered_map_hasher_i32_59a3::op_assign___unordered_map_hasher_i32_59a3_ref(
            Self::hash_function(this),
            Self::hash_function_const(__other),
        );
        __unordered_map_equal_i32_7bb9::__Cr_op_assign_T_afc63(Self::key_eq(this), Self::key_eq_const(__other));
        *Self::max_load_factor(this) = Self::max_load_factor_const(__other);
        if Self::size_const(__other) == 0 {
            Self::__Cr_clear_2d6c5(this);
            return this;
        }
        let bucket_count = Self::bucket_count(__other);
        if bucket_count != Self::bucket_count(this) {
            let bucket_list_del = unique_ptr_5bd6::get_deleter(&raw mut (*this).__bucket_list_);
            unique_ptr_5bd6::__Cr_reset_T_558_de5f9(
                &raw mut (*this).__bucket_list_,
                allocator_traits_830d::__Cr_allocate_T_usize_1ae15(
                    __bucket_list_deallocator_1612::__alloc(bucket_list_del),
                    bucket_count,
                ),
            );
            *__bucket_list_deallocator_1612::size(bucket_list_del) = bucket_count;
        }
        fill_n_T_usize_mutrtcvoid_ref_67::<__hash_value_type<i32, i32>, pair<i32, i32>>(
            unique_ptr_5bd6::__Cr_get_const_7efff(&raw const (*this).__bucket_list_),
            bucket_count,
            &std::ptr::null_mut::<rt::c_void>(),
        );
        if (*this).__first_node_.__next_.is_null() {
            Self::__copy_construct(this, (*__other).__first_node_.__next_);
            (*this).__size_ = Self::size_const(__other);
            return this;
        }
        let mut other_iter = (*__other).__first_node_.__next_;
        let mut own_iter = __hash_node_base::<*mut __hash_node_54df>::__ptr(&raw mut (*this).__first_node_);
        let next = __hash_node_base::<*mut __hash_node_54df>::__upcast((*own_iter).__next_);
        Self::__assign_value_0981(
            this,
            __hash_node_54df::__get_value(next),
            __hash_node_54df::__get_value(__hash_node_base::<*mut __hash_node_54df>::__upcast(other_iter)),
        );
        (*next).__hash_ = __hash_node_base::<*mut __hash_node_54df>::__hash(other_iter);
        let mut current_chash = __Cr___constrain_hash_usize_usize_de357(
            __hash_node_base::<*mut __hash_node_54df>::__hash((*own_iter).__next_),
            bucket_count,
        );
        *unique_ptr_5bd6::__Cr_op_index_usize_const_8e651(&raw const (*this).__bucket_list_, current_chash) = own_iter;
        other_iter = (*other_iter).__next_;
        own_iter = (*own_iter).__next_;
        // Go through the nodes of the incoming hash table and copy then into the destination hash table, reusing as many
        // existing nodes as posssible in the destination.
        while !other_iter.is_null() && !(*own_iter).__next_.is_null() {
            let next_2 = __hash_node_base::<*mut __hash_node_54df>::__upcast((*own_iter).__next_);
            Self::__assign_value_0981(
                this,
                __hash_node_54df::__get_value(next_2),
                __hash_node_54df::__get_value(__hash_node_base::<*mut __hash_node_54df>::__upcast(other_iter)),
            );
            (*next_2).__hash_ = __hash_node_base::<*mut __hash_node_54df>::__hash(other_iter);
            let new_chash = __Cr___constrain_hash_usize_usize_de357((*next_2).__hash_, bucket_count);
            if new_chash != current_chash {
                *unique_ptr_5bd6::__Cr_op_index_usize_const_8e651(&raw const (*this).__bucket_list_, new_chash) =
                    own_iter;
                current_chash = new_chash;
            }
            other_iter = (*other_iter).__next_;
            own_iter = (*own_iter).__next_;
        }
        // At this point we either have consumed the whole incoming hash table, or we don't have any more nodes to reuse in
        // the destination. Either continue with constructing new nodes, or deallocate the left over nodes.
        if !(*own_iter).__next_.is_null() {
            Self::__Cr___deallocate_node_list_T_e29d9(this, (*own_iter).__next_);
            (*own_iter).__next_ = std::ptr::null_mut::<__hash_node_base<*mut __hash_node_54df>>();
        } else {
            Self::__copy_construct_T(this, other_iter, own_iter, current_chash);
        }
        (*this).__size_ = Self::size_const(__other);
        this
    }

    pub unsafe fn __construct_node_hash_pair_i32_i32_ref(
        this: *mut Self,
        __hash: usize,
        __args: pair<i32, i32>,
    ) -> unique_ptr_b30e {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_b30e::new_T_T_176(
            allocator_traits::<allocator<__hash_node_54df>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __hash_node_destructor::<allocator<__hash_node_54df>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_16f1(unique_ptr_b30e::op_deref(&raw const h), /* hash = */ __hash, *na, __args);
        (*unique_ptr_b30e::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __hash_table_efee {
    #[inline]
    pub unsafe fn __emplace_unique_c759(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut i32>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair_545e {
        __try_key_extraction_i32_Lambda_f80f(
            __hash_table_efee___emplace_unique_c759_Lambda_792 { this_: this, _of: std::marker::PhantomData },
            __hash_table_efee___emplace_unique_c759_Lambda_841 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_hash_3066(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut __Cr_tuple_39ed7<*mut i32>,
        __args_4: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_cc8b {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_cc8b::new_T_T_176(
            allocator_traits::<allocator<__hash_node_5591>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __hash_node_destructor::<allocator<__hash_node_5591>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_3107(
            unique_ptr_cc8b::op_deref(&raw const h),
            /* hash = */ __hash,
            *na,
            *__args,
            *__args_3,
            *__args_4,
        );
        (*unique_ptr_cc8b::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __hash_table_29a1 {
    #[inline]
    pub unsafe fn __emplace_unique_pair_i8_ptr_bool(
        this: *mut Self,
        __args: *mut pair<*mut i8, bool>,
    ) -> pair<__hash_iterator_8302, bool> {
        __try_key_extraction_string_Lambda_25f2(
            __hash_table_29a1___emplace_unique_pair_i8_ptr_bool_Lambda_792 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __hash_table_29a1___emplace_unique_pair_i8_ptr_bool_Lambda_841 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    pub unsafe fn __construct_node_pair_i8_ptr_bool(
        this: *mut Self,
        __args: *mut pair<*mut i8, bool>,
    ) -> __Cr_unique_ptr_1e5d_31e5d {
        let na = Self::__node_alloc(this);
        let mut h = __Cr_unique_ptr_1e5d_31e5d::new_T_T_176(
            allocator_traits::<allocator_a10f>::__Cr_allocate_T_usize_1ae15(na, 1),
            __hash_node_destructor::<allocator_a10f>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_9884(__Cr_unique_ptr_1e5d_31e5d::op_deref(&raw const h), /* hash = */ 0, *na, __args);
        (*__Cr_unique_ptr_1e5d_31e5d::get_deleter(&raw mut h)).__value_constructed = true;
        (*__Cr_unique_ptr_1e5d_31e5d::__Cr_op_arrow_const_1ffd7(&raw const h)).__hash_ = (*Self::hash_function(this))
            .__Cr_call_T_const_32ce1(
                __hash_node::<__hash_value_type_string_bool, pair_const_string_bool>::__get_value(
                    __Cr_unique_ptr_1e5d_31e5d::__Cr_op_arrow_const_1ffd7(&raw const h),
                ),
            );
        core::mem::forget(_h);
        h
    }
}

impl __hash_table_1c7b {
    #[inline]
    pub unsafe fn __emplace_unique_pair_const_string_i32(
        this: *mut Self,
        __args: *mut pair_const_string_i32,
    ) -> pair<__hash_iterator_d41a, bool> {
        __try_key_extraction_string_Lambda_0722(
            __hash_table_1c7b___emplace_unique_pair_const_string_i32_Lambda_792 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __hash_table_1c7b___emplace_unique_pair_const_string_i32_Lambda_841 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    pub unsafe fn __construct_node_hash_pair_const_string_i32(
        this: *mut Self,
        __hash: usize,
        __args: *mut pair_const_string_i32,
    ) -> unique_ptr_6316 {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_6316::new_T_T_176(
            allocator_traits::<allocator_5c83>::__Cr_allocate_T_usize_1ae15(na, 1),
            __hash_node_destructor::<allocator_5c83>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ba9d(unique_ptr_6316::op_deref(&raw const h), /* hash = */ __hash, *na, __args);
        (*unique_ptr_6316::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __hash_table_92c2 {
    #[inline]
    pub unsafe fn __emplace_unique_i8_ptr_ref_mutrtcvoid(
        this: *mut Self,
        __args: *mut *const i8,
        __args_2: *mut *mut rt::c_void,
    ) -> pair<__hash_iterator_17f6, bool> {
        __try_key_extraction_string_Lambda_db8c(
            __hash_table_92c2___emplace_unique_i8_ptr_ref_mutrtcvoid_Lambda_792 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __hash_table_92c2___emplace_unique_i8_ptr_ref_mutrtcvoid_Lambda_841 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __deallocate_node___hash_node_e83b_ptr(
        this: *mut Self,
        __nd: *mut __hash_node<__hash_value_type_string_unique_ptr_Entry, pair_const_string_unique_ptr_Entry>,
    ) {
        let alloc_ = Self::__node_alloc(this);
        allocator_traits::<allocator_5354>::destroy_3fda(
            *alloc_,
            __hash_node::<__hash_value_type_string_unique_ptr_Entry, pair_const_string_unique_ptr_Entry>::__get_value(
                __nd,
            ),
        );
        __Cr___destroy_at_T_58_5bb27::<__hash_value_type_string_unique_ptr_Entry, pair_const_string_unique_ptr_Entry>(
            __nd,
        );
        allocator_traits::<allocator_5354>::__Cr_deallocate_T_T_usize_3a201(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list___hash_node_base_ff68_ptr(
        this: *mut Self,
        mut __np: *mut __hash_node_base_ff68,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node___hash_node_e83b_ptr(this, __hash_node_base_ff68::__upcast(__np));
            __np = next;
        }
    }

    pub unsafe fn __Cr_dtor_1f210(this: *mut Self) {
        Self::__deallocate_node_list___hash_node_base_ff68_ptr(this, (*this).__first_node_.__next_);
        __Cr_unique_ptr_9516_a9516::__Cr_dtor_22ddf(&raw mut (*this).__bucket_list_);
    }

    pub unsafe fn __construct_node_i8_ptr_ref_mutrtcvoid(
        this: *mut Self,
        __args: *mut *const i8,
        __args_2: *mut *mut rt::c_void,
    ) -> unique_ptr_4317 {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_4317::new_T_T_176(
            allocator_traits::<allocator_5354>::__Cr_allocate_T_usize_1ae15(na, 1),
            __hash_node_destructor::<allocator_5354>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_1680(unique_ptr_4317::op_deref(&raw const h), /* hash = */ 0, *na, *__args, __args_2);
        (*unique_ptr_4317::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_4317::__Cr_op_arrow_const_1ffd7(&raw const h)).__hash_ = (*Self::hash_function(this))
            .__Cr_call_T_const_32ce1(__hash_node::<
                __hash_value_type_string_unique_ptr_Entry,
                pair_const_string_unique_ptr_Entry,
            >::__get_value(unique_ptr_4317::__Cr_op_arrow_const_1ffd7(
                &raw const h,
            )));
        core::mem::forget(_h);
        h
    }
}

impl __hash_table_9907 {
    #[inline]
    pub unsafe fn __emplace_unique_string_usize(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *mut usize,
    ) -> pair<__hash_iterator_0631, bool> {
        __try_key_extraction_string_Lambda_071b(
            __hash_table_9907___emplace_unique_string_usize_Lambda_792 { this_: this, _of: std::marker::PhantomData },
            __hash_table_9907___emplace_unique_string_usize_Lambda_841 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }

    pub unsafe fn __construct_node_hash_string_usize(
        this: *mut Self,
        __hash: usize,
        __args: *mut basic_string<i8>,
        __args_3: *mut usize,
    ) -> unique_ptr_297a {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_297a::new_T_T_176(
            allocator_traits::<allocator_9476>::__Cr_allocate_T_usize_1ae15(na, 1),
            __hash_node_destructor::<allocator_9476>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_e2c2(unique_ptr_297a::op_deref(&raw const h), /* hash = */ __hash, *na, __args, __args_3);
        (*unique_ptr_297a::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __hash_table_b095 {
    #[inline]
    pub unsafe fn __emplace_unique_ee6b(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__hash_iterator_fa54, bool> {
        __try_key_extraction_string_Lambda_38de(
            __hash_table_b095___emplace_unique_ee6b_Lambda_792 { this_: this, _of: std::marker::PhantomData },
            __hash_table_b095___emplace_unique_ee6b_Lambda_841 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_hash_0733(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_4: *mut __Cr_tuple_ae173,
    ) -> __Cr_unique_ptr_4c80_24c80 {
        let na = Self::__node_alloc(this);
        let mut h = __Cr_unique_ptr_4c80_24c80::new_T_T_176(
            allocator_traits::<allocator_1011>::__Cr_allocate_T_usize_1ae15(na, 1),
            __hash_node_destructor::<allocator_1011>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_1a50(
            __Cr_unique_ptr_4c80_24c80::op_deref(&raw const h),
            /* hash = */ __hash,
            *na,
            *__args,
            *__args_3,
            *__args_4,
        );
        (*__Cr_unique_ptr_4c80_24c80::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __hash_table_44bf {
    #[inline]
    pub unsafe fn __emplace_unique_b656(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut u32>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair_2a48 {
        __try_key_extraction_u32_Lambda_b117(
            __hash_table_44bf___emplace_unique_b656_Lambda_792 { this_: this, _of: std::marker::PhantomData },
            __hash_table_44bf___emplace_unique_b656_Lambda_841 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_hash_bec2(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut __Cr_tuple_39ed7<*mut u32>,
        __args_4: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_6590 {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_6590::new_T_T_176(
            allocator_traits::<allocator<__hash_node_54bb>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __hash_node_destructor::<allocator<__hash_node_54bb>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_51f5(
            unique_ptr_6590::op_deref(&raw const h),
            /* hash = */ __hash,
            *na,
            *__args,
            *__args_3,
            *__args_4,
        );
        (*unique_ptr_6590::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __hash_table_4677 {
    #[inline]
    pub unsafe fn __emplace_unique_pair_const_usize_string(
        this: *mut Self,
        __args: *mut pair_const_usize_string,
    ) -> pair<__hash_iterator_677f, bool> {
        __try_key_extraction_usize_Lambda_390f(
            __hash_table_4677___emplace_unique_pair_const_usize_string_Lambda_792 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __hash_table_4677___emplace_unique_pair_const_usize_string_Lambda_841 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __deallocate_node___hash_node_3016_ptr(
        this: *mut Self,
        __nd: *mut __hash_node<__hash_value_type_usize_string, pair_const_usize_string>,
    ) {
        let alloc_ = Self::__node_alloc(this);
        allocator_traits::<allocator_9b15>::__Cr_destroy_T_T_372_477a5::<usize>(
            *alloc_,
            __hash_node::<__hash_value_type_usize_string, pair_const_usize_string>::__get_value(__nd),
        );
        __Cr___destroy_at_T_58_5bb27::<__hash_value_type_usize_string, pair_const_usize_string>(__nd);
        allocator_traits::<allocator_9b15>::__Cr_deallocate_T_T_usize_3a201(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list___hash_node_base_0efd_ptr(
        this: *mut Self,
        mut __np: *mut __hash_node_base_0efd,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node___hash_node_3016_ptr(this, __hash_node_base_0efd::__upcast(__np));
            __np = next;
        }
    }

    pub unsafe fn __Cr_dtor_3b7f3(this: *mut Self) {
        Self::__deallocate_node_list___hash_node_base_0efd_ptr(this, (*this).__first_node_.__next_);
        unique_ptr_1310::__Cr_dtor_22ddf(&raw mut (*this).__bucket_list_);
    }

    pub unsafe fn __construct_node_hash_pair_const_usize_string(
        this: *mut Self,
        __hash: usize,
        __args: *mut pair_const_usize_string,
    ) -> __Cr_unique_ptr_6409_76409 {
        let na = Self::__node_alloc(this);
        let mut h = __Cr_unique_ptr_6409_76409::new_T_T_176(
            allocator_traits::<allocator_9b15>::__Cr_allocate_T_usize_1ae15(na, 1),
            __hash_node_destructor::<allocator_9b15>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_f5d9(__Cr_unique_ptr_6409_76409::op_deref(&raw const h), /* hash = */ __hash, *na, __args);
        (*__Cr_unique_ptr_6409_76409::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __hash_table_OpIndex_a08c {
    #[inline]
    pub unsafe fn __emplace_unique_OpIndex_ref(
        this: *mut Self,
        __args: *const OpIndex,
    ) -> pair<__hash_iterator___hash_node_OpIndex_void_ptr_ptr, bool> {
        __try_key_extraction_OpIndex_Lambda_ce29(
            __hash_table_OpIndex_a08c___emplace_unique_OpIndex_ref_Lambda_792 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __hash_table_OpIndex_a08c___emplace_unique_OpIndex_ref_Lambda_841 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }
}

impl __hash_table_u32_hash_u32_9f31 {
    #[inline]
    pub unsafe fn __emplace_unique_NodeType_ref(
        this: *mut Self,
        __args: *const NodeType,
    ) -> pair<__hash_iterator___hash_node_u32_void_ptr_ptr, bool> {
        __try_key_extraction_NodeType_Lambda_4825(
            __hash_table_NodeType_c645___emplace_unique_NodeType_ref_Lambda_792 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __hash_table_NodeType_c645___emplace_unique_NodeType_ref_Lambda_841 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }
}

impl __hash_table_1023 {
    #[inline]
    pub unsafe fn __emplace_unique_CanonicalTypeIndex_ref(
        this: *mut Self,
        __args: *const CanonicalTypeIndex,
    ) -> pair<__hash_iterator_c526, bool> {
        __try_key_extraction_4889(
            __hash_table_1023___emplace_unique_CanonicalTypeIndex_ref_Lambda_792 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __hash_table_1023___emplace_unique_CanonicalTypeIndex_ref_Lambda_841 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }
}

impl __hash_table_89cd___emplace_unique_pair_i32_i32_ref_Lambda {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_pair_const_i32_i32_ref_const_83ca7(
        this: *const Self,
        __key: *const i32,
        __args2: *const pair<i32, i32>,
    ) -> pair_2ed6 {
        let hash = (*__hash_table_89cd::hash_function((*this).this_)).__Cr_call_i32_ref_const_0840f(*__key);
        let mut bc = __hash_table_89cd::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node_54df>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_5bd6::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node_54df>::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base::<*mut __hash_node_54df>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node_54df>::__hash(nd) == hash
                            && (*__hash_table_89cd::key_eq((*this).this_)).__Cr_call_T_T_const_69233(
                                *__hash_node_54df::__get_value(__hash_node_base::<*mut __hash_node_54df>::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_89cd::__Cr___construct_node_hash_usize_T_1855_6b505((*this).this_, hash, *__args2);
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_89cd::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_89cd::max_load_factor((*this).this_)
                {
                    __hash_table_89cd::__Cr___rehash_unique_usize_d1383(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_89cd::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_89cd::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_89cd::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_5bd6::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node_54df>::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_b30e::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base::<*mut __hash_node_54df>::__ptr(
                        unique_ptr_b30e::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node_54df>,
                    );
                    // fix up __bucket_list_
                    *unique_ptr_5bd6::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_b30e::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_5bd6::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base::<*mut __hash_node_54df>::__hash(
                                    (*unique_ptr_b30e::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node_54df>::__ptr(unique_ptr_b30e::__Cr_get_const_01239(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut __hash_node_54df>);
                    }
                } else {
                    (*unique_ptr_b30e::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_b30e::__Cr_get_const_01239(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node_54df>;
                }
                nd = unique_ptr_b30e::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node_54df>;
                // increment size
                let p_2 = __hash_table_89cd::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_2ed6::__Cr_new_T_T_155_a811d(__hash_iterator::<*mut __hash_node_54df>::new_T(nd), inserted)
    }

    #[inline]
    pub unsafe fn __Cr_call_i32_ref_pair_i32_i32_ref_const_a793f(
        this: *const Self,
        __key: *const i32,
        __args2: *const pair<i32, i32>,
    ) -> pair_2ed6 {
        let hash = (*__hash_table_89cd::hash_function((*this).this_)).__Cr_call_i32_ref_const_0840f(*__key);
        let mut bc = __hash_table_89cd::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node_54df>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_5bd6::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node_54df>::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base::<*mut __hash_node_54df>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node_54df>::__hash(nd) == hash
                            && (*__hash_table_89cd::key_eq((*this).this_)).__Cr_call_T_T_const_69233(
                                *__hash_node_54df::__get_value(__hash_node_base::<*mut __hash_node_54df>::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h = __hash_table_89cd::__construct_node_hash_pair_i32_i32_ref((*this).this_, hash, *__args2);
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_89cd::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_89cd::max_load_factor((*this).this_)
                {
                    __hash_table_89cd::__Cr___rehash_unique_usize_d1383(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_89cd::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_89cd::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_89cd::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_5bd6::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node_54df>::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_b30e::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base::<*mut __hash_node_54df>::__ptr(
                        unique_ptr_b30e::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node_54df>,
                    );
                    // fix up __bucket_list_
                    *unique_ptr_5bd6::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_b30e::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_5bd6::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base::<*mut __hash_node_54df>::__hash(
                                    (*unique_ptr_b30e::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node_54df>::__ptr(unique_ptr_b30e::__Cr_get_const_01239(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut __hash_node_54df>);
                    }
                } else {
                    (*unique_ptr_b30e::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_b30e::__Cr_get_const_01239(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node_54df>;
                }
                nd = unique_ptr_b30e::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node_54df>;
                // increment size
                let p_2 = __hash_table_89cd::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_2ed6::__Cr_new_T_T_155_a811d(__hash_iterator::<*mut __hash_node_54df>::new_T(nd), inserted)
    }
}

impl __hash_table_89cd___emplace_unique_pair_i32_i32_Lambda {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_pair_const_i32_i32_ref_const_703f7(
        this: *const Self,
        __key: *const i32,
        __args2: *mut pair<i32, i32>,
    ) -> pair_2ed6 {
        let hash = (*__hash_table_89cd::hash_function((*this).this_)).__Cr_call_i32_ref_const_0840f(*__key);
        let mut bc = __hash_table_89cd::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node_54df>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_5bd6::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node_54df>::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base::<*mut __hash_node_54df>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node_54df>::__hash(nd) == hash
                            && (*__hash_table_89cd::key_eq((*this).this_)).__Cr_call_T_T_const_69233(
                                *__hash_node_54df::__get_value(__hash_node_base::<*mut __hash_node_54df>::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_89cd::__Cr___construct_node_hash_usize_T_1855_6b505((*this).this_, hash, *__args2);
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_89cd::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_89cd::max_load_factor((*this).this_)
                {
                    __hash_table_89cd::__Cr___rehash_unique_usize_d1383(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_89cd::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_89cd::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_89cd::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_5bd6::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node_54df>::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_b30e::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base::<*mut __hash_node_54df>::__ptr(
                        unique_ptr_b30e::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node_54df>,
                    );
                    // fix up __bucket_list_
                    *unique_ptr_5bd6::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_b30e::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_5bd6::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base::<*mut __hash_node_54df>::__hash(
                                    (*unique_ptr_b30e::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node_54df>::__ptr(unique_ptr_b30e::__Cr_get_const_01239(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut __hash_node_54df>);
                    }
                } else {
                    (*unique_ptr_b30e::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_b30e::__Cr_get_const_01239(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node_54df>;
                }
                nd = unique_ptr_b30e::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node_54df>;
                // increment size
                let p_2 = __hash_table_89cd::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_2ed6::__Cr_new_T_T_155_a811d(__hash_iterator::<*mut __hash_node_54df>::new_T(nd), inserted)
    }

    #[inline]
    pub unsafe fn __Cr_call_i32_ref_pair_i32_i32_ref_const_3fc4e(
        this: *const Self,
        __key: *const i32,
        __args2: *mut pair<i32, i32>,
    ) -> pair_2ed6 {
        let hash = (*__hash_table_89cd::hash_function((*this).this_)).__Cr_call_i32_ref_const_0840f(*__key);
        let mut bc = __hash_table_89cd::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node_54df>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_5bd6::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node_54df>::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base::<*mut __hash_node_54df>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node_54df>::__hash(nd) == hash
                            && (*__hash_table_89cd::key_eq((*this).this_)).__Cr_call_T_T_const_69233(
                                *__hash_node_54df::__get_value(__hash_node_base::<*mut __hash_node_54df>::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_89cd::__Cr___construct_node_hash_usize_T_1855_a7e4b((*this).this_, hash, *__args2);
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_89cd::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_89cd::max_load_factor((*this).this_)
                {
                    __hash_table_89cd::__Cr___rehash_unique_usize_d1383(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_89cd::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_89cd::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_89cd::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_5bd6::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node_54df>::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_b30e::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base::<*mut __hash_node_54df>::__ptr(
                        unique_ptr_b30e::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node_54df>,
                    );
                    // fix up __bucket_list_
                    *unique_ptr_5bd6::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_b30e::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_5bd6::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base::<*mut __hash_node_54df>::__hash(
                                    (*unique_ptr_b30e::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node_54df>::__ptr(unique_ptr_b30e::__Cr_get_const_01239(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut __hash_node_54df>);
                    }
                } else {
                    (*unique_ptr_b30e::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_b30e::__Cr_get_const_01239(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node_54df>;
                }
                nd = unique_ptr_b30e::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node_54df>;
                // increment size
                let p_2 = __hash_table_89cd::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_2ed6::__Cr_new_T_T_155_a811d(__hash_iterator::<*mut __hash_node_54df>::new_T(nd), inserted)
    }
}

impl __hash_table_efee___emplace_unique_c759_Lambda_792 {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_piecewise_construct_t_ref_tuple_i32_ref_e8907(
        this: *const Self,
        __key: *const i32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*mut i32>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair_545e {
        let hash = (*__hash_table_efee::hash_function((*this).this_)).__Cr_call_i32_ref_const_0840f(*__key);
        let mut bc = __hash_table_efee::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node_5591>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_232c::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node_5591>::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base::<*mut __hash_node_5591>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node_5591>::__hash(nd) == hash
                            && (*__hash_table_efee::key_eq((*this).this_)).__Cr_call_T_T_const_5d297(
                                __hash_node_5591::__get_value(__hash_node_base::<*mut __hash_node_5591>::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_efee::__construct_node_hash_3066((*this).this_, hash, __args2, __args2_3, __args2_4);
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_efee::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_efee::max_load_factor((*this).this_)
                {
                    __hash_table_efee::__Cr___rehash_unique_usize_d1383(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_efee::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_efee::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_efee::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_232c::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node_5591>::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_cc8b::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base::<*mut __hash_node_5591>::__ptr(
                        unique_ptr_cc8b::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node_5591>,
                    );
                    // fix up __bucket_list_
                    *unique_ptr_232c::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_cc8b::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_232c::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base::<*mut __hash_node_5591>::__hash(
                                    (*unique_ptr_cc8b::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node_5591>::__ptr(unique_ptr_cc8b::__Cr_get_const_01239(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut __hash_node_5591>);
                    }
                } else {
                    (*unique_ptr_cc8b::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_cc8b::__Cr_get_const_01239(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node_5591>;
                }
                nd = unique_ptr_cc8b::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node_5591>;
                // increment size
                let p_2 = __hash_table_efee::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_545e::__Cr_new_T_T_155_a811d(__hash_iterator::<*mut __hash_node_5591>::new_T(nd), inserted)
    }
}

impl __hash_table_1c7b___emplace_unique_pair_const_string_i32_Lambda_792 {
    #[inline]
    pub unsafe fn call_string_ref_pair_const_string_i32_ref_const(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *mut pair_const_string_i32,
    ) -> pair<__hash_iterator_d41a, bool> {
        let hash = (*__hash_table_1c7b::hash_function((*this).this_)).call_string_ref(__key);
        let mut bc = __hash_table_1c7b::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_fafc>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_c200::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_fafc::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_fafc::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_fafc::__hash(nd) == hash
                            && (*__hash_table_1c7b::key_eq((*this).this_)).call_string_ref(
                                __hash_node::<__hash_value_type_string_i32, pair_const_string_i32>::__get_value(
                                    __hash_node_base_fafc::__upcast(nd),
                                ),
                                __key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_1c7b::__construct_node_hash_pair_const_string_i32((*this).this_, hash, __args2);
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_1c7b::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_1c7b::max_load_factor((*this).this_)
                {
                    __hash_table_1c7b::__Cr___rehash_unique_usize_d1383(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_1c7b::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_1c7b::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_1c7b::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_c200::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base_fafc::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_6316::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base_fafc::__ptr(
                        unique_ptr_6316::__Cr_get_const_01239(&raw const h) as *mut __hash_node_base_fafc
                    );
                    // fix up __bucket_list_
                    *unique_ptr_c200::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_6316::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_c200::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_fafc::__hash(
                                    (*unique_ptr_6316::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base_fafc::__ptr(
                            unique_ptr_6316::__Cr_get_const_01239(&raw const h) as *mut __hash_node_base_fafc
                        );
                    }
                } else {
                    (*unique_ptr_6316::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_6316::__Cr_get_const_01239(&raw const h) as *mut __hash_node_base_fafc;
                }
                nd = unique_ptr_6316::release(&raw mut h) as *mut __hash_node_base_fafc;
                // increment size
                let p_1 = __hash_table_1c7b::size((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair::<__hash_iterator_d41a, bool>::__Cr_new_T_T_155_a811d(__hash_iterator_d41a::new_T(nd), inserted)
    }
}

impl __hash_table_9907___emplace_unique_string_usize_Lambda_792 {
    #[inline]
    pub unsafe fn call_string_ref_string_ref_usize_ref_const(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *mut basic_string<i8>,
        __args2_3: *mut usize,
    ) -> pair<__hash_iterator_0631, bool> {
        let hash = (*__hash_table_9907::hash_function((*this).this_)).call_string_ref(__key);
        let mut bc = __hash_table_9907::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_5e66>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_ff13::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_5e66::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_5e66::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_5e66::__hash(nd) == hash
                            && (*__hash_table_9907::key_eq((*this).this_)).call_string_ref(
                                __hash_node::<__hash_value_type_string_usize, pair_const_string_usize>::__get_value(
                                    __hash_node_base_5e66::__upcast(nd),
                                ),
                                __key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_9907::__construct_node_hash_string_usize((*this).this_, hash, __args2, __args2_3);
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_9907::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_9907::max_load_factor((*this).this_)
                {
                    __hash_table_9907::__Cr___rehash_unique_usize_d1383(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_9907::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_9907::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_9907::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_ff13::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base_5e66::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_297a::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base_5e66::__ptr(
                        unique_ptr_297a::__Cr_get_const_01239(&raw const h) as *mut __hash_node_base_5e66
                    );
                    // fix up __bucket_list_
                    *unique_ptr_ff13::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_297a::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_ff13::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_5e66::__hash(
                                    (*unique_ptr_297a::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base_5e66::__ptr(
                            unique_ptr_297a::__Cr_get_const_01239(&raw const h) as *mut __hash_node_base_5e66
                        );
                    }
                } else {
                    (*unique_ptr_297a::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_297a::__Cr_get_const_01239(&raw const h) as *mut __hash_node_base_5e66;
                }
                nd = unique_ptr_297a::release(&raw mut h) as *mut __hash_node_base_5e66;
                // increment size
                let p_1 = __hash_table_9907::size((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair::<__hash_iterator_0631, bool>::__Cr_new_T_T_155_a811d(__hash_iterator_0631::new_T(nd), inserted)
    }
}

impl __hash_table_b095___emplace_unique_ee6b_Lambda_792 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_13a81(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__hash_iterator_fa54, bool> {
        let hash = (*__hash_table_b095::hash_function((*this).this_)).call_string_ref(__key);
        let mut bc = __hash_table_b095::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_1b82>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_294b::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_1b82::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_1b82::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_1b82::__hash(nd) == hash && (*__hash_table_b095::key_eq((*this).this_)).call_string_ref(__hash_node::<__hash_value_type_string_CachedKey, pair_const_string_CachedKey>::__get_value(__hash_node_base_1b82::__upcast(nd)), __key) {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_b095::__construct_node_hash_0733((*this).this_, hash, __args2, __args2_3, __args2_4);
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_b095::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_b095::max_load_factor((*this).this_)
                {
                    __hash_table_b095::__Cr___rehash_unique_usize_d1383(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_b095::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_b095::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_b095::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_294b::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base_1b82::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*__Cr_unique_ptr_4c80_24c80::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_1b82::__ptr(__Cr_unique_ptr_4c80_24c80::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base_1b82);
                    // fix up __bucket_list_
                    *unique_ptr_294b::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*__Cr_unique_ptr_4c80_24c80::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_294b::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_1b82::__hash(
                                    (*__Cr_unique_ptr_4c80_24c80::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base_1b82::__ptr(
                            __Cr_unique_ptr_4c80_24c80::__Cr_get_const_01239(&raw const h)
                                as *mut __hash_node_base_1b82,
                        );
                    }
                } else {
                    (*__Cr_unique_ptr_4c80_24c80::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __Cr_unique_ptr_4c80_24c80::__Cr_get_const_01239(&raw const h) as *mut __hash_node_base_1b82;
                }
                nd = __Cr_unique_ptr_4c80_24c80::release(&raw mut h) as *mut __hash_node_base_1b82;
                // increment size
                let p_1 = __hash_table_b095::size((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair::<__hash_iterator_fa54, bool>::__Cr_new_T_T_155_a811d(__hash_iterator_fa54::new_T(nd), inserted)
    }
}

impl __hash_table_44bf___emplace_unique_b656_Lambda_792 {
    #[inline]
    pub unsafe fn __Cr_call_u32_ref_piecewise_construct_t_ref_tuple_u32_ref_d0ab8(
        this: *const Self,
        __key: *const u32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*mut u32>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair_2a48 {
        let hash = (*__hash_table_44bf::hash_function((*this).this_)).__Cr_call_u32_ref_const_0e87f(*__key);
        let mut bc = __hash_table_44bf::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node_54bb>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *__Cr_unique_ptr_0956_c0956::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node_54bb>::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base::<*mut __hash_node_54bb>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node_54bb>::__hash(nd) == hash
                            && (*__hash_table_44bf::key_eq((*this).this_)).call_u32_ref(
                                __hash_node_54bb::__get_value(__hash_node_base::<*mut __hash_node_54bb>::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_44bf::__construct_node_hash_bec2((*this).this_, hash, __args2, __args2_3, __args2_4);
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_44bf::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_44bf::max_load_factor((*this).this_)
                {
                    __hash_table_44bf::__Cr___rehash_unique_usize_d1383(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_44bf::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_44bf::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_44bf::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *__Cr_unique_ptr_0956_c0956::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node_54bb>::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_6590::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base::<*mut __hash_node_54bb>::__ptr(
                        unique_ptr_6590::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node_54bb>,
                    );
                    // fix up __bucket_list_
                    *__Cr_unique_ptr_0956_c0956::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_6590::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *__Cr_unique_ptr_0956_c0956::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base::<*mut __hash_node_54bb>::__hash(
                                    (*unique_ptr_6590::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node_54bb>::__ptr(unique_ptr_6590::__Cr_get_const_01239(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut __hash_node_54bb>);
                    }
                } else {
                    (*unique_ptr_6590::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_6590::__Cr_get_const_01239(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node_54bb>;
                }
                nd = unique_ptr_6590::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node_54bb>;
                // increment size
                let p_2 = __hash_table_44bf::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_2a48::__Cr_new_T_T_155_a811d(__hash_iterator::<*mut __hash_node_54bb>::new_T(nd), inserted)
    }
}

impl __hash_table_4677___emplace_unique_pair_const_usize_string_Lambda_792 {
    #[inline]
    pub unsafe fn call_usize_ref_pair_const_usize_string_ref_const(
        this: *const Self,
        __key: *const usize,
        __args2: *mut pair_const_usize_string,
    ) -> pair<__hash_iterator_677f, bool> {
        let hash = (*__hash_table_4677::hash_function((*this).this_)).__Cr_call_usize_ref_const_0a9e7(*__key);
        let mut bc = __hash_table_4677::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_0efd>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_1310::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_0efd::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_0efd::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_0efd::__hash(nd) == hash
                            && (*__hash_table_4677::key_eq((*this).this_)).__Cr_call_T_usize_ref_const_390fd(
                                __hash_node::<__hash_value_type_usize_string, pair_const_usize_string>::__get_value(
                                    __hash_node_base_0efd::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_4677::__construct_node_hash_pair_const_usize_string((*this).this_, hash, __args2);
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_4677::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_4677::max_load_factor((*this).this_)
                {
                    __hash_table_4677::__Cr___rehash_unique_usize_d1383(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_4677::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_4677::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_4677::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_1310::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base_0efd::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*__Cr_unique_ptr_6409_76409::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_0efd::__ptr(__Cr_unique_ptr_6409_76409::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base_0efd);
                    // fix up __bucket_list_
                    *unique_ptr_1310::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*__Cr_unique_ptr_6409_76409::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_1310::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_0efd::__hash(
                                    (*__Cr_unique_ptr_6409_76409::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base_0efd::__ptr(
                            __Cr_unique_ptr_6409_76409::__Cr_get_const_01239(&raw const h)
                                as *mut __hash_node_base_0efd,
                        );
                    }
                } else {
                    (*__Cr_unique_ptr_6409_76409::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __Cr_unique_ptr_6409_76409::__Cr_get_const_01239(&raw const h) as *mut __hash_node_base_0efd;
                }
                nd = __Cr_unique_ptr_6409_76409::release(&raw mut h) as *mut __hash_node_base_0efd;
                // increment size
                let p_2 = __hash_table_4677::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair::<__hash_iterator_677f, bool>::__Cr_new_T_T_155_a811d(__hash_iterator_677f::new_T(nd), inserted)
    }
}

impl __hash_table_02c7___emplace_unique_1f7a_Lambda_792 {
    #[inline]
    pub unsafe fn call_Type_ref(
        this: *const Self,
        __key: *const Script_Type,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*mut i32>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair_2ed6 {
        let hash = (*__hash_table_89cd::hash_function((*this).this_)).__Cr_call_T_const_20293(*__key);
        let mut bc = __hash_table_89cd::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node_54df>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_5bd6::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node_54df>::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base::<*mut __hash_node_54df>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node_54df>::__hash(nd) == hash
                            && (*__hash_table_89cd::key_eq((*this).this_)).__Cr_call_T_T_const_69233(
                                *__hash_node_54df::__get_value(__hash_node_base::<*mut __hash_node_54df>::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_89cd::__Cr___construct_node_hash_usize_piecewise_construct_t_ref_T_tuple_ref_185_1c669(
                        (*this).this_,
                        hash,
                        *__args2,
                        *__args2_3,
                        *__args2_4,
                    );
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_89cd::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_89cd::max_load_factor((*this).this_)
                {
                    __hash_table_89cd::__Cr___rehash_unique_usize_d1383(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_89cd::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_89cd::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_89cd::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_5bd6::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node_54df>::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_b30e::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base::<*mut __hash_node_54df>::__ptr(
                        unique_ptr_b30e::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node_54df>,
                    );
                    // fix up __bucket_list_
                    *unique_ptr_5bd6::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_b30e::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_5bd6::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base::<*mut __hash_node_54df>::__hash(
                                    (*unique_ptr_b30e::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node_54df>::__ptr(unique_ptr_b30e::__Cr_get_const_01239(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut __hash_node_54df>);
                    }
                } else {
                    (*unique_ptr_b30e::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_b30e::__Cr_get_const_01239(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node_54df>;
                }
                nd = unique_ptr_b30e::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node_54df>;
                // increment size
                let p_2 = __hash_table_89cd::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_2ed6::__Cr_new_T_T_155_a811d(__hash_iterator::<*mut __hash_node_54df>::new_T(nd), inserted)
    }
}

impl __hash_table_OpIndex_a08c___emplace_unique_OpIndex_ref_Lambda_792 {
    #[inline]
    pub unsafe fn __Cr_call_OpIndex_ref_OpIndex_ref_const_84641(
        this: *const Self,
        __key: *const OpIndex,
        __args2: *const OpIndex,
    ) -> pair<__hash_iterator___hash_node_OpIndex_void_ptr_ptr, bool> {
        let hash = (*__hash_table_OpIndex_a08c::hash_function((*this).this_)).call_OpIndex_ref(*__key);
        let mut bc = __hash_table_OpIndex_a08c::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base___hash_node_OpIndex_void_ptr_ptr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_e2f1::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base___hash_node_OpIndex_void_ptr_ptr::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base___hash_node_OpIndex_void_ptr_ptr::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base___hash_node_OpIndex_void_ptr_ptr::__hash(nd) == hash
                            && (*__hash_table_OpIndex_a08c::key_eq((*this).this_)).call_OpIndex_ref(
                                *__hash_node::<OpIndex, OpIndex>::__get_value(
                                    __hash_node_base___hash_node_OpIndex_void_ptr_ptr::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h = __hash_table_OpIndex_a08c::__Cr___construct_node_hash_usize_T_1855_6b505(
                    (*this).this_,
                    hash,
                    *__args2,
                );
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_OpIndex_a08c::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_OpIndex_a08c::max_load_factor((*this).this_)
                {
                    __hash_table_OpIndex_a08c::__Cr___rehash_unique_usize_d1383(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_OpIndex_a08c::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_OpIndex_a08c::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_OpIndex_a08c::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_e2f1::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base___hash_node_OpIndex_void_ptr_ptr::__ptr(
                        &raw mut (*(*this).this_).__first_node_,
                    );
                    (*unique_ptr_9e86::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base___hash_node_OpIndex_void_ptr_ptr::__ptr(
                        unique_ptr_9e86::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base___hash_node_OpIndex_void_ptr_ptr,
                    );
                    // fix up __bucket_list_
                    *unique_ptr_e2f1::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_9e86::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_e2f1::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base___hash_node_OpIndex_void_ptr_ptr::__hash(
                                    (*unique_ptr_9e86::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base___hash_node_OpIndex_void_ptr_ptr::__ptr(
                            unique_ptr_9e86::__Cr_get_const_01239(&raw const h)
                                as *mut __hash_node_base___hash_node_OpIndex_void_ptr_ptr,
                        );
                    }
                } else {
                    (*unique_ptr_9e86::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_9e86::__Cr_get_const_01239(&raw const h)
                        as *mut __hash_node_base___hash_node_OpIndex_void_ptr_ptr;
                }
                nd = unique_ptr_9e86::release(&raw mut h) as *mut __hash_node_base___hash_node_OpIndex_void_ptr_ptr;
                // increment size
                let p_2 = __hash_table_OpIndex_a08c::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair::<__hash_iterator___hash_node_OpIndex_void_ptr_ptr, bool>::__Cr_new_T_T_155_a811d(
            __hash_iterator___hash_node_OpIndex_void_ptr_ptr::new_T(nd),
            inserted,
        )
    }
}

impl __hash_table_NodeType_c645___emplace_unique_NodeType_ref_Lambda_792 {
    #[inline]
    pub unsafe fn call_NodeType_ref(
        this: *const Self,
        __key: *const NodeType,
        __args2: *const NodeType,
    ) -> pair<__hash_iterator___hash_node_u32_void_ptr_ptr, bool> {
        let hash = (*(__hash_table_u32_hash_u32_9f31::hash_function((*this).this_)
            as *const __Cr___hash_impl_f4add<u32>))
            .__Cr_call_T_const_d430f(*__key);
        let mut bc = __hash_table_u32_hash_u32_9f31::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base___hash_node_u32_void_ptr_ptr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *__Cr_unique_ptr_3c63_83c63::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base___hash_node_u32_void_ptr_ptr::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base___hash_node_u32_void_ptr_ptr::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base___hash_node_u32_void_ptr_ptr::__hash(nd) == hash
                            && (*__hash_table_u32_hash_u32_9f31::key_eq((*this).this_)).__Cr_call_T_T_const_93df7(
                                *__hash_node::<u32, u32>::__get_value(
                                    __hash_node_base___hash_node_u32_void_ptr_ptr::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h = __hash_table_u32_hash_u32_9f31::__Cr___construct_node_hash_usize_T_1855_6b505(
                    (*this).this_,
                    hash,
                    *__args2,
                );
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_u32_hash_u32_9f31::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_u32_hash_u32_9f31::max_load_factor((*this).this_)
                {
                    __hash_table_u32_hash_u32_9f31::__Cr___rehash_unique_usize_d1383(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_u32_hash_u32_9f31::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_u32_hash_u32_9f31::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_u32_hash_u32_9f31::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *__Cr_unique_ptr_3c63_83c63::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base___hash_node_u32_void_ptr_ptr::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_2781::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base___hash_node_u32_void_ptr_ptr::__ptr(
                        unique_ptr_2781::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base___hash_node_u32_void_ptr_ptr,
                    );
                    // fix up __bucket_list_
                    *__Cr_unique_ptr_3c63_83c63::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_2781::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *__Cr_unique_ptr_3c63_83c63::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base___hash_node_u32_void_ptr_ptr::__hash(
                                    (*unique_ptr_2781::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base___hash_node_u32_void_ptr_ptr::__ptr(
                            unique_ptr_2781::__Cr_get_const_01239(&raw const h)
                                as *mut __hash_node_base___hash_node_u32_void_ptr_ptr,
                        );
                    }
                } else {
                    (*unique_ptr_2781::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_2781::__Cr_get_const_01239(&raw const h)
                        as *mut __hash_node_base___hash_node_u32_void_ptr_ptr;
                }
                nd = unique_ptr_2781::release(&raw mut h) as *mut __hash_node_base___hash_node_u32_void_ptr_ptr;
                // increment size
                let p_2 = __hash_table_u32_hash_u32_9f31::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair::<__hash_iterator___hash_node_u32_void_ptr_ptr, bool>::__Cr_new_T_T_155_a811d(
            __hash_iterator___hash_node_u32_void_ptr_ptr::new_T(nd),
            inserted,
        )
    }
}

impl __hash_table_1023___emplace_unique_CanonicalTypeIndex_ref_Lambda_792 {
    #[inline]
    pub unsafe fn call_CanonicalTypeIndex_ref(
        this: *const Self,
        __key: *const CanonicalTypeIndex,
        __args2: *const CanonicalTypeIndex,
    ) -> pair<__hash_iterator_c526, bool> {
        let hash = (*__hash_table_1023::hash_function((*this).this_)).call_CanonicalTypeIndex_ref(*__key);
        let mut bc = __hash_table_1023::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_f396>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_0e9e::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_f396::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_f396::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_f396::__hash(nd) == hash
                            && (*__hash_table_1023::key_eq((*this).this_)).call_CanonicalTypeIndex_ref(
                                *__hash_node::<CanonicalTypeIndex, CanonicalTypeIndex>::__get_value(
                                    __hash_node_base_f396::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_1023::__Cr___construct_node_hash_usize_T_1855_6b505((*this).this_, hash, *__args2);
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_1023::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_1023::max_load_factor((*this).this_)
                {
                    __hash_table_1023::__Cr___rehash_unique_usize_d1383(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_1023::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_1023::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_1023::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_0e9e::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base_f396::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*__Cr_unique_ptr_1f5f_81f5f::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_f396::__ptr(__Cr_unique_ptr_1f5f_81f5f::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base_f396);
                    // fix up __bucket_list_
                    *unique_ptr_0e9e::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*__Cr_unique_ptr_1f5f_81f5f::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_0e9e::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_f396::__hash(
                                    (*__Cr_unique_ptr_1f5f_81f5f::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base_f396::__ptr(
                            __Cr_unique_ptr_1f5f_81f5f::__Cr_get_const_01239(&raw const h)
                                as *mut __hash_node_base_f396,
                        );
                    }
                } else {
                    (*__Cr_unique_ptr_1f5f_81f5f::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __Cr_unique_ptr_1f5f_81f5f::__Cr_get_const_01239(&raw const h) as *mut __hash_node_base_f396;
                }
                nd = __Cr_unique_ptr_1f5f_81f5f::release(&raw mut h) as *mut __hash_node_base_f396;
                // increment size
                let p_2 = __hash_table_1023::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair::<__hash_iterator_c526, bool>::__Cr_new_T_T_155_a811d(__hash_iterator_c526::new_T(nd), inserted)
    }
}

impl __hash_table_29a1___emplace_unique_pair_i8_ptr_bool_Lambda_841 {
    #[inline]
    pub unsafe fn call_pair_i8_ptr_bool_ref(
        this: *const Self,
        __args2: *mut pair<*mut i8, bool>,
    ) -> pair<__hash_iterator_8302, bool> {
        let mut h = __hash_table_29a1::__construct_node_pair_i8_ptr_bool((*this).this_, __args2);
        let _h = rt::guard(&raw mut h);
        let r = __hash_table_29a1::__node_insert_unique(
            (*this).this_,
            __Cr_unique_ptr_1e5d_31e5d::__Cr_get_const_01239(&raw const h),
        );
        if r.second {
            __Cr_unique_ptr_1e5d_31e5d::release(&raw mut h);
        }
        r
    }
}

impl __hash_table_92c2___emplace_unique_i8_ptr_ref_mutrtcvoid_Lambda_841 {
    #[inline]
    pub unsafe fn call_i8_ptr_ref(
        this: *const Self,
        __args2: *mut *const i8,
        __args2_2: *mut *mut rt::c_void,
    ) -> pair<__hash_iterator_17f6, bool> {
        let mut h = __hash_table_92c2::__construct_node_i8_ptr_ref_mutrtcvoid((*this).this_, __args2, __args2_2);
        let _h = rt::guard(&raw mut h);
        let r =
            __hash_table_92c2::__node_insert_unique((*this).this_, unique_ptr_4317::__Cr_get_const_01239(&raw const h));
        if r.second {
            unique_ptr_4317::release(&raw mut h);
        }
        r
    }
}

impl __hash_table_string_e946 {
    pub unsafe fn find_string(
        this: *mut Self,
        __k: *const basic_string<i8>,
    ) -> __hash_iterator<*mut __hash_node_string_void_ptr> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*(Self::hash_function(this) as *const __string_hash_i8_allocator_i8)).call(__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_f517::__Cr_op_index_usize_const_8e651(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base::<*mut __hash_node_string_void_ptr>::__hash(nd) == hash
                        || __Cr___constrain_hash_usize_usize_de357(
                            __hash_node_base::<*mut __hash_node_string_void_ptr>::__hash(nd),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut __hash_node_string_void_ptr>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_string_ref(
                            __hash_node_string_void_ptr::__get_value(__hash_node_base::<
                                *mut __hash_node_string_void_ptr,
                            >::__upcast(nd)),
                            __k,
                        )
                    {
                        return __hash_iterator::<*mut __hash_node_string_void_ptr>::new_T(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn __Cr___erase_unique_string_string_ref_1941_1853c(
        this: *mut Self,
        __k: *const basic_string<i8>,
    ) -> usize {
        let i = Self::find_string(this, __k);
        if __Cr_op_eq_T_T_1717d::<basic_string<i8>, basic_string<i8>>(i, Self::end(this)) {
            return 0;
        }
        Self::__Cr_erase_T_4d0b1(this, __hash_const_iterator::<*mut __hash_node_string_void_ptr>::__Cr_new_T_f085d(i));
        1
    }
}

impl __hash_table_i32_hash_i32_f592 {
    pub unsafe fn find_InlineCacheState(
        this: *mut Self,
        __k: *const InlineCacheState,
    ) -> __hash_iterator___hash_node_i32_void_ptr_ptr {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash =
                (*(Self::hash_function(this) as *const __Cr___hash_impl_f4add<i32>)).__Cr_call_T_const_14ba7(*__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_e36f::__Cr_op_index_usize_const_8e651(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base___hash_node_i32_void_ptr_ptr::__hash(nd) == hash
                        || __Cr___constrain_hash_usize_usize_de357(
                            __hash_node_base___hash_node_i32_void_ptr_ptr::__hash(nd),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base___hash_node_i32_void_ptr_ptr::__hash(nd) == hash
                        && (*Self::key_eq(this)).__Cr_call_T_T_const_d51b9(
                            *__hash_node::<i32, i32>::__get_value(
                                __hash_node_base___hash_node_i32_void_ptr_ptr::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return __hash_iterator___hash_node_i32_void_ptr_ptr::new_T(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }
}
