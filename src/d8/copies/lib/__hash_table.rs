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

use crate::imports::{__libcpp_verbose_abort_87ddb, __next_prime};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_platform::TaskRunner;
use crate::include::v8_script::Module;
use crate::lib::__functional::operations::equal_to_shared_ptr_Worker;
use crate::lib::__hash_table::{
    __Cr___bucket_list_deallocator_1fa3d, __Cr___constrain_hash_usize_usize_de357, __Cr___is_hash_power2_usize_fbbcd,
    __Cr___next_hash_pow2_usize_6a6e2, __Cr_op_eq_T_T_1717d, __Cr_op_ne_T_T_abc4b, __bucket_list_deallocator_f82e,
    __hash_const_iterator, __hash_const_iterator_e152, __hash_iterator, __hash_iterator_79e9, __hash_iterator_d1f7,
    __hash_node, __hash_node_459f, __hash_node_53bb, __hash_node_590e, __hash_node_base, __hash_node_base_327d,
    __hash_node_base_683f, __hash_node_destructor, __hash_node_shared_ptr_Worker_void_ptr, __hash_table_0933,
    __hash_table_0933___emplace_unique_24fe_Lambda_792, __hash_table_0933___emplace_unique_24fe_Lambda_841,
    __hash_table_302c, __hash_table_302c___emplace_unique_64c2_Lambda_792,
    __hash_table_302c___emplace_unique_64c2_Lambda_841, __hash_table_67aa,
    __hash_table_67aa___emplace_unique_string_ref_string_ref_Lambda_792,
    __hash_table_67aa___emplace_unique_string_ref_string_ref_Lambda_841, __hash_table_6f07, __hash_table_ac44,
    __hash_table_ac44___emplace_unique_955e_Lambda_792, __hash_table_ac44___emplace_unique_955e_Lambda_841,
    __hash_table_bf6b___emplace_unique_pair_Global_Module_string_Lambda_792,
    __hash_table_bf6b___emplace_unique_pair_Global_Module_string_Lambda_841,
};
use crate::lib::__math::rounding_functions::__math_ceil_f32_c1fa4;
use crate::lib::__memory::allocator::{allocator, allocator_c5a5, allocator_dd20, op_eq};
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::construct_at::__Cr___destroy_at_T_58_5bb27;
use crate::lib::__memory::shared_ptr::{hash_shared_ptr_Worker, shared_ptr};
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_b95d_cb95d, unique_ptr_0bc8, unique_ptr_28c0, unique_ptr_2abc, unique_ptr_2c64, unique_ptr_55a1,
    unique_ptr_6688, unique_ptr_8bbe, unique_ptr_9b41, unique_ptr_b4c7, unique_ptr_d3c8,
};
use crate::lib::__utility::pair::{pair, pair_020e, pair_5e2c, pair_9d8a, pair_b085, pair_const_Global_Module_string};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__utility::swap::{__Cr_swap_T_T_41_18827, __Cr_swap_T_T_41_4e003, __Cr_swap_T_T_41_b1c91};
use crate::lib::string::string;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::lib::unordered_map::__unordered_map_equal_Global_Module_2dee;
use crate::opaque::{__hash_value_type, __hash_value_type_Global_Module_string, __hash_value_type_TaskRunner_ptr_c9b3};
use crate::src::d8::copies::lib::__memory::construct_at::{
    __construct_at_008c, __construct_at_21fa, __construct_at_221d, __construct_at_25a9, __construct_at_5aa3,
};
use crate::src::d8::copies::lib::__utility::try_key_extraction::{
    __try_key_extraction_Global_Module_b8c0, __try_key_extraction_TaskRunner_ptr_7bc2,
    __try_key_extraction_string_Lambda_4dad, __try_key_extraction_string_Lambda_5795,
    __try_key_extraction_string_Lambda_5c82,
};
use crate::src::d8::copies::lib::unordered_map::__unordered_map_hasher_Global_Module_1eb4;
use crate::src::d8::d8::Worker;

impl __hash_node_590e {
    #[inline]
    pub unsafe fn ctor_d5fd(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut string>,
        __args_5: __Cr_tuple_ae173,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::new_T(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash_ = __hash;
        allocator_traits::<allocator<Self>>::construct_e9c0(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node_459f {
    #[inline]
    pub unsafe fn ctor_6fdb(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: *const string,
        __args_4: *const string,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::new_T(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash_ = __hash;
        allocator_traits::<allocator<Self>>::construct_pair_const_string_string_ptr(
            __na,
            Self::__get_value(this),
            __args,
            __args_4,
        );
    }
}

impl __hash_node_53bb {
    #[inline]
    pub unsafe fn ctor_7307(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut string>,
        __args_5: __Cr_tuple_ae173,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::new_T(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash_ = __hash;
        allocator_traits::<allocator<Self>>::construct_579b(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node<__hash_value_type_Global_Module_string, pair_const_Global_Module_string> {
    #[inline]
    pub unsafe fn ctor_066c(
        this: *mut Self,
        __hash: usize,
        __na: allocator_c5a5,
        __args: *mut pair_const_Global_Module_string,
    ) {
        *(this as *mut __hash_node_base_327d) =
            __hash_node_base_327d::new_T(std::ptr::null_mut::<__hash_node_base_327d>());
        (*this).__hash_ = __hash;
        allocator_traits::<allocator_c5a5>::construct_d56e(__na, Self::__get_value(this), __args);
    }
}

impl __hash_node<__hash_value_type_TaskRunner_ptr_c9b3, pair_b085> {
    #[inline]
    pub unsafe fn ctor_54ea(
        this: *mut Self,
        __hash: usize,
        __na: allocator_dd20,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut *mut TaskRunner>,
        __args_5: __Cr_tuple_ae173,
    ) {
        *(this as *mut __hash_node_base_683f) =
            __hash_node_base_683f::new_T(std::ptr::null_mut::<__hash_node_base_683f>());
        (*this).__hash_ = __hash;
        allocator_traits::<allocator_dd20>::construct_1148(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node_destructor<allocator_c5a5> {
    #[inline]
    pub unsafe fn call___hash_node_b4a9_ptr(
        this: *mut Self,
        __p: *mut __hash_node<__hash_value_type_Global_Module_string, pair_const_Global_Module_string>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_c5a5>::destroy_4047(
                *(*this).__na_,
                __hash_node::<__hash_value_type_Global_Module_string, pair_const_Global_Module_string>::__get_value(
                    __p,
                ),
            );
            __Cr___destroy_at_T_58_5bb27::<__hash_value_type_Global_Module_string, pair_const_Global_Module_string>(
                __p,
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator_c5a5>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_bf6b {
    /// --- Member data begin ---
    pub __bucket_list_: unique_ptr_0bc8,
    pub __first_node_: __hash_node_base_327d,
    pub __size_: usize,
    pub __hasher_: __unordered_map_hasher_Global_Module_1eb4,
    pub __max_load_factor_: f32,
}

impl __hash_table_bf6b {
    // --- Member data end ---

    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }

    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut __unordered_map_hasher_Global_Module_1eb4 {
        &raw mut (*this).__hasher_
    }

    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }

    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut __unordered_map_equal_Global_Module_2dee {
        this as *mut __unordered_map_equal_Global_Module_2dee
    }

    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_c5a5 { this as *mut allocator_c5a5 }

    #[inline]
    pub unsafe fn __emplace_unique_pair_Global_Module_string(
        this: *mut Self,
        __args: *mut pair_const_Global_Module_string,
    ) -> pair<__hash_iterator_d1f7, bool> {
        __try_key_extraction_Global_Module_b8c0(
            __hash_table_bf6b___emplace_unique_pair_Global_Module_string_Lambda_792 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __hash_table_bf6b___emplace_unique_pair_Global_Module_string_Lambda_841 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }

    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __Cr___bucket_list_deallocator_1fa3d::<allocator<*mut __hash_node_base_327d>>::size_const(
            unique_ptr_0bc8::get_deleter_const(&raw const (*this).__bucket_list_),
        )
    }

    #[inline]
    pub unsafe fn __deallocate_node(
        this: *mut Self,
        __nd: *mut __hash_node<__hash_value_type_Global_Module_string, pair_const_Global_Module_string>,
    ) {
        let alloc_ = Self::__node_alloc(this);
        allocator_traits::<allocator_c5a5>::destroy_4047(
            *alloc_,
            __hash_node::<__hash_value_type_Global_Module_string, pair_const_Global_Module_string>::__get_value(__nd),
        );
        __Cr___destroy_at_T_58_5bb27::<__hash_value_type_Global_Module_string, pair_const_Global_Module_string>(__nd);
        allocator_traits::<allocator_c5a5>::__Cr_deallocate_T_T_usize_3a201(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_327d) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_327d::__upcast(__np));
            __np = next;
        }
    }

    #[inline]
    pub unsafe fn new(
        __hf: *const __unordered_map_hasher_Global_Module_1eb4,
        __eql: *const __unordered_map_equal_Global_Module_2dee,
    ) -> Self {
        Self {
            __bucket_list_: unique_ptr_0bc8::__Cr_new_mutrtcvoid_T_478_5681f(
                std::ptr::null_mut::<rt::c_void>(),
                &mut __Cr___bucket_list_deallocator_1fa3d::<allocator<*mut __hash_node_base_327d>>::new(),
            ),
            __first_node_: __hash_node_base_327d::new(),
            __size_: 0,
            __hasher_: *__hf,
            __max_load_factor_: 1.0,
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_0bc8::__Cr_dtor_22ddf(&raw mut (*this).__bucket_list_);
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_iterator_d1f7 {
        __hash_iterator_d1f7::new_T(std::ptr::null_mut::<__hash_node_base_327d>())
    }

    pub unsafe fn __rehash_1(this: *mut Self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = Self::bucket_count(this);
        if __n > bc {
            Self::__do_rehash_1(this, __n);
        } else if __n < bc {
            __n = __n.max(if __Cr___is_hash_power2_usize_fbbcd(bc) {
                __Cr___next_hash_pow2_usize_6a6e2(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            });
            if __n < bc {
                Self::__do_rehash_1(this, __n);
            }
        }
    }

    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc = __Cr___bucket_list_deallocator_1fa3d::<allocator<*mut __hash_node_base_327d>>::__alloc(
            unique_ptr_0bc8::get_deleter(&raw mut (*this).__bucket_list_),
        );
        unique_ptr_0bc8::__Cr_reset_T_558_de5f9(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits::<allocator<*mut __hash_node_base_327d>>::__Cr_allocate_T_usize_1ae15(
                    ptr_alloc,
                    __bucket_count,
                )
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_327d>()
            },
        );
        *__Cr___bucket_list_deallocator_1fa3d::<allocator<*mut __hash_node_base_327d>>::size(
            unique_ptr_0bc8::get_deleter(&raw mut (*this).__bucket_list_),
        ) = __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_0bc8::__Cr_op_index_usize_const_8e651(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_327d>();
        }
        let mut pp = __hash_node_base_327d::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_327d::__hash(cp), __bucket_count);
        *unique_ptr_0bc8::__Cr_op_index_usize_const_8e651(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_327d::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_0bc8::__Cr_op_index_usize_const_8e651(&raw const (*this).__bucket_list_, chash))
                .is_null()
            {
                *unique_ptr_0bc8::__Cr_op_index_usize_const_8e651(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ =
                    (**unique_ptr_0bc8::__Cr_op_index_usize_const_8e651(&raw const (*this).__bucket_list_, chash))
                        .__next_;
                (**unique_ptr_0bc8::__Cr_op_index_usize_const_8e651(&raw const (*this).__bucket_list_, chash))
                    .__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }

    pub unsafe fn find_Global_Module(this: *mut Self, __k: *const Global<Module>) -> __hash_iterator_d1f7 {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call(__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_0bc8::__Cr_op_index_usize_const_8e651(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base_327d::__hash(nd) == hash
                        || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_327d::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_327d::__hash(nd) == hash && (*Self::key_eq(this)).call_pair_const_Global_Module_string_ref(__hash_node::<__hash_value_type_Global_Module_string, pair_const_Global_Module_string>::__get_value(__hash_node_base_327d::__upcast(nd)), __k) {
                        return __hash_iterator_d1f7::new_T(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn __construct_node_hash_pair_Global_Module_string(
        this: *mut Self,
        __hash: usize,
        __args: *mut pair_const_Global_Module_string,
    ) -> unique_ptr_9b41 {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_9b41::new_T_T_176(
            allocator_traits::<allocator_c5a5>::__Cr_allocate_T_usize_1ae15(na, 1),
            __hash_node_destructor::<allocator_c5a5>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_25a9(unique_ptr_9b41::op_deref(&raw const h), /* hash = */ __hash, *na, __args);
        (*unique_ptr_9b41::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn erase(this: *mut Self, __p: __hash_const_iterator_e152) -> __hash_iterator_d1f7 {
        let np = __p.__node_;
        rt::check!(__Cr_op_ne_T_T_abc4b::<__hash_value_type_Global_Module_string, pair_const_Global_Module_string>(__p, __hash_const_iterator_e152::__Cr_new_T_f085d(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:1869: libc++ Hardening assertion __p != end() failed: unordered container::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let mut r = __hash_iterator_d1f7::new_T(np);
        __hash_iterator_d1f7::op_inc(&raw mut r);
        &mut rt::scoped(Self::remove(this, __p)).0 as *mut unique_ptr_9b41;
        r
    }

    pub unsafe fn __erase_unique_Global_Module(this: *mut Self, __k: *const Global<Module>) -> usize {
        let i = Self::find_Global_Module(this, __k);
        if __Cr_op_eq_T_T_1717d::<__hash_value_type_Global_Module_string, pair_const_Global_Module_string>(
            i,
            Self::end(this),
        ) {
            return 0;
        }
        Self::erase(this, __hash_const_iterator_e152::__Cr_new_T_f085d(i));
        1
    }

    pub unsafe fn remove(this: *mut Self, __p: __hash_const_iterator_e152) -> unique_ptr_9b41 {
        // current node
        let cn = __p.__node_;
        let bc = Self::bucket_count(this);
        let chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_327d::__hash(cn), bc);
        // find previous node
        let mut pn = *unique_ptr_0bc8::__Cr_op_index_usize_const_8e651(&raw const (*this).__bucket_list_, chash);
        while (*pn).__next_ != cn {
            pn = (*pn).__next_;
        }
        // Fix up __bucket_list_
        // if __pn is not in same bucket (before begin is not in same bucket) &&
        //    if __cn->__next_ is not in same bucket (nullptr is not in same bucket)
        if pn == __hash_node_base_327d::__ptr(&raw mut (*this).__first_node_)
            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_327d::__hash(pn), bc) != chash
        {
            if (*cn).__next_.is_null()
                || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_327d::__hash((*cn).__next_), bc) != chash
            {
                *unique_ptr_0bc8::__Cr_op_index_usize_const_8e651(&raw const (*this).__bucket_list_, chash) =
                    std::ptr::null_mut::<__hash_node_base_327d>();
            }
        }
        // if __cn->__next_ is not in same bucket (nullptr is in same bucket)
        if !(*cn).__next_.is_null() {
            let nhash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_327d::__hash((*cn).__next_), bc);
            if nhash != chash {
                *unique_ptr_0bc8::__Cr_op_index_usize_const_8e651(&raw const (*this).__bucket_list_, nhash) = pn;
            }
        }
        // remove __cn
        (*pn).__next_ = (*cn).__next_;
        (*cn).__next_ = std::ptr::null_mut::<__hash_node_base_327d>();
        let p_1 = Self::size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        unique_ptr_9b41::new_T_T_176(
            __hash_node_base_327d::__upcast(cn),
            __hash_node_destructor::<allocator_c5a5>::new(Self::__node_alloc(this), true),
        )
    }
}

impl __hash_table_ac44 {
    #[inline]
    pub unsafe fn __emplace_unique_955e(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut string>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair_020e {
        __try_key_extraction_string_Lambda_5c82(
            __hash_table_ac44___emplace_unique_955e_Lambda_792 { this_: this, _of: std::marker::PhantomData },
            __hash_table_ac44___emplace_unique_955e_Lambda_841 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_hash_be3e(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut __Cr_tuple_39ed7<*mut string>,
        __args_4: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_2abc {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_2abc::new_T_T_176(
            allocator_traits::<allocator<__hash_node_590e>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __hash_node_destructor::<allocator<__hash_node_590e>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_008c(
            unique_ptr_2abc::op_deref(&raw const h),
            /* hash = */ __hash,
            *na,
            *__args,
            *__args_3,
            *__args_4,
        );
        (*unique_ptr_2abc::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __hash_table_67aa {
    #[inline]
    pub unsafe fn __emplace_unique_string_ref_string_ref(
        this: *mut Self,
        __args: *const string,
        __args_2: *const string,
    ) -> pair_9d8a {
        __try_key_extraction_string_Lambda_5795(
            __hash_table_67aa___emplace_unique_string_ref_string_ref_Lambda_792 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __hash_table_67aa___emplace_unique_string_ref_string_ref_Lambda_841 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __Cr___deallocate_node___hash_node_459f_ptr_b36e3(this: *mut Self, __nd: *mut __hash_node_459f) {
        let alloc_ = Self::__node_alloc(this);
        allocator_traits::<allocator<__hash_node_459f>>::__Cr_destroy_T_T_372_41fd7(
            *alloc_,
            __hash_node_459f::__get_value(__nd),
        );
        __Cr___destroy_at_T_58_5bb27::<__hash_value_type<string, string>, pair<string, string>>(__nd);
        allocator_traits::<allocator<__hash_node_459f>>::__Cr_deallocate_T_T_usize_3a201(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __Cr___deallocate_node_list___hash_node_base_db03_ptr_c220c(
        this: *mut Self,
        mut __np: *mut __hash_node_base<*mut __hash_node_459f>,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__Cr___deallocate_node___hash_node_459f_ptr_b36e3(
                this,
                __hash_node_base::<*mut __hash_node_459f>::__upcast(__np),
            );
            __np = next;
        }
    }

    pub unsafe fn __Cr_clear_add2c(this: *mut Self) {
        if *Self::size(this) > 0 {
            Self::__Cr___deallocate_node_list___hash_node_base_db03_ptr_c220c(this, (*this).__first_node_.__next_);
            (*this).__first_node_.__next_ = std::ptr::null_mut::<__hash_node_base<*mut __hash_node_459f>>();
            let bc = Self::bucket_count(this);
            for __i in 0..bc {
                *unique_ptr_d3c8::__Cr_op_index_usize_const_8e651(&raw const (*this).__bucket_list_, __i) =
                    std::ptr::null_mut::<__hash_node_base<*mut __hash_node_459f>>();
            }
            *Self::size(this) = 0;
        }
    }

    pub unsafe fn __construct_node_hash_string_ref_string_ref(
        this: *mut Self,
        __hash: usize,
        __args: *const string,
        __args_3: *const string,
    ) -> unique_ptr_2c64 {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_2c64::new_T_T_176(
            allocator_traits::<allocator<__hash_node_459f>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __hash_node_destructor::<allocator<__hash_node_459f>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_5aa3(unique_ptr_2c64::op_deref(&raw const h), /* hash = */ __hash, *na, __args, __args_3);
        (*unique_ptr_2c64::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __hash_table_302c {
    #[inline]
    pub unsafe fn __emplace_unique_64c2(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut string>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair_5e2c {
        __try_key_extraction_string_Lambda_4dad(
            __hash_table_302c___emplace_unique_64c2_Lambda_792 { this_: this, _of: std::marker::PhantomData },
            __hash_table_302c___emplace_unique_64c2_Lambda_841 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __Cr_clear_e2d99(this: *mut Self) {
        if *Self::size(this) > 0 {
            Self::__Cr___deallocate_node_list_T_b54f9(this, (*this).__first_node_.__next_);
            (*this).__first_node_.__next_ = std::ptr::null_mut::<__hash_node_base<*mut __hash_node_53bb>>();
            let bc = Self::bucket_count(this);
            for __i in 0..bc {
                *unique_ptr_6688::__Cr_op_index_usize_const_8e651(&raw const (*this).__bucket_list_, __i) =
                    std::ptr::null_mut::<__hash_node_base<*mut __hash_node_53bb>>();
            }
            *Self::size(this) = 0;
        }
    }

    pub unsafe fn __construct_node_hash_bfff(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut __Cr_tuple_39ed7<*mut string>,
        __args_4: *mut __Cr_tuple_ae173,
    ) -> __Cr_unique_ptr_b95d_cb95d {
        let na = Self::__node_alloc(this);
        let mut h = __Cr_unique_ptr_b95d_cb95d::new_T_T_176(
            allocator_traits::<allocator<__hash_node_53bb>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __hash_node_destructor::<allocator<__hash_node_53bb>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_221d(
            __Cr_unique_ptr_b95d_cb95d::op_deref(&raw const h),
            /* hash = */ __hash,
            *na,
            *__args,
            *__args_3,
            *__args_4,
        );
        (*__Cr_unique_ptr_b95d_cb95d::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __hash_table_0933 {
    #[inline]
    pub unsafe fn __emplace_unique_24fe(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut *mut TaskRunner>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__hash_iterator_79e9, bool> {
        __try_key_extraction_TaskRunner_ptr_7bc2(
            __hash_table_0933___emplace_unique_24fe_Lambda_792 { this_: this, _of: std::marker::PhantomData },
            __hash_table_0933___emplace_unique_24fe_Lambda_841 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_hash_6ba2(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut __Cr_tuple_39ed7<*mut *mut TaskRunner>,
        __args_4: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_28c0 {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_28c0::new_T_T_176(
            allocator_traits::<allocator_dd20>::__Cr_allocate_T_usize_1ae15(na, 1),
            __hash_node_destructor::<allocator_dd20>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_21fa(
            unique_ptr_28c0::op_deref(&raw const h),
            /* hash = */ __hash,
            *na,
            *__args,
            *__args_3,
            *__args_4,
        );
        (*unique_ptr_28c0::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __hash_table_ac44___emplace_unique_955e_Lambda_792 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_f2e01(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*mut string>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair_020e {
        let hash = (*__hash_table_ac44::hash_function((*this).this_)).call_string_ref(__key);
        let mut bc = __hash_table_ac44::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node_590e>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_55a1::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node_590e>::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base::<*mut __hash_node_590e>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node_590e>::__hash(nd) == hash
                            && (*__hash_table_ac44::key_eq((*this).this_)).call_string_ref(
                                __hash_node_590e::__get_value(__hash_node_base::<*mut __hash_node_590e>::__upcast(nd)),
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
                    __hash_table_ac44::__construct_node_hash_be3e((*this).this_, hash, __args2, __args2_3, __args2_4);
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_ac44::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_ac44::max_load_factor((*this).this_)
                {
                    __hash_table_ac44::__Cr___rehash_unique_usize_d1383(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_ac44::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_ac44::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_ac44::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_55a1::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node_590e>::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_2abc::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base::<*mut __hash_node_590e>::__ptr(
                        unique_ptr_2abc::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node_590e>,
                    );
                    // fix up __bucket_list_
                    *unique_ptr_55a1::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_2abc::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_55a1::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base::<*mut __hash_node_590e>::__hash(
                                    (*unique_ptr_2abc::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node_590e>::__ptr(unique_ptr_2abc::__Cr_get_const_01239(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut __hash_node_590e>);
                    }
                } else {
                    (*unique_ptr_2abc::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_2abc::__Cr_get_const_01239(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node_590e>;
                }
                nd = unique_ptr_2abc::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node_590e>;
                // increment size
                let p_1 = __hash_table_ac44::size((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair_020e::__Cr_new_T_T_155_a811d(__hash_iterator::<*mut __hash_node_590e>::new_T(nd), inserted)
    }
}

impl __hash_table_67aa___emplace_unique_string_ref_string_ref_Lambda_792 {
    #[inline]
    pub unsafe fn call_string_ref_string_ref_string_ref_const(
        this: *const Self,
        __key: *const string,
        __args2: *const string,
        __args2_3: *const string,
    ) -> pair_9d8a {
        let hash = (*__hash_table_67aa::hash_function((*this).this_)).call_string_ref(__key);
        let mut bc = __hash_table_67aa::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node_459f>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_d3c8::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node_459f>::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base::<*mut __hash_node_459f>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node_459f>::__hash(nd) == hash
                            && (*__hash_table_67aa::key_eq((*this).this_)).call_string_ref(
                                __hash_node_459f::__get_value(__hash_node_base::<*mut __hash_node_459f>::__upcast(nd)),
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
                let mut h = __hash_table_67aa::__construct_node_hash_string_ref_string_ref(
                    (*this).this_,
                    hash,
                    __args2,
                    __args2_3,
                );
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_67aa::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_67aa::max_load_factor((*this).this_)
                {
                    __hash_table_67aa::__Cr___rehash_unique_usize_d1383(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_67aa::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_67aa::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_67aa::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_d3c8::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node_459f>::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_2c64::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base::<*mut __hash_node_459f>::__ptr(
                        unique_ptr_2c64::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node_459f>,
                    );
                    // fix up __bucket_list_
                    *unique_ptr_d3c8::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_2c64::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_d3c8::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base::<*mut __hash_node_459f>::__hash(
                                    (*unique_ptr_2c64::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node_459f>::__ptr(unique_ptr_2c64::__Cr_get_const_01239(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut __hash_node_459f>);
                    }
                } else {
                    (*unique_ptr_2c64::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_2c64::__Cr_get_const_01239(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node_459f>;
                }
                nd = unique_ptr_2c64::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node_459f>;
                // increment size
                let p_1 = __hash_table_67aa::size((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair_9d8a::__Cr_new_T_T_155_a811d(__hash_iterator::<*mut __hash_node_459f>::new_T(nd), inserted)
    }
}

impl __hash_table_302c___emplace_unique_64c2_Lambda_792 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_1c3d4(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*mut string>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair_5e2c {
        let hash = (*__hash_table_302c::hash_function((*this).this_)).call_string_ref(__key);
        let mut bc = __hash_table_302c::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node_53bb>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_6688::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node_53bb>::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base::<*mut __hash_node_53bb>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node_53bb>::__hash(nd) == hash
                            && (*__hash_table_302c::key_eq((*this).this_)).call_string_ref(
                                __hash_node_53bb::__get_value(__hash_node_base::<*mut __hash_node_53bb>::__upcast(nd)),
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
                    __hash_table_302c::__construct_node_hash_bfff((*this).this_, hash, __args2, __args2_3, __args2_4);
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_302c::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_302c::max_load_factor((*this).this_)
                {
                    __hash_table_302c::__Cr___rehash_unique_usize_d1383(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_302c::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_302c::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_302c::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_6688::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node_53bb>::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*__Cr_unique_ptr_b95d_cb95d::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base::<*mut __hash_node_53bb>::__ptr(
                        __Cr_unique_ptr_b95d_cb95d::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node_53bb>,
                    );
                    // fix up __bucket_list_
                    *unique_ptr_6688::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*__Cr_unique_ptr_b95d_cb95d::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_6688::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base::<*mut __hash_node_53bb>::__hash(
                                    (*__Cr_unique_ptr_b95d_cb95d::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node_53bb>::__ptr(
                            __Cr_unique_ptr_b95d_cb95d::__Cr_get_const_01239(&raw const h)
                                as *mut __hash_node_base<*mut __hash_node_53bb>,
                        );
                    }
                } else {
                    (*__Cr_unique_ptr_b95d_cb95d::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __Cr_unique_ptr_b95d_cb95d::__Cr_get_const_01239(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node_53bb>;
                }
                nd = __Cr_unique_ptr_b95d_cb95d::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node_53bb>;
                // increment size
                let p_1 = __hash_table_302c::size((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair_5e2c::__Cr_new_T_T_155_a811d(__hash_iterator::<*mut __hash_node_53bb>::new_T(nd), inserted)
    }
}

impl __hash_table_bf6b___emplace_unique_pair_Global_Module_string_Lambda_792 {
    #[inline]
    pub unsafe fn call_Global_Module_ref(
        this: *const Self,
        __key: *const Global<Module>,
        __args2: *mut pair_const_Global_Module_string,
    ) -> pair<__hash_iterator_d1f7, bool> {
        let hash = (*__hash_table_bf6b::hash_function((*this).this_)).call(__key);
        let mut bc = __hash_table_bf6b::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_327d>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_0bc8::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_327d::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_327d::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_327d::__hash(nd) == hash && (*__hash_table_bf6b::key_eq((*this).this_)).call_pair_const_Global_Module_string_ref(__hash_node::<__hash_value_type_Global_Module_string, pair_const_Global_Module_string>::__get_value(__hash_node_base_327d::__upcast(nd)), __key) {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_bf6b::__construct_node_hash_pair_Global_Module_string((*this).this_, hash, __args2);
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_bf6b::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_bf6b::max_load_factor((*this).this_)
                {
                    __hash_table_bf6b::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_bf6b::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_bf6b::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_bf6b::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_0bc8::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base_327d::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_9b41::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base_327d::__ptr(
                        unique_ptr_9b41::__Cr_get_const_01239(&raw const h) as *mut __hash_node_base_327d
                    );
                    // fix up __bucket_list_
                    *unique_ptr_0bc8::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_9b41::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_0bc8::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_327d::__hash(
                                    (*unique_ptr_9b41::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base_327d::__ptr(
                            unique_ptr_9b41::__Cr_get_const_01239(&raw const h) as *mut __hash_node_base_327d
                        );
                    }
                } else {
                    (*unique_ptr_9b41::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_9b41::__Cr_get_const_01239(&raw const h) as *mut __hash_node_base_327d;
                }
                nd = unique_ptr_9b41::release(&raw mut h) as *mut __hash_node_base_327d;
                // increment size
                let p_1 = __hash_table_bf6b::size((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair::<__hash_iterator_d1f7, bool>::__Cr_new_T_T_155_a811d(__hash_iterator_d1f7::new_T(nd), inserted)
    }
}

impl __hash_table_0933___emplace_unique_24fe_Lambda_792 {
    #[inline]
    pub unsafe fn call_TaskRunner_ptr_ref(
        this: *const Self,
        __key: *const *mut TaskRunner,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*mut *mut TaskRunner>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__hash_iterator_79e9, bool> {
        let hash = (*__hash_table_0933::hash_function((*this).this_)).__Cr_call_T_const_147dd(*__key);
        let mut bc = __hash_table_0933::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_683f>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_8bbe::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_683f::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_683f::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_683f::__hash(nd) == hash
                            && (*__hash_table_0933::key_eq((*this).this_)).__Cr_call_T_T_const_5efcd(
                                __hash_node::<__hash_value_type_TaskRunner_ptr_c9b3, pair_b085>::__get_value(
                                    __hash_node_base_683f::__upcast(nd),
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
                    __hash_table_0933::__construct_node_hash_6ba2((*this).this_, hash, __args2, __args2_3, __args2_4);
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_0933::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_0933::max_load_factor((*this).this_)
                {
                    __hash_table_0933::__Cr___rehash_unique_usize_d1383(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_0933::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_0933::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_0933::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_8bbe::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base_683f::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_28c0::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base_683f::__ptr(
                        unique_ptr_28c0::__Cr_get_const_01239(&raw const h) as *mut __hash_node_base_683f
                    );
                    // fix up __bucket_list_
                    *unique_ptr_8bbe::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_28c0::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_8bbe::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_683f::__hash(
                                    (*unique_ptr_28c0::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base_683f::__ptr(
                            unique_ptr_28c0::__Cr_get_const_01239(&raw const h) as *mut __hash_node_base_683f
                        );
                    }
                } else {
                    (*unique_ptr_28c0::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_28c0::__Cr_get_const_01239(&raw const h) as *mut __hash_node_base_683f;
                }
                nd = unique_ptr_28c0::release(&raw mut h) as *mut __hash_node_base_683f;
                // increment size
                let p_2 = __hash_table_0933::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair::<__hash_iterator_79e9, bool>::__Cr_new_T_T_155_a811d(__hash_iterator_79e9::new_T(nd), inserted)
    }
}

impl __hash_table_6f07 {
    pub unsafe fn __erase_unique_shared_ptr_Worker(
        this: *mut Self,
        __k: *const shared_ptr<Worker, *mut Worker>,
    ) -> usize {
        let i = Self::__Cr_find_T_1792_5f7fd(this, __k);
        if __Cr_op_eq_T_T_1717d::<shared_ptr<Worker, *mut Worker>, shared_ptr<Worker, *mut Worker>>(i, Self::end(this))
        {
            return 0;
        }
        Self::__Cr_erase_T_4d0b1(
            this,
            __hash_const_iterator::<*mut __hash_node_shared_ptr_Worker_void_ptr>::__Cr_new_T_f085d(i),
        );
        1
    }

    pub unsafe fn swap(this: *mut Self, __u: *mut Self) {
        rt::check!(op_eq::<__hash_node_shared_ptr_Worker_void_ptr>(*Self::__node_alloc(this), *Self::__node_alloc(__u)), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:2089: libc++ Hardening assertion __node_traits::propagate_on_container_swap::value || this->__node_alloc() == __u.__node_alloc() failed: unordered container::swap: Either propagate_on_container_swap must be true or the allocators must compare equal\n".as_ptr()));
        let npp = unique_ptr_b4c7::release(&raw mut (*this).__bucket_list_);
        unique_ptr_b4c7::__Cr_reset_T_558_de5f9(
            &raw mut (*this).__bucket_list_,
            unique_ptr_b4c7::release(&raw mut (*__u).__bucket_list_),
        );
        unique_ptr_b4c7::__Cr_reset_T_558_de5f9(&raw mut (*__u).__bucket_list_, npp);
        __Cr_swap_T_T_41_4e003::<usize>(
            __bucket_list_deallocator_f82e::size(unique_ptr_b4c7::get_deleter(&raw mut (*this).__bucket_list_)),
            __bucket_list_deallocator_f82e::size(unique_ptr_b4c7::get_deleter(&raw mut (*__u).__bucket_list_)),
        );
        __Cr_swap_T_T_41_4e003::<*mut __hash_node_base<*mut __hash_node_shared_ptr_Worker_void_ptr>>(
            &raw mut (*this).__first_node_.__next_,
            &raw mut (*__u).__first_node_.__next_,
        );
        __Cr_swap_T_T_41_4e003::<usize>(&raw mut (*this).__size_, &raw mut (*__u).__size_);
        __Cr_swap_T_T_41_18827::<hash_shared_ptr_Worker>(
            this as *mut hash_shared_ptr_Worker,
            __u as *mut hash_shared_ptr_Worker,
        );
        __Cr_swap_T_T_41_4e003::<f32>(&raw mut (*this).__max_load_factor_, &raw mut (*__u).__max_load_factor_);
        __Cr_swap_T_T_41_b1c91::<shared_ptr<Worker, *mut Worker>>(
            this as *mut equal_to_shared_ptr_Worker,
            __u as *mut equal_to_shared_ptr_Worker,
        );
        if *Self::size(this) > 0 {
            *unique_ptr_b4c7::__Cr_op_index_usize_const_8e651(
                &raw const (*this).__bucket_list_,
                __Cr___constrain_hash_usize_usize_de357(
                    __hash_node_base::<*mut __hash_node_shared_ptr_Worker_void_ptr>::__hash(
                        (*this).__first_node_.__next_,
                    ),
                    Self::bucket_count(this),
                ),
            ) = __hash_node_base::<*mut __hash_node_shared_ptr_Worker_void_ptr>::__ptr(&raw mut (*this).__first_node_);
        }
        if *Self::size(__u) > 0 {
            *unique_ptr_b4c7::__Cr_op_index_usize_const_8e651(
                &raw const (*__u).__bucket_list_,
                __Cr___constrain_hash_usize_usize_de357(
                    __hash_node_base::<*mut __hash_node_shared_ptr_Worker_void_ptr>::__hash(
                        (*__u).__first_node_.__next_,
                    ),
                    Self::bucket_count(__u),
                ),
            ) = __hash_node_base::<*mut __hash_node_shared_ptr_Worker_void_ptr>::__ptr(&raw mut (*__u).__first_node_);
        }
    }
}
